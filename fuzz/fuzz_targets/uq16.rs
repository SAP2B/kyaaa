#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    kyaaa::math::uq16::fuzz::run(data);
});
