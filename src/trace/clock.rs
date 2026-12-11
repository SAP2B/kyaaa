pub const REPETITIONS: u64 = 1_000_000;

const _REPETITIONS_MUST_BE_MULTIPLE_OF_10: () =
    assert!(REPETITIONS < 10_000 || REPETITIONS.is_multiple_of(10));

#[cfg(feature = "clock")]
pub fn start<F, R>(mut run: F)
where
    F: FnMut() -> R,
{
    use core::arch::x86_64::{__rdtscp, _mm_lfence, _rdtsc};
    use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering, compiler_fence};

    const CLOCK_MAX_SAMPLES: usize = 131_072;
    const CALIBRATION_ROUNDS: usize = 1024;

    #[repr(transparent)]
    #[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Cycles(u64);

    #[used]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".clock_count")]
    static CLOCK_COUNT: AtomicUsize = AtomicUsize::new(0);

    #[used]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".clock_batch")]
    static CLOCK_BATCH: AtomicU64 = AtomicU64::new(1);

    #[used]
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".clock_samples")]
    static mut CLOCK_SAMPLES: [Cycles; CLOCK_MAX_SAMPLES] = [Cycles(0); CLOCK_MAX_SAMPLES];

    static CLOCK_OVERHEAD: AtomicU64 = AtomicU64::new(0);

    #[inline(always)]
    fn tsc_start() -> u64 {
        compiler_fence(Ordering::SeqCst);
        let t = unsafe {
            _mm_lfence();
            let t = _rdtsc();
            _mm_lfence();
            t
        };
        compiler_fence(Ordering::SeqCst);
        t
    }

    #[inline(always)]
    fn tsc_stop() -> u64 {
        compiler_fence(Ordering::SeqCst);
        let t = unsafe {
            let mut aux = 0u32;
            let t = __rdtscp(&mut aux);
            _mm_lfence();
            t
        };
        compiler_fence(Ordering::SeqCst);
        t
    }

    #[inline(never)]
    fn clock_overhead() -> u64 {
        let cached = CLOCK_OVERHEAD.load(Ordering::Relaxed);
        if cached != 0 {
            return cached;
        }
        let mut best = u64::MAX;
        let mut i = 0;
        while i < CALIBRATION_ROUNDS {
            let start = tsc_start();
            let end = tsc_stop();
            let delta = end.wrapping_sub(start);
            if delta < best {
                best = delta;
            }
            i += 1;
        }
        let best = best.max(1);
        CLOCK_OVERHEAD.store(best, Ordering::Relaxed);
        best
    }

    #[inline(never)]
    fn clock_push(delta: u64) {
        let idx = CLOCK_COUNT.fetch_add(1, Ordering::Relaxed);
        if idx < CLOCK_MAX_SAMPLES {
            unsafe {
                (&raw mut CLOCK_SAMPLES)
                    .cast::<Cycles>()
                    .add(idx)
                    .write(Cycles(delta));
            }
        }
    }

    #[inline(always)]
    fn clock_set_batch(n: u64) {
        CLOCK_BATCH.store(n.max(1), Ordering::Relaxed);
    }

    let n: u64 = REPETITIONS;
    if n > 0 {
        let overhead = clock_overhead();
        let target_samples: u64 = 10_000;
        let max_cap = CLOCK_MAX_SAMPLES as u64;
        let samples = n.min(target_samples).min(max_cap).max(1);
        let batch = (n / samples).max(1);
        clock_set_batch(batch);

        let mut done = 0u64;
        let mut s = 0u64;
        while s < samples {
            let mut iter = batch;
            if s + 1 == samples {
                iter = n.saturating_sub(done);
            }
            if iter == 0 {
                break;
            }
            let start = tsc_start();
            let mut i = 0u64;
            while i < iter {
                let _ = ::core::hint::black_box(run());
                i += 1;
            }
            let end = tsc_stop();
            let elapsed = end.wrapping_sub(start).saturating_sub(overhead);
            clock_push(elapsed);
            done += iter;
            s += 1;
        }
    }
}
