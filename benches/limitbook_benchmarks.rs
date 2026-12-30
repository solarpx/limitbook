use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use limitbook::{FeeSchedule, OrderBook, OrderSide};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn setup_book_with_depth(depth: u32, orders_per_level: u32) -> OrderBook {
    setup_book_with_fees(depth, orders_per_level, FeeSchedule::default())
}

fn setup_book_with_fees(depth: u32, orders_per_level: u32, fees: FeeSchedule) -> OrderBook {
    let mut book = OrderBook::with_fees(dec!(0.01), fees).expect("tick spacing must be positive");

    // Add asks starting at 100.00
    for i in 0..depth {
        for _ in 0..orders_per_level {
            book.add_limit_order(
                OrderSide::Sell,
                dec!(100.00) + Decimal::from(i) * dec!(0.01),
                dec!(1.0),
            )
            .expect("invalid order");
        }
    }

    // Add bids starting at 99.99
    for i in 0..depth {
        for _ in 0..orders_per_level {
            book.add_limit_order(
                OrderSide::Buy,
                dec!(99.99) - Decimal::from(i) * dec!(0.01),
                dec!(1.0),
            )
            .expect("invalid order");
        }
    }

    book
}

// Every benchmark gets a fresh book for each iteration, built outside the timing, and
// unwraps its result. Reusing one book would soon drain it and time the error path.

fn benchmark_limit_order_no_cross(c: &mut Criterion) {
    c.bench_function("add_limit_order_no_cross", |b| {
        b.iter_batched_ref(
            || setup_book_with_depth(100, 10), // 1000 orders on each side
            |book| {
                book.add_limit_order(
                    black_box(OrderSide::Buy),
                    black_box(dec!(99.98)),
                    black_box(dec!(1.0)),
                )
                .expect("invalid order")
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark_limit_order_with_cross(c: &mut Criterion) {
    c.bench_function("add_limit_order_with_cross", |b| {
        b.iter_batched_ref(
            || setup_book_with_depth(100, 10),
            |book| {
                let (id, fills) = book
                    .add_limit_order(
                        black_box(OrderSide::Buy),
                        black_box(dec!(100.02)), // Will cross
                        black_box(dec!(1.0)),
                    )
                    .expect("invalid order");
                assert_eq!(fills.len(), 1);
                (id, fills)
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark_limit_order_with_cross_and_fees(c: &mut Criterion) {
    let fees = FeeSchedule::new(dec!(2), dec!(5)).expect("invalid fee rates");
    c.bench_function("add_limit_order_with_cross_and_fees", |b| {
        b.iter_batched_ref(
            || setup_book_with_fees(100, 10, fees),
            |book| {
                let (id, fills) = book
                    .add_limit_order(
                        black_box(OrderSide::Buy),
                        black_box(dec!(100.02)), // Will cross
                        black_box(dec!(1.0)),
                    )
                    .expect("invalid order");
                assert_eq!(fills.len(), 1);
                (id, fills)
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark_market_order(c: &mut Criterion) {
    c.bench_function("execute_market_order_5_fills", |b| {
        b.iter_batched_ref(
            || setup_book_with_depth(100, 10),
            |book| {
                book.execute_market_order(black_box(OrderSide::Buy), black_box(dec!(5.0)))
                    .expect("not enough liquidity")
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark_market_order_with_fees(c: &mut Criterion) {
    let fees = FeeSchedule::new(dec!(2), dec!(5)).expect("invalid fee rates");
    c.bench_function("execute_market_order_5_fills_with_fees", |b| {
        b.iter_batched_ref(
            || setup_book_with_fees(100, 10, fees),
            |book| {
                book.execute_market_order(black_box(OrderSide::Buy), black_box(dec!(5.0)))
                    .expect("not enough liquidity")
            },
            BatchSize::SmallInput,
        )
    });
}

fn benchmark_cancel_order(c: &mut Criterion) {
    // The middle of a level's queue is the slowest place to cancel from
    for (depth, orders_per_level) in [(100, 10), (1, 1000)] {
        let name = format!("cancel_limit_order_middle_of_{orders_per_level}");
        c.bench_function(&name, |b| {
            b.iter_batched_ref(
                || setup_book_with_depth(depth, orders_per_level),
                |book| {
                    // Ids start at 0 with the best ask level
                    book.cancel_limit_order(black_box(u64::from(orders_per_level / 2)))
                        .expect("order not found")
                },
                BatchSize::SmallInput,
            )
        });
    }
}

criterion_group!(
    benches,
    benchmark_limit_order_no_cross,
    benchmark_limit_order_with_cross,
    benchmark_limit_order_with_cross_and_fees,
    benchmark_market_order,
    benchmark_market_order_with_fees,
    benchmark_cancel_order
);
criterion_main!(benches);
