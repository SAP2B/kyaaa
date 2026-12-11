#![no_std]
#![no_main]

use kyaaa::prelude::*;

kmain!(
    align(64);

    fn kmain(_sp: *const usize) -> i32 {
        #[cfg(feature = "example")]
        kyaaa::math::fp::branchless::ofi::example::run();
        #[cfg(all(feature = "clock", feature = "example"))]
        kyaaa::math::fp::branchless::ofi::example::clock();
        0
    }
);
