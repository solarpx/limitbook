# Changelog

## 0.2.0

### Breaking

- Prices that are not a multiple of the tick size are now an error. They used to be rounded.
- Quantities may have at most 8 decimal places, and each side of the book may hold a volume of at most 10^20.
- Market orders with a zero or negative quantity are now an error.
- `Fill` has two new fields, `maker_fee` and `taker_fee`. Code that builds a `Fill` itself must set them.

### Added

- Maker and taker fees: `FeeSchedule`, `OrderBook::with_fees`, `OrderBook::fee_schedule` and `OrderBook::fees_collected`.
- `MAX_QUANTITY_DECIMALS`, `MAX_SIDE_VOLUME`, `MAX_FEES_COLLECTED`, `FEE_DECIMALS` and `MAX_RATE_DECIMALS`.

### Fixed

- A partly filled order kept its full size, so it could fill for more than was placed and drive volumes negative.
- An extreme price could panic after resting orders had already been consumed.

### Changed

- Cancelling finds the order within its price level by binary search instead of a scan.
- The benchmarks measure completed operations. The earlier market order and cancel figures mostly timed errors.

## 0.1.0

- First version.
