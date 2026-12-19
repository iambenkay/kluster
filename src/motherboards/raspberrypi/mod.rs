mod cpu;
mod fdt;
pub mod frame;
pub mod mailbox;
pub mod memory;

pub use crate::processors::install_boot_vectors as prepare;
pub use frame::get_raspi_frame_config as frame_config;

pub fn diagnostics(_args: core::fmt::Arguments) {
    #[cfg(all(feature = "emulator", feature = "rpi4"))]
    {
        use core::fmt::Write;
        let _ = super::pl011::Pl011(0xfe20_1000).write_fmt(_args);
    }
}
