pub mod console;
pub mod display;

#[cfg(feature = "raspi")]
mod raspberrypi;

#[cfg(feature = "generic-uefi")]
mod generic_uefi;

pub fn console() -> impl core::fmt::Write {
    console::GenericWriter
}
