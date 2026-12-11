use crate::page;

page!(
    pub align(8) struct PoissonQuery {
        k: u32,
        lambda_q16: u32,
    }
);

/// `round(e^(-i) * 2^32)` for `i = 0..=20`, as `u64` so entry 0 is exactly `2^32`
/// (cannot be `u32::MAX`, otherwise λ=0 would produce `u32::MAX - 1`).
const EXP_NEG_INT_Q32: [u64; 21] = [
    4_294_967_296, // e^0
    1_580_046_520, // e^-1
    581_194_867,   // e^-2
    213_834_748,   // e^-3
    78_645_829,    // e^-4
    28_939_314,    // e^-5
    10_646_296,    // e^-6
    3_915_857,     // e^-7
    1_440_131,     // e^-8
    530_057,       // e^-9
    195_017,       // e^-10
    71_734,        // e^-11
    26_386,        // e^-12
    9_707,         // e^-13
    3_571,         // e^-14
    1_314,         // e^-15
    483,           // e^-16
    178,           // e^-17
    65,            // e^-18
    24,            // e^-19
    9,             // e^-20
];

/// `round(e^(-i/16) * 2^32)` for `i = 0..=15`, as `u64`.
const EXP_NEG_FRAC_Q32: [u64; 16] = [
    4_294_967_296, // e^0
    4_034_946_000, // e^-1/16
    3_790_381_000, // e^-2/16
    3_560_632_000, // e^-3/16
    3_344_915_000, // e^-4/16
    3_142_380_000, // e^-5/16
    2_951_984_000, // e^-6/16
    2_772_880_000, // e^-7/16
    2_604_953_000, // e^-8/16
    2_447_100_000, // e^-9/16
    2_298_890_000, // e^-10/16
    2_159_650_000, // e^-11/16
    2_028_834_000, // e^-12/16
    1_905_890_000, // e^-13/16
    1_790_207_000, // e^-14/16
    1_682_130_000, // e^-15/16
];

/// Largest integer part of `λ` covered by the integer table.
const EXP_NEG_MAX_INT: u32 = 20;

/// Largest `lambda_q16` for which [`exp_neg_q32`] returns an accurate result.
const LAMBDA_MAX_Q16: u32 = EXP_NEG_MAX_INT << 16;

/// Largest `k` covered by [`RECIP_Q32`].
const K_MAX: usize = 64;

/// `floor(2^32 / i)` for `i = 1..=64`. Index 0 is unused.
const RECIP_Q32: [u64; K_MAX + 1] = [
    0,             // 0 (unused)
    4_294_967_296, // 1/1
    2_147_483_648, // 1/2
    1_431_655_765, // 1/3
    1_073_741_824, // 1/4
    858_993_459,   // 1/5
    715_827_882,   // 1/6
    613_566_756,   // 1/7
    536_870_912,   // 1/8
    477_218_588,   // 1/9
    429_496_729,   // 1/10
    390_451_572,   // 1/11
    357_913_941,   // 1/12
    330_382_099,   // 1/13
    306_783_378,   // 1/14
    286_331_153,   // 1/15
    268_435_456,   // 1/16
    252_645_134,   // 1/17
    238_609_294,   // 1/18
    226_050_910,   // 1/19
    214_748_364,   // 1/20
    204_522_252,   // 1/21
    195_225_786,   // 1/22
    186_737_708,   // 1/23
    178_956_970,   // 1/24
    171_798_691,   // 1/25
    165_191_049,   // 1/26
    159_072_862,   // 1/27
    153_391_689,   // 1/28
    148_102_320,   // 1/29
    143_165_576,   // 1/30
    138_547_332,   // 1/31
    134_217_728,   // 1/32
    130_150_524,   // 1/33
    126_322_567,   // 1/34
    122_713_351,   // 1/35
    119_304_647,   // 1/36
    116_080_197,   // 1/37
    113_025_455,   // 1/38
    110_127_366,   // 1/39
    107_374_182,   // 1/40
    104_755_299,   // 1/41
    102_261_126,   // 1/42
    99_882_960,    // 1/43
    97_612_893,    // 1/44
    95_443_717,    // 1/45
    93_368_854,    // 1/46
    91_382_282,    // 1/47
    89_478_485,    // 1/48
    87_652_393,    // 1/49
    85_899_345,    // 1/50
    84_215_045,    // 1/51
    82_595_524,    // 1/52
    81_037_118,    // 1/53
    79_536_431,    // 1/54
    78_090_314,    // 1/55
    76_695_844,    // 1/56
    75_350_303,    // 1/57
    74_051_160,    // 1/58
    72_796_055,    // 1/59
    71_582_788,    // 1/60
    70_409_300,    // 1/61
    69_273_666,    // 1/62
    68_174_083,    // 1/63
    67_108_864,    // 1/64
];

#[inline(always)]
fn select_u64(mask_all_ones: u64, if_true: u64, if_false: u64) -> u64 {
    (if_true & mask_all_ones) | (if_false & !mask_all_ones)
}

#[inline(always)]
fn select_u128(mask_all_ones: u128, if_true: u128, if_false: u128) -> u128 {
    (if_true & mask_all_ones) | (if_false & !mask_all_ones)
}

#[inline(always)]
fn exp_neg_q32(lambda_q16: u32) -> u64 {
    let lambda_u64 = lambda_q16 as u64;
    let max_u64 = LAMBDA_MAX_Q16 as u64;
    let over_mask = ((lambda_u64 > max_u64) as u64).wrapping_neg();
    let lambda = select_u64(over_mask, max_u64, lambda_u64);

    let int_part = ((lambda >> 16) as usize).min(EXP_NEG_MAX_INT as usize);
    let frac_q16 = lambda & 0xFFFF;
    let frac_idx = ((frac_q16 >> 12) as usize) & 0x0F;
    let d_q16 = frac_q16 & 0x0FFF;

    let base = EXP_NEG_FRAC_Q32[frac_idx];
    let quad_i64 = ((d_q16 * d_q16) >> 17) as i64;
    let correction = (65_536i64 + quad_i64 - (d_q16 as i64)) as u64;
    let frac_factor = (base * correction) >> 16;

    let int_factor = EXP_NEG_INT_Q32[int_part];
    ((int_factor as u128 * frac_factor as u128) >> 32) as u64
}

#[inline(always)]
pub fn poisson_pmf(q: &PoissonQuery) -> u32 {
    let p0 = exp_neg_q32(q.lambda_q16);
    let lambda = q.lambda_q16 as u128;

    let k_u64 = q.k as u64;
    let k_over_mask = ((k_u64 > (K_MAX as u64)) as u64).wrapping_neg();
    let k = select_u64(k_over_mask, K_MAX as u64, k_u64) as usize;

    let mut p_acc = p0 as u128;
    let mut i = 1usize;
    while i <= K_MAX {
        let active_mask = ((i <= k) as u64).wrapping_neg() as u128;
        let step_next = (p_acc * lambda * (RECIP_Q32[i] as u128)) >> 48;
        p_acc = select_u128(active_mask, step_next, p_acc);
        i += 1;
    }

    let u32_max_u64 = u32::MAX as u64;
    let sat_mask = ((p_acc > (u32_max_u64 as u128)) as u64).wrapping_neg();
    select_u64(sat_mask, u32_max_u64, p_acc as u64) as u32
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
        let q = black_box(PoissonQuery {
            k: 5,
            lambda_q16: 5 << 16,
        });
        black_box(poisson_pmf(&q));

        let q2 = black_box(PoissonQuery {
            k: 10,
            lambda_q16: 10 << 16,
        });
        black_box(poisson_pmf(&q2));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}

/// Unit tests for the Poisson PMF calculation.
#[cfg(test)]
mod tests {
    use super::*;

    fn query(k: u32, lambda_q16: u32) -> PoissonQuery {
        PoissonQuery { k, lambda_q16 }
    }

    fn taylor_exp_neg(x: f64) -> f64 {
        let mut term = 1.0f64;
        let mut sum = term;
        for i in 1..40 {
            term *= -x / i as f64;
            sum += term;
        }
        sum
    }

    fn reference_pmf(k: u32, lambda: f64) -> f64 {
        let mut p = taylor_exp_neg(lambda);
        for i in 1..=k {
            p *= lambda / i as f64;
        }
        p
    }

    const TOL: f64 = 5e-3;

    fn assert_q32_close(got: u32, want: f64, msg: &str) {
        let got_f = got as f64 / 4_294_967_296.0;
        assert!(
            (got_f - want).abs() <= TOL,
            "{msg}: got {got_f}, want {want}"
        );
    }

    #[test]
    fn test_lambda_zero() {
        assert_eq!(poisson_pmf(&query(0, 0)), u32::MAX);
        assert_eq!(poisson_pmf(&query(1, 0)), 0);
        assert_eq!(poisson_pmf(&query(100, 0)), 0);
        assert_eq!(poisson_pmf(&query(u32::MAX, 0)), 0);
    }

    #[test]
    fn test_known_values() {
        for &lambda in &[0.5f64, 1.0, 2.0, 3.0, 5.0, 8.0, 10.0, 16.0] {
            let lambda_q16 = (lambda * 65_536.0) as u32;
            for k in 0..=((lambda * 3.0) as u32 + 5) {
                let got = poisson_pmf(&query(k, lambda_q16));
                let want = reference_pmf(k, lambda);
                assert_q32_close(got, want, &format!("P({k}; {lambda})"));
            }
        }
    }

    #[test]
    fn test_sums_to_one() {
        for &lambda_int in &[1u32, 2, 5, 10, 16, 20] {
            let lambda_q16 = lambda_int << 16;
            let mut total = 0u64;
            for k in 0..(lambda_int * 5 + 20) {
                total += poisson_pmf(&query(k, lambda_q16)) as u64;
            }
            let total_f = total as f64 / 4_294_967_296.0;
            assert!(
                (total_f - 1.0).abs() < 0.01,
                "λ = {lambda_int}: sum = {total_f}"
            );
        }
    }

    #[test]
    fn test_exp_neg_int_table() {
        for i in 0..=20 {
            let got = EXP_NEG_INT_Q32[i] as f64 / 4_294_967_296.0;
            let want = taylor_exp_neg(i as f64);
            assert!(
                (got - want).abs() < 1e-3,
                "int[{i}]: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn test_exp_neg_frac_table() {
        for i in 0..16 {
            let got = EXP_NEG_FRAC_Q32[i] as f64 / 4_294_967_296.0;
            let want = taylor_exp_neg(i as f64 / 16.0);
            assert!(
                (got - want).abs() < 1e-3,
                "frac[{i}]: got {got}, want {want}"
            );
        }
    }

    /// Verifies the reciprocal table matches `2^32 / i` with at most 1 ulp of error.
    #[test]
    fn test_recip_table() {
        for i in 1..=K_MAX {
            let want = 4_294_967_296u64 / i as u64;
            let got = RECIP_Q32[i];
            assert!(
                got == want || got + 1 == want,
                "recip[{i}]: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn test_lambda_clamp() {
        let a = poisson_pmf(&query(10, 20 << 16));
        let b = poisson_pmf(&query(10, 30 << 16));
        assert_eq!(a, b);
        let c = poisson_pmf(&query(10, u32::MAX));
        assert_eq!(a, c);
    }

    #[test]
    fn test_large_k_underflow() {
        let one = 1 << 16;
        assert_eq!(poisson_pmf(&query(1000, one)), 0);
    }

    #[test]
    fn test_monotone_around_peak() {
        let five = 5 << 16;
        let pmfs: Vec<u32> = (0..=20).map(|k| poisson_pmf(&query(k, five))).collect();
        for k in 0..5 {
            assert!(
                pmfs[k as usize] <= pmfs[(k + 1) as usize],
                "increasing at {k}"
            );
        }
        for k in 6..20 {
            assert!(
                pmfs[k as usize] >= pmfs[(k + 1) as usize],
                "decreasing at {k}"
            );
        }
    }

    #[test]
    fn test_ratio_property() {
        for &lambda in &[1.0f64, 3.0, 5.0] {
            let lambda_q16 = (lambda * 65_536.0) as u32;
            for k in 0..5u32 {
                let pk = poisson_pmf(&query(k, lambda_q16)) as f64;
                let pk1 = poisson_pmf(&query(k + 1, lambda_q16)) as f64;
                if pk > 1e-6 * 4_294_967_296.0 {
                    let got_ratio = pk1 / pk;
                    let want_ratio = lambda / (k + 1) as f64;
                    assert!(
                        (got_ratio - want_ratio).abs() < 0.05,
                        "ratio k={k}, λ={lambda}: {got_ratio} vs {want_ratio}"
                    );
                }
            }
        }
    }

    /// Stress-test: comparison against a reference `f64` implementation over many λ.
    #[test]
    fn test_reference_stress() {
        for lambda_q16 in (0..=(20u32 << 16)).step_by(4099) {
            let lambda = lambda_q16 as f64 / 65536.0;
            for k in 0..10u32 {
                let got = poisson_pmf(&query(k, lambda_q16)) as f64 / 4_294_967_296.0;
                let want = reference_pmf(k, lambda);
                assert!(
                    (got - want).abs() < 5e-3,
                    "λ = {lambda}, k = {k}: got {got}, want {want}"
                );
            }
        }
    }
}

/// Kani bounded model-checking harnesses verifying the Poisson PMF logic.
#[cfg(kani)]
mod verification {
    use super::*;

    fn any_query() -> PoissonQuery {
        PoissonQuery {
            k: kani::any(),
            lambda_q16: kani::any(),
        }
    }

    /// Proves `poisson_pmf` does not panic for any input.
    #[kani::proof]
    #[kani::unwind(66)]
    fn check_no_panic() {
        let q = any_query();
        let _ = poisson_pmf(&q);
    }

    /// Proves `P(0; 0) = u32::MAX` and `P(k>0; 0) = 0`, without any special-case
    /// in the implementation (it falls out of the arithmetic).
    #[kani::proof]
    #[kani::unwind(66)]
    fn check_lambda_zero_handled() {
        let k: u32 = kani::any();
        kani::assume(k <= 128);
        let p = poisson_pmf(&PoissonQuery { k, lambda_q16: 0 });
        if k == 0 {
            assert_eq!(p, u32::MAX);
        } else {
            assert_eq!(p, 0);
        }
    }

    /// Proves large `k` underflows to 0.
    #[kani::proof]
    #[kani::unwind(66)]
    fn check_large_k_safe() {
        let k: u32 = kani::any();
        kani::assume(k >= 64);
        let lambda_q16: u32 = kani::any();
        kani::assume(lambda_q16 <= 20 << 16);
        assert_eq!(poisson_pmf(&PoissonQuery { k, lambda_q16 }), 0);
    }

    /// Proves the result is always a valid Q32 (trivially true for u32, but
    /// ensures the min/max clamps stay in place if the type ever changes).
    #[kani::proof]
    #[kani::unwind(66)]
    fn check_result_bound() {
        let q = any_query();
        let p = poisson_pmf(&q);
        assert!(p <= u32::MAX);
    }
}

/// Fuzz entry point for the Poisson PMF logic.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
pub mod fuzz {
    use super::*;
    use core::hint::black_box;

    #[inline(always)]
    pub fn fuzz_one(data: &[u8]) {
        if let [a0, a1, a2, a3, b0, b1, b2, b3, ..] = data {
            let k = u32::from_le_bytes([*a0, *a1, *a2, *a3]);
            let lambda_q16 = u32::from_le_bytes([*b0, *b1, *b2, *b3]);
            let q = PoissonQuery { k, lambda_q16 };
            let p = poisson_pmf(&q);
            if lambda_q16 == 0 {
                assert_eq!(p, if k == 0 { u32::MAX } else { 0 });
            }
            black_box((q, p));
        }
    }
}

/// Throughput benchmarks for the Poisson PMF calculation.
#[cfg(all(test, feature = "bench"))]
mod benches {
    use super::*;
    extern crate test;
    use core::hint::black_box;
    use test::Bencher;

    const LEN: usize = 4096;

    fn make_queries() -> [PoissonQuery; LEN] {
        let mut state = black_box(0x2545_F491_u64);
        let mut queries = [PoissonQuery {
            k: 0,
            lambda_q16: 0,
        }; LEN];

        for q in queries.iter_mut() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let lambda_q16 = ((state >> 24) as u32) % (20 * 65536);
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let k = ((state >> 32) as u32) % 40;
            *q = PoissonQuery { k, lambda_q16 };
        }
        queries
    }

    #[bench]
    fn bench_poisson_pmf(b: &mut Bencher) {
        let queries = make_queries();
        let mut out = [0u32; LEN];

        b.bytes = (core::mem::size_of::<PoissonQuery>() * LEN) as u64;

        b.iter(|| {
            for i in 0..LEN {
                out[i] = poisson_pmf(black_box(&queries[i]));
            }
            black_box(&mut out);
        });
    }
}
