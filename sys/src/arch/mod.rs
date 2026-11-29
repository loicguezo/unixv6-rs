#[cfg(all(target_os = "none", target_arch = "mips"))]
pub mod mips32;
#[cfg(all(target_os = "none", target_arch = "mips"))]
pub use mips32::*;

#[cfg(unix)]
pub mod host;
#[cfg(unix)]
pub use host::*;
