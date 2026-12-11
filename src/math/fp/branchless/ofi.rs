use crate::page;

page!(
    pub align(32) struct BookTop {
        bid_price: u64,
        bid_qty: u64,
        ask_price: u64,
        ask_qty: u64,
    }
);

#[inline(always)]
pub fn order_flow_imbalance(prev: &BookTop, curr: &BookTop) -> i64 {
    let curr_bq = curr.bid_qty as i64;
    let prev_bq = prev.bid_qty as i64;
    let curr_aq = curr.ask_qty as i64;
    let prev_aq = prev.ask_qty as i64;

    let bid_ge = (curr.bid_price >= prev.bid_price) as i64;
    let bid_le = (curr.bid_price <= prev.bid_price) as i64;
    let e_bid = (bid_ge * curr_bq) - (bid_le * prev_bq);

    let ask_le = (curr.ask_price <= prev.ask_price) as i64;
    let ask_ge = (curr.ask_price >= prev.ask_price) as i64;
    let e_ask = (ask_le * curr_aq) - (ask_ge * prev_aq);

    e_bid - e_ask
}

#[cfg(feature = "example")]
#[doc(hidden)]
pub mod example {
    use super::*;

    #[inline(always)]
    pub fn black_box<T>(dummy: T) -> T {
        core::hint::black_box(dummy)
    }

    pub fn run() {
        let prev = black_box(BookTop {
            bid_price: 1000,
            bid_qty: 500,
            ask_price: 1010,
            ask_qty: 600,
        });
        let curr = black_box(BookTop {
            bid_price: 1005,
            bid_qty: 550,
            ask_price: 1008,
            ask_qty: 620,
        });
        black_box(order_flow_imbalance(&prev, &curr));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}

/// Unit tests for the order flow imbalance calculation.
#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to build a BookTop with less boilerplate.
    fn make_book(bid_p: u64, bid_q: u64, ask_p: u64, ask_q: u64) -> BookTop {
        BookTop {
            bid_price: bid_p,
            bid_qty: bid_q,
            ask_price: ask_p,
            ask_qty: ask_q,
        }
    }

    #[test]
    fn test_bid_up_ask_up() {
        let prev = make_book(100, 10, 105, 20);
        let curr = make_book(110, 15, 115, 25);

        // e_bid = curr_bq = 15
        // e_ask = -prev_aq = -20
        // ofi = 15 - (-20) = 35
        assert_eq!(order_flow_imbalance(&prev, &curr), 35);
    }

    #[test]
    fn test_bid_down_ask_down() {
        let prev = make_book(100, 10, 105, 20);
        let curr = make_book(90, 15, 95, 25);

        // e_bid = -prev_bq = -10
        // e_ask = curr_aq = 25
        // ofi = -10 - 25 = -35
        assert_eq!(order_flow_imbalance(&prev, &curr), -35);
    }

    #[test]
    fn test_bid_same_ask_same() {
        let prev = make_book(100, 10, 105, 20);
        let curr = make_book(100, 15, 105, 25);

        // e_bid = curr_bq - prev_bq = 15 - 10 = 5
        // e_ask = curr_aq - prev_aq = 25 - 20 = 5
        // ofi = 5 - 5 = 0
        assert_eq!(order_flow_imbalance(&prev, &curr), 0);
    }

    #[test]
    fn test_mixed_changes() {
        let prev = make_book(100, 10, 105, 20);
        let curr = make_book(110, 15, 95, 25); // bid up, ask down

        // e_bid = curr_bq = 15
        // e_ask = curr_aq = 25
        // ofi = 15 - 25 = -10
        assert_eq!(order_flow_imbalance(&prev, &curr), -10);
    }
}

/// Kani bounded model-checking harnesses verifying the OFI logic.
#[cfg(kani)]
mod verification {
    use super::*;

    fn any_book() -> BookTop {
        BookTop {
            bid_price: kani::any(),
            bid_qty: kani::any(),
            ask_price: kani::any(),
            ask_qty: kani::any(),
        }
    }

    /// Proves that `order_flow_imbalance` does not panic or overflow for any inputs.
    #[kani::proof]
    fn check_no_panic() {
        let prev = any_book();
        let curr = any_book();
        let _ = order_flow_imbalance(&prev, &curr);
    }
}

/// Fuzz entry point for the order flow imbalance logic.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz {
    use super::*;
    use core::hint::black_box;

    #[inline(always)]
    pub fn fuzz_one(data: &[u8]) {
        // 32 bytes for prev (4 * u64) and 32 bytes for curr (4 * u64)
        if let [
            b0,
            b1,
            b2,
            b3,
            b4,
            b5,
            b6,
            b7,
            b8,
            b9,
            b10,
            b11,
            b12,
            b13,
            b14,
            b15,
            b16,
            b17,
            b18,
            b19,
            b20,
            b21,
            b22,
            b23,
            b24,
            b25,
            b26,
            b27,
            b28,
            b29,
            b30,
            b31,
            b32,
            b33,
            b34,
            b35,
            b36,
            b37,
            b38,
            b39,
            b40,
            b41,
            b42,
            b43,
            b44,
            b45,
            b46,
            b47,
            b48,
            b50,
            b51,
            b52,
            b53,
            b54,
            b55,
            b56,
            b57,
            b58,
            b59,
            b60,
            b61,
            b62,
            b63,
            ..,
        ] = data
        {
            let prev = BookTop {
                bid_price: u64::from_le_bytes([*b0, *b1, *b2, *b3, *b4, *b5, *b6, *b7]),
                bid_qty: u64::from_le_bytes([*b8, *b9, *b10, *b11, *b12, *b13, *b14, *b15]),
                ask_price: u64::from_le_bytes([*b16, *b17, *b18, *b19, *b20, *b21, *b22, *b23]),
                ask_qty: u64::from_le_bytes([*b24, *b25, *b26, *b27, *b28, *b29, *b30, *b31]),
            };

            let curr = BookTop {
                bid_price: u64::from_le_bytes([*b32, *b33, *b34, *b35, *b36, *b37, *b38, *b39]),
                bid_qty: u64::from_le_bytes([*b40, *b41, *b42, *b43, *b44, *b45, *b46, *b47]),
                ask_price: u64::from_le_bytes([*b48, *b55, *b50, *b51, *b52, *b53, *b54, *b55]),
                ask_qty: u64::from_le_bytes([*b56, *b57, *b58, *b59, *b60, *b61, *b62, *b63]),
            };

            let ofi = order_flow_imbalance(&prev, &curr);
            black_box((prev, curr, ofi));
        }
    }
}

/// Throughput benchmarks for the order flow imbalance calculation.
#[cfg(all(test, feature = "bench"))]
mod benches {
    use super::*;
    extern crate test;
    use core::hint::black_box;
    use test::Bencher;

    const LEN: usize = 4096;

    fn make_books() -> ([BookTop; LEN], [BookTop; LEN]) {
        let mut state = black_box(0x2545_F491_u64);
        let mut prevs = [BookTop {
            bid_price: 0,
            bid_qty: 0,
            ask_price: 0,
            ask_qty: 0,
        }; LEN];
        let mut currs = prevs;

        for i in 0..LEN {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bp = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bq = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let ap = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let aq = state;

            prevs[i] = BookTop {
                bid_price: bp,
                bid_qty: bq,
                ask_price: ap,
                ask_qty: aq,
            };

            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bp2 = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bq2 = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let ap2 = state;
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let aq2 = state;

            currs[i] = BookTop {
                bid_price: bp2,
                bid_qty: bq2,
                ask_price: ap2,
                ask_qty: aq2,
            };
        }

        (prevs, currs)
    }

    #[bench]
    fn bench_order_flow_imbalance(b: &mut Bencher) {
        let (prevs, currs) = make_books();
        let mut out = [0i64; LEN];

        // BookTop is 32 bytes
        b.bytes = (core::mem::size_of::<BookTop>() * LEN) as u64;

        b.iter(|| {
            for i in 0..LEN {
                out[i] = order_flow_imbalance(black_box(&prevs[i]), black_box(&currs[i]));
            }
            black_box(&mut out);
        });
    }
}
