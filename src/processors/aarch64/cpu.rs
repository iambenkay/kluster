use aarch64_cpu::asm;
use aarch64_cpu::registers::{CurrentEL, MIDR_EL1, MPIDR_EL1, Readable};

pub struct BootCpu {
    pub exception_level: u64,
    pub midr: u64,
    pub mpidr: u64,
}

impl BootCpu {
    pub fn detect() -> Self {
        Self {
            exception_level: CurrentEL.read(CurrentEL::EL),
            midr: MIDR_EL1.get(),
            mpidr: MPIDR_EL1.get(),
        }
    }
}

#[inline(always)]
pub fn wait_forever() -> ! {
    loop {
        asm::wfe()
    }
}
