use super::prelude::*;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Debug)]
pub struct UQ8<const FRAC_BITS: u8 = 2>(pub u8);

impl<const FRAC_BITS: u8> UQ8<FRAC_BITS> {
    pub const SCALE: u8 = {
        assert!(FRAC_BITS < 8, "FRAC_BITS must be less than 8 to fit in u8");
        1u8 << FRAC_BITS
    };
    const HALF: u16 = (Self::SCALE as u16) >> 1;

    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(Self::SCALE);
    pub const MAX: Self = Self(u8::MAX);

    #[inline(always)]
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }

    #[inline(always)]
    pub const fn to_raw(self) -> u8 {
        self.0
    }

    #[inline(always)]
    pub const fn from_integer(val: u8) -> Self {
        Self(val.saturating_mul(Self::SCALE))
    }

    #[inline]
    pub fn try_from_raw_str(s: &str) -> Option<Self> {
        s.trim().parse::<u8>().ok().map(Self)
    }

    #[inline]
    pub fn try_from_raw_bytes(bytes: &[u8]) -> Option<Self> {
        core::str::from_utf8(bytes)
            .ok()
            .and_then(Self::try_from_raw_str)
    }

    #[inline]
    pub fn from_raw_str(s: &str) -> Self {
        Self::try_from_raw_str(s).unwrap_or(Self::ZERO)
    }

    #[inline]
    pub fn from_raw_bytes(bytes: &[u8]) -> Self {
        Self::try_from_raw_bytes(bytes).unwrap_or(Self::ZERO)
    }

    #[inline(always)]
    pub const fn as_uq16(self) -> UQ16<FRAC_BITS> {
        UQ16(self.0 as u16)
    }

    #[inline(always)]
    pub const fn as_uq32(self) -> UQ32<FRAC_BITS> {
        UQ32(self.0 as u32)
    }

    #[inline(always)]
    pub const fn as_uq64(self) -> UQ64<FRAC_BITS> {
        UQ64(self.0 as u64)
    }

    #[inline(always)]
    const fn sat_from(v: u32) -> Self {
        Self(if v > u8::MAX as u32 { u8::MAX } else { v as u8 })
    }

    #[inline(always)]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    #[inline(always)]
    pub const fn saturating_sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    #[inline(always)]
    pub const fn mul(self, rhs: Self) -> Self {
        let p = (self.0 as u16) * (rhs.0 as u16) + Self::HALF;
        Self::sat_from((p >> FRAC_BITS) as u32)
    }

    #[inline(always)]
    pub const fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.0 == 0 {
            return None;
        }
        let n = ((self.0 as u16) << FRAC_BITS) + (rhs.0 >> 1) as u16;
        Some(Self::sat_from((n / rhs.0 as u16) as u32))
    }

    #[inline(always)]
    pub const fn div(self, rhs: Self) -> Self {
        match self.checked_div(rhs) {
            Some(q) => q,
            None => Self::ZERO,
        }
    }

    #[inline(always)]
    pub const fn mul_div_u8(self, rhs: Self, div: u8) -> Self {
        if div == 0 {
            return Self::ZERO;
        }
        let prod = (self.0 as u32) * (rhs.0 as u32);
        let denom = (div as u32) << FRAC_BITS;
        Self::sat_from((prod + (denom >> 1)) / denom)
    }
}

impl<const FRAC_BITS: u8> core::ops::Add for UQ8<FRAC_BITS> {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        self.saturating_add(rhs)
    }
}

impl<const FRAC_BITS: u8> core::ops::Sub for UQ8<FRAC_BITS> {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        self.saturating_sub(rhs)
    }
}

impl<const FRAC_BITS: u8> core::ops::AddAssign for UQ8<FRAC_BITS> {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        *self = self.saturating_add(rhs);
    }
}

impl<const FRAC_BITS: u8> core::ops::SubAssign for UQ8<FRAC_BITS> {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.saturating_sub(rhs);
    }
}

impl<const FRAC_BITS: u8> core::ops::Mul for UQ8<FRAC_BITS> {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        UQ8::<FRAC_BITS>::mul(self, rhs)
    }
}

impl<const FRAC_BITS: u8> core::ops::MulAssign for UQ8<FRAC_BITS> {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        *self = UQ8::<FRAC_BITS>::mul(*self, rhs);
    }
}

impl<const FRAC_BITS: u8> core::ops::Div for UQ8<FRAC_BITS> {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self {
        UQ8::<FRAC_BITS>::div(self, rhs)
    }
}

impl<const FRAC_BITS: u8> core::ops::DivAssign for UQ8<FRAC_BITS> {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        *self = UQ8::<FRAC_BITS>::div(*self, rhs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = {
        let x = UQ8::<2>::ONE.saturating_add(UQ8::<2>(1));
        assert!(x.mul(UQ8::<2>::ONE).0 == 5);
        assert!(UQ8::<2>::ONE.mul_div_u8(UQ8::<2>::ONE, 2).0 == 2);
    };

    fn rnd(n: u32, d: u32) -> u8 {
        ((2 * n + d) / (2 * d)).min(255) as u8
    }

    macro_rules! for_all_frac_bits {
        ($f:ident) => {
            $f::<0>();
            $f::<1>();
            $f::<2>();
            $f::<3>();
            $f::<4>();
            $f::<5>();
            $f::<6>();
            $f::<7>();
        };
    }

    fn check_mul_div<const F: u8>() {
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                let (x, y) = (UQ8::<F>(a), UQ8::<F>(b));
                let prod = a as u32 * b as u32;
                assert_eq!(x.mul(y).0, rnd(prod, 1u32 << F), "mul F={F} a={a} b={b}");
                if b == 0 {
                    assert_eq!(x.checked_div(y), None);
                    assert_eq!(x.div(y), UQ8::<F>::ZERO);
                } else {
                    let want = rnd((a as u32) << F, b as u32);
                    assert_eq!(x.div(y).0, want, "div F={F} a={a} b={b}");
                    assert_eq!(x.checked_div(y), Some(UQ8::<F>(want)));
                }
            }
        }
    }

    fn check_mul_div_u8<const F: u8>() {
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                let prod = a as u32 * b as u32;
                for d in 1..=255u8 {
                    let got = UQ8::<F>(a).mul_div_u8(UQ8::<F>(b), d).0;
                    let want = rnd(prod, (d as u32) << F);
                    assert_eq!(got, want, "mul_div_u8 F={F} a={a} b={b} d={d}");
                }
                assert_eq!(UQ8::<F>(a).mul_div_u8(UQ8::<F>(b), 0), UQ8::<F>::ZERO);
            }
        }
    }

    #[test]
    fn exhaustive_mul_div() {
        for_all_frac_bits!(check_mul_div);
    }

    #[test]
    fn exhaustive_mul_div_u8() {
        for_all_frac_bits!(check_mul_div_u8);
    }

    #[test]
    fn mul_div_u8_regression_saturating_add() {
        assert_eq!(UQ8::<7>(255).mul_div_u8(UQ8::<7>(255), 8), UQ8::<7>(64));
    }

    #[test]
    fn basics() {
        assert_eq!(UQ8::<2>::ONE.0, 4);
        assert_eq!(UQ8::<7>::ONE.0, 128);
        assert_eq!(UQ8::<0>::from_integer(7).0, 7);
        assert_eq!(UQ8::<2>::from_integer(100), UQ8::<2>(255));
        assert_eq!(UQ8::<2>(250) + UQ8::<2>(250), UQ8::<2>::MAX);
        assert_eq!(UQ8::<2>(3) - UQ8::<2>(5), UQ8::<2>::ZERO);
    }

    #[test]
    fn parse() {
        assert_eq!(UQ8::<2>::try_from_raw_str(" 12 "), Some(UQ8::<2>(12)));
        assert_eq!(UQ8::<2>::try_from_raw_str("256"), None);
        assert_eq!(UQ8::<2>::try_from_raw_str("x"), None);
        assert_eq!(UQ8::<2>::from_raw_str("x"), UQ8::<2>::ZERO);
        assert_eq!(UQ8::<2>::from_raw_bytes(b"200"), UQ8::<2>(200));
        assert_eq!(UQ8::<2>::try_from_raw_bytes(&[0xff, 0xfe]), None);
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    pub struct UQ16<const FRAC_BITS: u8>(pub u16);
    pub struct UQ32<const FRAC_BITS: u8>(pub u32);
    pub struct UQ64<const FRAC_BITS: u8>(pub u64);

    fn expected_round_u8(num: u32, den: u32) -> u8 {
        let q = num / den;
        let rem = num % den;
        let round_up = if rem * 2 >= den { 1 } else { 0 };
        q.saturating_add(round_up).min(u8::MAX as u32) as u8
    }

    #[kani::proof]
    fn check_sat_add_and_sub() {
        let a = UQ8::<2>::from_raw(kani::any());
        let b = UQ8::<2>::from_raw(kani::any());

        let sum = a.saturating_add(b);
        assert_eq!(sum.0, a.0.saturating_add(b.0));
        assert_eq!(sum, a + b);

        let diff = a.saturating_sub(b);
        assert_eq!(diff.0, a.0.saturating_sub(b.0));
        assert_eq!(diff, a - b);
    }

    #[kani::proof]
    fn check_mul_matches_rounding() {
        let a = UQ8::<2>::from_raw(kani::any());
        let b = UQ8::<2>::from_raw(kani::any());

        let got = a.mul(b);
        let want = expected_round_u8((a.0 as u32) * (b.0 as u32), 1u32 << 2);
        assert_eq!(got.0, want);
        assert_eq!(got, a * b);
    }

    #[kani::proof]
    fn check_div_and_checked_div() {
        let a = UQ8::<2>::from_raw(kani::any());
        let b = UQ8::<2>::from_raw(kani::any());

        if b.0 == 0 {
            assert_eq!(a.checked_div(b), None);
            assert_eq!(a.div(b), UQ8::<2>::ZERO);
        } else {
            let want = expected_round_u8((a.0 as u32) << 2, b.0 as u32);
            assert_eq!(a.checked_div(b), Some(UQ8::<2>(want)));
            assert_eq!(a.div(b), UQ8::<2>(want));
            assert_eq!(a / b, UQ8::<2>(want));
        }
    }

    #[kani::proof]
    fn check_mul_div_u8() {
        let a = UQ8::<2>::from_raw(kani::any());
        let b = UQ8::<2>::from_raw(kani::any());
        let d: u8 = kani::any();

        let got = a.mul_div_u8(b, d);
        if d == 0 {
            assert_eq!(got, UQ8::<2>::ZERO);
        } else {
            let want = expected_round_u8((a.0 as u32) * (b.0 as u32), (d as u32) << 2);
            assert_eq!(got.0, want);
        }
    }

    #[kani::proof]
    fn check_parse_raw_str_never_panics() {
        let bytes: [u8; 4] = kani::any();
        kani::assume(bytes.iter().all(|&c| c.is_ascii()));

        if let Ok(s) = core::str::from_utf8(&bytes) {
            let parsed = UQ8::<2>::try_from_raw_str(s);
            let fallback = UQ8::<2>::from_raw_str(s);
            match parsed {
                Some(v) => assert_eq!(fallback, v),
                None => assert_eq!(fallback, UQ8::<2>::ZERO),
            }
        }
    }
}
