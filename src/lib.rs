#![cfg_attr(feature = "bench", feature(test))]
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

pub trait Assign<T> {
    fn assign_to(self, dest: &mut T);
}

impl<T> Assign<T> for T {
    #[inline(always)]
    fn assign_to(self, dest: &mut T) {
        *dest = self;
    }
}

pub mod linux;
pub mod macros;
pub mod math;
pub mod ring;
pub mod trace;

pub mod prelude {
    pub use super::linux::prelude::*;
    pub use super::math::prelude::*;
    pub use super::ring::prelude::*;
    pub use super::trace::prelude::*;
    pub use crate::{dbook, kmain, page, sbook};
}
