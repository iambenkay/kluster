#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;

pub use arch::cpu::{BootCpu, wait_forever};
pub use arch::exception::install_boot_vectors;
pub use arch::mmu::enable_memory;
#[cfg(not(feature = "smoke-guard"))]
pub use arch::transition::finish_boot;
#[cfg(feature = "smoke-guard")]
pub use arch::transition::probe_guard;
pub use arch::transition::{enter_kernel, report_state};
