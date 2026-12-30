use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Fees are rounded up to this many decimal places.
pub const FEE_DECIMALS: u32 = 8;

/// The most decimal places a fee rate may have, in basis points.
pub const MAX_RATE_DECIMALS: u32 = 4;

// Every quantity in the book fits this many decimal places
const QUANTITY_DECIMALS: u32 = crate::order_book::MAX_QUANTITY_DECIMALS;

/// Maker and taker fee rates, in basis points (1 bps = 0.01%).
///
/// A fee is `price * quantity * rate`, in the quote currency, rounded up to
/// [`FEE_DECIMALS`] places. It is worked out for each fill on its own.
///
/// The default schedule charges nothing.
///
/// # Example
/// ```
/// # use rust_decimal_macros::dec;
/// # use limitbook::FeeSchedule;
/// // Maker 2 bps, taker 5 bps
/// let fees = FeeSchedule::new(dec!(2), dec!(5)).unwrap();
///
/// // A trade of 10 at 100 is worth 1000
/// let (maker_fee, taker_fee) = fees.fees_for(dec!(100), dec!(10)).unwrap();
/// assert_eq!(maker_fee, dec!(0.20));
/// assert_eq!(taker_fee, dec!(0.50));
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FeeSchedule {
    maker_bps: Decimal,
    taker_bps: Decimal,
}

impl FeeSchedule {
    /// Create a schedule from rates in basis points.
    ///
    /// # Errors
    /// Returns an error unless both rates are at least 0, below 10,000 (100%), and have
    /// at most [`MAX_RATE_DECIMALS`] decimal places.
    pub fn new(maker_bps: Decimal, taker_bps: Decimal) -> eyre::Result<Self> {
        Ok(Self {
            maker_bps: validate_rate(maker_bps)?,
            taker_bps: validate_rate(taker_bps)?,
        })
    }

    pub fn maker_bps(&self) -> Decimal {
        self.maker_bps
    }

    pub fn taker_bps(&self) -> Decimal {
        self.taker_bps
    }

    /// Whether both rates are zero
    pub fn is_free(&self) -> bool {
        self.maker_bps.is_zero() && self.taker_bps.is_zero()
    }

    /// The `(maker, taker)` fees for one fill.
    ///
    /// # Errors
    /// Returns an error if the price or quantity is negative, the quantity has more
    /// decimal places than the book allows, or the trade is too large to work out exactly.
    pub fn fees_for(&self, price: Decimal, quantity: Decimal) -> eyre::Result<(Decimal, Decimal)> {
        if self.is_free() {
            return Ok((Decimal::ZERO, Decimal::ZERO));
        }

        fee(price, quantity, self.maker_bps)
            .zip(fee(price, quantity, self.taker_bps))
            .ok_or_else(|| eyre::eyre!("Cannot work out exact fees for {quantity} at {price}"))
    }
}

fn validate_rate(bps: Decimal) -> eyre::Result<Decimal> {
    if bps < Decimal::ZERO || bps >= dec!(10_000) {
        return Err(eyre::eyre!(
            "Fee rate must be at least 0 and below 10000 bps"
        ));
    }

    let bps = bps.normalize();
    if bps.scale() > MAX_RATE_DECIMALS {
        return Err(eyre::eyre!(
            "Fee rate must have at most {MAX_RATE_DECIMALS} decimal places"
        ));
    }

    Ok(bps)
}

// Exact integer arithmetic, so that only the final rounding rounds. None if it overflows.
fn fee(price: Decimal, quantity: Decimal, bps: Decimal) -> Option<Decimal> {
    if bps.is_zero() {
        return Some(Decimal::ZERO);
    }

    // Always the same quantity scale: if a quantity works, so does any smaller one
    let price = price.normalize();
    let mut quantity = quantity.normalize();
    if quantity.scale() > QUANTITY_DECIMALS {
        return None;
    }
    quantity.rescale(QUANTITY_DECIMALS);
    if quantity.scale() != QUANTITY_DECIMALS {
        return None;
    }

    let units = u128::try_from(price.mantissa())
        .ok()?
        .checked_mul(u128::try_from(quantity.mantissa()).ok()?)?
        .checked_mul(u128::try_from(bps.mantissa()).ok()?)?;

    // Drop from the scale of the product to FEE_DECIMALS; 1 bps is 10^-4
    let scale = price.scale() + QUANTITY_DECIMALS + bps.scale() + 4;
    let rounded = units.div_ceil(10u128.checked_pow(scale - FEE_DECIMALS)?);

    Decimal::try_from_i128_with_scale(i128::try_from(rounded).ok()?, FEE_DECIMALS).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rates_are_validated() {
        for bps in [dec!(-1), dec!(10_000), dec!(0.00001)] {
            assert!(FeeSchedule::new(bps, dec!(5)).is_err(), "{bps}");
            assert!(FeeSchedule::new(dec!(5), bps).is_err(), "{bps}");
        }
        assert!(FeeSchedule::new(dec!(0), dec!(9_999.9999)).is_ok());
        assert!(FeeSchedule::new(dec!(2.500000), dec!(5)).is_ok()); // Trailing zeros are fine
        assert!(FeeSchedule::default().is_free());
    }

    #[test]
    fn test_fees_round_up() {
        let fees = FeeSchedule::new(dec!(0), dec!(2.5)).unwrap();

        // Exact fees are left alone
        assert_eq!(
            fees.fees_for(dec!(100), dec!(10)).unwrap(),
            (dec!(0), dec!(0.25))
        );
        // 0.01 * 0.00000001 * 2.5 bps is far below one unit, but not free
        assert_eq!(
            fees.fees_for(dec!(0.01), dec!(0.00000001)).unwrap().1,
            dec!(0.00000001)
        );
        // 33.33 * 0.12345678 * 2.5 bps = 0.00102870361935
        assert_eq!(
            fees.fees_for(dec!(33.33), dec!(0.12345678)).unwrap().1,
            dec!(0.00102871)
        );
    }

    #[test]
    fn test_fees_that_cannot_be_exact_are_errors() {
        let fees = FeeSchedule::new(dec!(2), dec!(5)).unwrap();
        assert!(fees.fees_for(Decimal::MAX, dec!(1000)).is_err());
        assert!(fees.fees_for(dec!(1), dec!(0.000000001)).is_err());
        assert!(fees.fees_for(dec!(-1), dec!(1)).is_err());
        assert!(fees.fees_for(dec!(1), dec!(-1)).is_err());

        // A zero schedule never fails
        assert!(FeeSchedule::default()
            .fees_for(Decimal::MAX, dec!(1000))
            .is_ok());
    }
}
