#![no_std]
#![no_main]

pub mod contracts;
pub mod macros;
pub mod std;

pub mod prelude {
    pub use crate::contracts::*;
    pub use crate::macros::prelude::*;
    pub use crate::std::prelude::*;
    pub use crate::{clock, dbook, kmain, page, sbook};
}
