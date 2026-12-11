#![no_std]
#![no_main]

use kyaaa::prelude::*;

kmain!(
    align(64);

    fn kmain(_sp: *const usize) -> i32 {
        #[cfg(feature = "example")]
        kyaaa::marcos::sbook::example::run();
        #[cfg(all(feature = "clock", feature = "example"))]
        kyaaa::macros::sbook::example::clock();
        0
    }
);
