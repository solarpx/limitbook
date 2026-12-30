use rust_decimal::Decimal;

/// A price level in the order book that orders can rest at.
///
/// Ticks represent discrete price points in the book, ensuring all orders
/// are aligned to valid price levels based on the tick_size.
///
/// # Valid Prices
/// - A price must be a positive multiple of the tick size
/// - Anything else is rejected, never rounded
/// - Example: with tick_size 0.01, 100.01 is valid and 100.012 is an error
///
/// # Ordering
/// Implements total ordering for use in BTreeMap:
/// - Ordered by price level for efficient best bid/ask lookup
/// - Enables price-time priority matching
///
/// # Example
/// ```
/// # use rust_decimal_macros::dec;
/// # use limitbook::Tick;
/// let tick = Tick::new(dec!(100.01), dec!(0.01)).unwrap();
/// assert_eq!(tick.level(), dec!(100.01));
/// assert!(Tick::new(dec!(100.012), dec!(0.01)).is_err()); // Off-tick
/// ```
#[derive(Eq, PartialEq, Ord, PartialOrd, Clone)]
pub struct Tick {
    level: Decimal,     // The price level, a multiple of tick_size
    tick_size: Decimal, // Minimum price increment
}

impl Tick {
    pub fn new(price: Decimal, tick_size: Decimal) -> eyre::Result<Self> {
        if price <= Decimal::ZERO {
            return Err(eyre::eyre!("Price must be positive"));
        }

        if tick_size <= Decimal::ZERO {
            return Err(eyre::eyre!("Tick size must be positive"));
        }

        match price.checked_rem(tick_size) {
            Some(remainder) if remainder.is_zero() => Ok(Self {
                level: price,
                tick_size,
            }),
            Some(_) => Err(eyre::eyre!(
                "Price {price} is not a multiple of tick size {tick_size}"
            )),
            None => Err(eyre::eyre!("Price out of range for tick size")),
        }
    }

    pub fn level(&self) -> Decimal {
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec; // for nice decimal literals in tests

    #[test]
    fn test_on_tick_prices_are_kept() {
        for price in [dec!(0.01), dec!(10.02), dec!(10.020), dec!(100)] {
            assert_eq!(Tick::new(price, dec!(0.01)).unwrap().level(), price);
        }
        assert!(Tick::new(dec!(100.25), dec!(0.25)).is_ok());
    }

    #[test]
    fn test_off_tick_prices_are_rejected() {
        // 0.004 used to round to a price of zero
        for price in [dec!(10.012), dec!(10.017), dec!(10.005), dec!(0.004)] {
            assert!(Tick::new(price, dec!(0.01)).is_err(), "{price}");
        }
        assert!(Tick::new(dec!(100.10), dec!(0.25)).is_err());
    }
}
