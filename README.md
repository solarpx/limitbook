# High-Performance Central Limit Order Book (CLOB)

A Rust implementation of a high-performance in-memory Central Limit Order Book (CLOB) that supports limit and market orders with price-time priority matching.

## Requirements

- Rust (stable)
- Cargo

The project uses standard Rust tooling. All dependencies are managed through Cargo.

## Features

- **Order Types**: Support for both Limit and Market orders
- **Price-Time Priority**: Standard matching logic where better prices and earlier orders get priority
- **Efficient Data Structures**: 
  - `BTreeMap` for ordered price levels
  - `VecDeque` for time priority within price levels
  - `HashMap` for O(1) lookup of an order's side and price level
- **Volume Tracking**: Maintained at both tick and book level for quick liquidity checks
- **Clean API**: Simple interface for adding and canceling orders

## Usage

```rust
use limitbook::{OrderBook, OrderSide};
use rust_decimal_macros::dec;

// Create a new order book with 0.01 tick size
let mut book = OrderBook::new(dec!(0.01)).unwrap();

// Add a limit sell order
let (sell_id, _) = book
    .add_limit_order(
        OrderSide::Sell,
        dec!(100.00), // Price
        dec!(50),     // Quantity
    )
    .unwrap();

// Add a limit buy order that crosses the book
let (_buy_id, fills) = book
    .add_limit_order(
        OrderSide::Buy,
        dec!(100.00), // Price matches -> will execute
        dec!(25),     // Quantity
    )
    .unwrap();
assert_eq!(fills[0].maker_order_id, sell_id);

// Execute a market order
let fills = book.execute_market_order(OrderSide::Buy, dec!(10)).unwrap();
assert_eq!(fills[0].quantity, dec!(10));

// Cancel what is left of the sell order
book.cancel_limit_order(sell_id).unwrap();
assert_eq!(book.best_ask(), None);
```

### Valid Orders

Invalid orders return an error and leave the book unchanged:

- **Prices** must be a positive multiple of the tick size. Off-tick prices are rejected, never rounded.
- **Quantities** must be positive, with at most 8 decimal places (`MAX_QUANTITY_DECIMALS`).
- **Each side** of the book can hold a volume of at most 10^20 (`MAX_SIDE_VOLUME`). Together with the limit on decimal places, this keeps all volume arithmetic exact.
- **Market orders** must be covered in full by the resting volume.

## Design Decisions

### Data Structure Choice

1. **Price Level Organization**: `BTreeMap<Tick, Orders>`
   - Ordered price levels for efficient best price access
   - O(log n) insertion and lookup
   - Natural ordering for bid/ask matching

2. **Order Storage**: `VecDeque<Order>`
   - FIFO queue for time priority
   - O(1) push/pop for order management
   - Efficient iteration for matching

3. **Order Lookup**: `HashMap<OrderId, (OrderSide, Tick)>`
   - O(1) access to an order's side and price level
   - Cancelling then takes an O(log n) tree lookup, a binary search of the level's queue, and a shift of the shorter part of that queue

### Performance Considerations

- Tick-level volume caching to avoid recalculation
- Order count tracking for efficient empty level cleanup
- Minimal data copying and cloning
- Efficient use of Rust's ownership system

### Memory vs Speed Trade-offs

- Additional memory used for order lookup table
- Volume caching at multiple levels
- Trade-off favors operation speed over memory efficiency

## Implementation Details

### Price-Time Priority

The matching logic follows standard price-time priority:
1. Better prices get matched first
   - For bids: Higher prices have priority
   - For asks: Lower prices have priority
2. Within each price level, older orders are matched first

### Order Matching Process

1. **Limit Orders**:
   - Validate price and quantity
   - Check for crosses against opposite side
   - Match at best available prices
   - Remaining quantity added to book

2. **Market Orders**:
   - Validate quantity
   - Quick liquidity check
   - Match against best prices until filled
   - Fail if insufficient liquidity

## Development

### Building and Testing

```bash
# Build the project
cargo build

# Run the test suite
cargo test

# Run benchmarks
cargo bench
```

### Testing Coverage

Comprehensive test suite covering:
- Basic order addition and cancellation
- Price-time priority matching
- Partial fills and order cleanup
- Rejected prices and quantities
- Exact volumes at the quantity limits
- Book invariants after each of 5,000 random operations
- The usage example in this README

## Benchmarks

This section describes the benchmarks and performance characteristics of the order book implementation.

### Benchmark Scenarios

1. **Limit Order (No Cross)**
   - Adding a limit order that doesn't cross the book
   - Tests basic order insertion performance

2. **Limit Order (With Cross)**
   - Adding a limit order that crosses the book
   - Tests matching engine performance

3. **Market Order**
   - Executing market orders
   - Each order fills against five resting orders

4. **Cancel Order**
   - Canceling from the middle of a price level, the slowest position
   - Measured with 10 and with 1,000 orders at that level

### Test Setup
- Book depth: 100 price levels
- Orders per level: 10
- Total orders: 2000 (1000 each side)
- Tick size: 0.01
- The 1,000-order cancel uses a single price level per side
- Every iteration gets a fresh book, built outside the timing

### Performance Considerations

1. Data Structure Choice
   - BTreeMap for price levels: O(log n)
   - VecDeque for order queues: O(1) at both ends
   - HashMap for finding an order's price level: O(1)

2. Memory vs Speed Trade-offs
   - Additional memory for order lookup
   - Cached volumes for quick access
   - Price level organization for efficient matching

### Benchmark Results

Measured on an Apple M2, as criterion's estimate and its confidence interval:

| Operation | Time | Interval |
|---|---|---|
| Limit order, no cross | ~207 ns | 175-244 ns |
| Limit order, one fill | ~203 ns | 158-250 ns |
| Market order, five fills | ~378 ns | 348-429 ns |
| Cancel, 10 orders at the level | ~109 ns | 107-111 ns |
| Cancel, 1,000 orders at the level | ~456 ns | 446-467 ns |

These come from short runs (3 seconds each), so treat them as approximate. Real-world performance varies with order book depth, market conditions and system load.
