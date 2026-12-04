use super::prelude::*;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Debug)]
pub struct UQ16<const DECIMALS: u8 = 2>(pub u16);

impl<const DECIMALS: u8> UQ16<DECIMALS> {
    const _ASSERT: () = assert!(DECIMALS < 5, "DECIMALS must be less than 5 to fit in u16");

    pub const SCALE: u16 = POW10[DECIMALS as usize] as u16;
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(Self::SCALE);
    pub const MAX: Self = Self(u16::MAX);

    #[inline(always)]
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    #[inline(always)]
    pub const fn to_raw(self) -> u16 {
        self.0
    }

    #[inline(always)]
    pub const fn from_integer(val: u16) -> Self {
        Self(val.saturating_mul(Self::SCALE))
    }

    #[inline(always)]
    pub fn parse_ascii(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return Self::ZERO;
        }

        let dot_idx = bytes.iter().position(|&b| b == b'.').unwrap_or(bytes.len());

        let mut int_part = 0u16;
        for &b in &bytes[..dot_idx] {
            if !b.is_ascii_digit() {
                return Self::ZERO;
            }
            int_part = int_part
                .saturating_mul(10)
                .saturating_add((b - b'0') as u16);
        }

        let mut frac_part = 0u16;
        let mut frac_len = 0u8;

        if dot_idx < bytes.len() {
            for &b in &bytes[dot_idx + 1..] {
                if frac_len >= DECIMALS {
                    break;
                }
                if !b.is_ascii_digit() {
                    return Self::ZERO;
                }
                frac_part = frac_part
                    .saturating_mul(10)
                    .saturating_add((b - b'0') as u16);
                frac_len += 1;
            }
        }

        let pad = DECIMALS.saturating_sub(frac_len) as usize;
        let scale_pad = POW10.get(pad).copied().unwrap_or(1) as u16;
        frac_part = frac_part.saturating_mul(scale_pad);

        Self(
            int_part
                .saturating_mul(Self::SCALE)
                .saturating_add(frac_part),
        )
    }

    #[inline(always)]
    pub const fn as_uq32(self) -> UQ32<DECIMALS> {
        UQ32(self.0 as u32)
    }

    #[inline(always)]
    pub const fn as_uq64(self) -> UQ64<DECIMALS> {
        UQ64(self.0 as u64)
    }

    #[inline(always)]
    pub const fn mul(self, rhs: Self) -> Self {
        let prod = (self.0 as u32) * (rhs.0 as u32);
        let scale = Self::SCALE as u32;
        let out = prod.saturating_add(scale / 2) / scale;
        Self(if out > u16::MAX as u32 {
            u16::MAX
        } else {
            out as u16
        })
    }

    #[inline(always)]
    pub const fn div(self, rhs: Self) -> Self {
        if rhs.0 == 0 {
            return Self::ZERO;
        }
        let dividend = (self.0 as u32) * (Self::SCALE as u32);
        let divisor = rhs.0 as u32;
        let out = dividend.saturating_add(divisor / 2) / divisor;
        Self(if out > u16::MAX as u32 {
            u16::MAX
        } else {
            out as u16
        })
    }

    #[inline(always)]
    pub const fn mul_div_u16(self, rhs: Self, div: u16) -> Self {
        if div == 0 {
            return Self::ZERO;
        }
        let prod = (self.0 as u32) * (rhs.0 as u32);
        let scale = Self::SCALE as u32;
        let d = div as u32;
        if let Some(denom) = scale.checked_mul(d) {
            let out = prod.saturating_add(denom / 2) / denom;
            Self(if out > u16::MAX as u32 {
                u16::MAX
            } else {
                out as u16
            })
        } else {
            let step = prod.saturating_add(scale / 2) / scale;
            let out = step.saturating_add(d / 2) / d;
            Self(if out > u16::MAX as u32 {
                u16::MAX
            } else {
                out as u16
            })
        }
    }
}

impl<const DECIMALS: u8> core::ops::Add for UQ16<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }
}

impl<const DECIMALS: u8> core::ops::Sub for UQ16<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl<const DECIMALS: u8> core::ops::AddAssign for UQ16<DECIMALS> {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl<const DECIMALS: u8> core::ops::SubAssign for UQ16<DECIMALS> {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_sub(rhs.0);
    }
}

impl<const DECIMALS: u8> core::ops::Mul for UQ16<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        self.mul(rhs)
    }
}

impl<const DECIMALS: u8> core::ops::MulAssign for UQ16<DECIMALS> {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        *self = self.mul(rhs);
    }
}

impl<const DECIMALS: u8> core::ops::Div for UQ16<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self {
        self.div(rhs)
    }
}

impl<const DECIMALS: u8> core::ops::DivAssign for UQ16<DECIMALS> {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        *self = self.div(rhs);
    }
}
