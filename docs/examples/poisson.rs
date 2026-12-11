#![no_main]
#![no_std]

use kyaaa::prelude::*;

#[inline(always)]
fn black_box<T>(dummy: T) -> T {
    core::hint::black_box(dummy)
}

page!(
    align(64) struct PoissonSignal {
        lambda: UQ64,
        k: u64,
        prob: UQ64,
        direct: UQ64,
        id: u8,
        symbol: Str1<31>,
    }

    align(64) struct SignalState {
        id: u8,
        tag: Str1<63>,
        state: Str<64>,
    }
);

dbook!(
    pub POISSON_BOOK {
        flow: PoissonSignal = PoissonSignal {
            id: 1,
            symbol: Str1::from_str("BTCUSDT"),
            lambda: UQ64::ZERO,
            k: 0,
            prob: UQ64::ZERO,
            direct: UQ64::ZERO,
        },
        engine: SignalState = SignalState {
            id: 2,
            tag: Str1::from_str("POISSON-UQ64"),
            state: Str::from_str("IDLE"),
        },
    }
);

kmain!(
    align(64);

    fn kmain(_sp: *const usize) -> i32 {
        let lambda = UQ64::parse_ascii(b"2.35");

        clock!({
            let mut dist = Poisson::new(lambda);

            let p1 = dist.next();
            let k1 = dist.k;

            let p2 = dist.next();
            let k2 = dist.k;

            POISSON_BOOK.flow().set()
                .lambda(lambda)
                .k(k2)
                .prob(p2)
                .direct(p1);

            POISSON_BOOK.engine().set().state("PROCESSED");

            black_box((
                k1,
                POISSON_BOOK.flow().get(),
                POISSON_BOOK.engine().get(),
            ));
        });

        0
    }
);
