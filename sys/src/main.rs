#![cfg_attr(target_arch = "mips", feature(asm_experimental_arch))]
#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]
#![allow(dead_code)]

pub mod arch;
pub mod fs;
pub mod io;
pub mod proc;
pub mod trap;
pub mod tty;

#[cfg(unix)]
fn main() {
    crate::arch::host::boot::boot();
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    loop {}
}

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    loop {}
}
