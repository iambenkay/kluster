mod acpi;
mod frame;
mod image;
pub mod memory;

use super::display::FrameConfig;
use crate::types::KernelResult;
use core::fmt::{Arguments, Write};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static FIRMWARE: AtomicBool = AtomicBool::new(true);
static UART: AtomicUsize = AtomicUsize::new(0);

pub fn prepare() {
    UART.store(acpi::console_address().unwrap_or(0), Ordering::Relaxed);
}

pub fn frame_config() -> KernelResult<FrameConfig> {
    let config = frame::get_uefi_frame_config();
    if config.is_err() && UART.load(Ordering::Relaxed) == 0 {
        panic!("UEFI handoff requires a linear framebuffer or a supported serial console");
    }
    config
}

pub fn diagnostics(args: Arguments) {
    if FIRMWARE.load(Ordering::Relaxed) {
        uefi::system::with_stdout(|out| {
            let _ = out.write_fmt(args);
        });
    } else {
        let base = UART.load(Ordering::Relaxed);
        if base != 0 {
            let _ = super::pl011::Pl011(base).write_fmt(args);
        }
    }
}

#[uefi::entry]
fn firmware_entry() -> uefi::Status {
    crate::kernel::main(0);
}
