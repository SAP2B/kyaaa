#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Debug)]
pub struct IQ64<const DECIMALS: u8 = 2>(pub i64);

impl<const DECIMALS: u8> IQ64<DECIMALS> {
    const _ASSERT: () = assert!(DECIMALS < 20, "DECIMALS must be less than 20 to fit in i64");

    pub const SCALE: i64 = POW10[DECIMALS as usize] as i64;
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(Self::SCALE);

    #[inline(always)]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    #[inline(always)]
    pub const fn to_raw(self) -> i64 {
        self.0
    }

    #[inline(always)]
    pub const fn from_integer(val: i64) -> Self {
        Self(val * Self::SCALE)
    }

    #[inline(always)]
    pub fn parse_ascii(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return Self::ZERO;
        }

        let (is_neg, rest) = match bytes[0] {
            b'-' => (true, &bytes[1..]),
            b'+' => (false, &bytes[1..]),
            _ => (false, bytes),
        };

        let uq = UQ64::<DECIMALS>::parse_ascii(rest);
        let val = uq.0 as i64;

        Self(if is_neg { -val } else { val })
    }

    #[inline(always)]
    pub const fn mul(self, rhs: Self) -> Self {
        let prod = (self.0 as i128) * (rhs.0 as i128);
        let scale = Self::SCALE as i128;
        let half = scale / 2;
        let rounded = if prod >= 0 {
            (prod + half) / scale
        } else {
            (prod - half) / scale
        };
        Self(rounded as i64)
    }

    #[inline(always)]
    pub const fn div(self, rhs: Self) -> Self {
        if rhs.0 == 0 {
            return Self::ZERO;
        }
        let dividend = (self.0 as i128) * (Self::SCALE as i128);
        let divisor = rhs.0 as i128;
        let half = divisor.abs() / 2;
        let rounded = if dividend >= 0 {
            (dividend + half) / divisor
        } else {
            (dividend - half) / divisor
        };
        Self(rounded as i64)
    }

    #[inline(always)]
    pub const fn mul_div_i64(self, rhs: Self, div: i64) -> Self {
        if div == 0 {
            return Self::ZERO;
        }
        let prod = (self.0 as i128) * (rhs.0 as i128);
        let scale = Self::SCALE as i128;
        let step_half = scale / 2;
        let step = if prod >= 0 {
            (prod + step_half) / scale
        } else {
            (prod - step_half) / scale
        };
        let d = div as i128;
        let d_half = d.abs() / 2;
        let rounded = if step >= 0 {
            (step + d_half) / d
        } else {
            (step - d_half) / d
        };
        Self(rounded as i64)
    }
}

impl<const DECIMALS: u8> core::ops::Add for IQ64<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl<const DECIMALS: u8> core::ops::Sub for IQ64<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl<const DECIMALS: u8> core::ops::Neg for IQ64<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl<const DECIMALS: u8> core::ops::AddAssign for IQ64<DECIMALS> {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.wrapping_add(rhs.0);
    }
}

impl<const DECIMALS: u8> core::ops::SubAssign for IQ64<DECIMALS> {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0.wrapping_sub(rhs.0);
    }
}

impl<const DECIMALS: u8> core::ops::Mul for IQ64<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        self.mul(rhs)
    }
}

impl<const DECIMALS: u8> core::ops::MulAssign for IQ64<DECIMALS> {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        *self = self.mul(rhs);
    }
}

impl<const DECIMALS: u8> core::ops::Div for IQ64<DECIMALS> {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self {
        self.div(rhs)
    }
}

impl<const DECIMALS: u8> core::ops::DivAssign for IQ64<DECIMALS> {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        *self = self.div(rhs);
    }
}
