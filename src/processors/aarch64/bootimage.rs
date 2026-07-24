#[cfg(feature = "raspi")]
use core::arch::global_asm;

#[cfg(feature = "generic-uefi")]
use uefi::prelude::*;

#[cfg(feature = "raspi")]
global_asm!(
    include_str!("boot.S"),
    CONST_CORE_ID_MASK = const 0b11
);

#[cfg(feature = "raspi")]
#[unsafe(no_mangle)]
fn _start_rust() -> ! {
    crate::kernel::main()
}

#[cfg(feature = "generic-uefi")]
#[uefi::entry]
fn _start() -> Status {
    crate::println!("kluster: UEFI entry reached, stdout OK");
    loop {}
}
