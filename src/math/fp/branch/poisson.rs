use crate::page;

page!(
    pub align(8) struct PoissonQuery {
        k: u32,
        lambda_q16: u32,
    }
);

/// `round(e^(-i) * 2^32)` for `i = 0..=20`, as `u64` so entry 0 is exactly `2^32`.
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

const EXP_NEG_MAX_INT: u32 = 20;
const LAMBDA_MAX_Q16: u32 = EXP_NEG_MAX_INT << 16;
const K_MAX: usize = 64;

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
fn exp_neg_q32(lambda_q16: u32) -> u64 {
    if lambda_q16 == 0 {
        return 1u64 << 32;
    }

    let lambda = if lambda_q16 > LAMBDA_MAX_Q16 {
        LAMBDA_MAX_Q16 as u64
    } else {
        lambda_q16 as u64
    };

    let int_part = (lambda >> 16) as usize;
    let frac_q16 = lambda & 0xFFFF;
    let int_factor = EXP_NEG_INT_Q32[int_part];

    if frac_q16 == 0 {
        return int_factor;
    }

    let frac_idx = (frac_q16 >> 12) as usize;
    let d_q16 = frac_q16 & 0x0FFF;
    let base = EXP_NEG_FRAC_Q32[frac_idx];

    if d_q16 == 0 {
        return ((int_factor as u128 * base as u128) >> 32) as u64;
    }

    let quad_i64 = ((d_q16 * d_q16) >> 17) as i64;
    let correction = (65_536i64 + quad_i64 - (d_q16 as i64)) as u64;
    let frac_factor = (base * correction) >> 16;

    ((int_factor as u128 * frac_factor as u128) >> 32) as u64
}

#[inline(always)]
pub fn poisson_pmf(q: &PoissonQuery) -> u32 {
    if q.lambda_q16 == 0 {
        return if q.k == 0 { u32::MAX } else { 0 };
    }

    if q.k > K_MAX as u32 {
        return 0;
    }

    let mut p = exp_neg_q32(q.lambda_q16) as u128;
    if q.k == 0 {
        return if p > u32::MAX as u128 {
            u32::MAX
        } else {
            p as u32
        };
    }

    let lambda = q.lambda_q16 as u128;
    let k = q.k as usize;

    for &recip in &RECIP_Q32[1..=k] {
        p = (p * lambda * (recip as u128)) >> 48;
        if p == 0 {
            return 0;
        }
    }

    if p > u32::MAX as u128 {
        u32::MAX
    } else {
        p as u32
    }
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
        // λ == 0: saída rápida para k == 0 e k > 0
        let q_zero_k0 = black_box(PoissonQuery {
            k: 0,
            lambda_q16: 0,
        });
        black_box(poisson_pmf(&q_zero_k0));

        let q_zero_k3 = black_box(PoissonQuery {
            k: 3,
            lambda_q16: 0,
        });
        black_box(poisson_pmf(&q_zero_k3));

        // k > K_MAX: saída antecipada antes de calcular exp(-λ)
        let q_k_over = black_box(PoissonQuery {
            k: 128,
            lambda_q16: 5 << 16,
        });
        black_box(poisson_pmf(&q_k_over));

        // λ inteiro (frac_q16 == 0) e k == 0
        let q_int_k0 = black_box(PoissonQuery {
            k: 0,
            lambda_q16: 5 << 16,
        });
        black_box(poisson_pmf(&q_int_k0));

        // λ com parte fracionária (frac_idx != 0 e d_q16 != 0) + laço parcial
        let q_frac = black_box(PoissonQuery {
            k: 8,
            lambda_q16: (4 << 16) + 0x2800,
        });
        black_box(poisson_pmf(&q_frac));

        // Underflow precoce no laço (p == 0 antes de chegar ao fim de k)
        let q_underflow = black_box(PoissonQuery {
            k: 32,
            lambda_q16: 1 << 16,
        });
        black_box(poisson_pmf(&q_underflow));
    }

    #[cfg(feature = "clock")]
    pub fn clock() {
        crate::trace::clock::start(run);
    }
}
