pub mod display;

#[cfg(any(feature = "raspi"))]
mod raspberrypi;

#[cfg(any(feature = "generic-uefi"))]
mod generic_uefi;

pub fn console() -> impl core::fmt::Write {
    #[cfg(any(feature = "raspi"))]
    return raspberrypi::console::RaspiWriter;

    #[cfg(any(feature = "generic-uefi"))]
    generic_uefi::console::UefiWriter
}
