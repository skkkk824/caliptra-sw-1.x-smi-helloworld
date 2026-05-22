// Licensed under the Apache-2.0 license

//! Minimal Caliptra ROM-resident hello (UART via test-harness `println!`).

#![no_main]
#![no_std]

#[allow(unused_imports)]
use caliptra_test_harness::{self, println};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
extern "C" fn main() {
    println!("hello_world");
    loop {}
}
