use super::prelude::*;
use crate::page;

pub const LUT_STEP_RAW: u64 = 1_000_000;
pub const LUT_LEN: usize = 501;

const fn build_exp_neg_lut() -> [u32; LUT_LEN] {
    let mut table = [0u32; LUT_LEN];
    let mut i = 0;
    while i < LUT_LEN {
        let x = UQ64::<8>::from_raw((i as u64) * LUT_STEP_RAW);
        table[i] = Poisson::exp_neg(x).to_raw() as u32;
        i += 1;
    }
    table
}

pub const EXP_NEG_LUT_0_5: [u32; LUT_LEN] = build_exp_neg_lut();

page!(
    align(8) struct Poisson {
        lambda: UQ64,
        k: u64,
        prob: UQ64,
    }
);

impl Poisson {
    #[inline(always)]
    pub const fn new(lambda: UQ64) -> Self {
        Self {
            lambda,
            k: 0,
            prob: Self::exp_neg_lut(lambda),
        }
    }

    #[inline(always)]
    pub const fn exp_neg_lut(x: UQ64) -> UQ64 {
        let raw = x.to_raw();
        if raw % LUT_STEP_RAW == 0 {
            let idx = (raw / LUT_STEP_RAW) as usize;
            if idx < LUT_LEN {
                return UQ64::from_raw(EXP_NEG_LUT_0_5[idx] as u64);
            }
        }
        Self::exp_neg(x)
    }

    #[inline(always)]
    pub const fn next(&mut self) -> UQ64 {
        self.k += 1;
        let num = (self.prob.to_raw() as u128) * (self.lambda.to_raw() as u128);
        let scale = UQ64::<8>::SCALE as u128;
        let step = (num + scale / 2) / scale;
        let denom = self.k as u128;
        self.prob = UQ64::from_raw(((step + denom / 2) / denom) as u64);
        self.prob
    }

    #[inline(always)]
    pub const fn at(lambda: UQ64, target_k: u64) -> UQ64 {
        let mut p = Self::new(lambda);
        while p.k < target_k {
            p.next();
        }
        p.prob
    }

    #[inline(always)]
    const fn exp_neg(x: UQ64) -> UQ64 {
        const INTERNAL_SCALE: u128 = 1_000_000_000_000_000;
        const INTERNAL_HALF: u128 = INTERNAL_SCALE / 2;
        const LN2_INTERNAL: u128 = 693_147_180_559_945;

        let scale = UQ64::<8>::SCALE as u128;
        let xi = ((x.to_raw() as u128) * INTERNAL_SCALE + scale / 2) / scale;

        if xi == 0 {
            return UQ64::ONE;
        }

        let shift = (xi / LN2_INTERNAL) as u32;
        if shift >= 128 {
            return UQ64::ZERO;
        }

        let r = xi % LN2_INTERNAL;
        let mut term = INTERNAL_SCALE;
        let mut sum = INTERNAL_SCALE;
        let mut i: u128 = 1;

        while i <= 20 {
            term = ((term * r + INTERNAL_HALF) / INTERNAL_SCALE) / i;
            if term == 0 {
                break;
            }
            if (i & 1) == 1 {
                sum = sum.saturating_sub(term);
            } else {
                sum = sum.saturating_add(term);
            }
            i += 1;
        }

        let res = sum / (1u128 << shift);
        UQ64::from_raw(((res * scale + INTERNAL_HALF) / INTERNAL_SCALE) as u64)
    }
}
