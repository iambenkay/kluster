pub mod console;
pub mod display;

#[cfg(any(feature = "raspi"))]
mod raspberrypi;

#[cfg(any(feature = "generic-uefi"))]
mod generic_uefi;

pub fn console() -> impl core::fmt::Write {
    console::GenericWriter
}
