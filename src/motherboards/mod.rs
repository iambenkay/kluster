pub mod console;
pub mod display;

#[cfg(any(feature = "generic-uefi", all(feature = "emulator", feature = "rpi4")))]
mod pl011;

#[cfg(feature = "raspi")]
mod raspberrypi;
#[cfg(feature = "raspi")]
use raspberrypi as board;

#[cfg(feature = "generic-uefi")]
mod generic_uefi;
#[cfg(feature = "generic-uefi")]
use generic_uefi as board;

pub use board::{diagnostics, frame_config, memory::discover as discover_memory, prepare};
