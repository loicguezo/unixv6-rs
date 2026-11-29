#![feature(asm_experimental_arch)]
#![no_std]
#![no_main]
#![allow(dead_code)]

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    loop {}
}
