use super::syndrome::Syndrome;
use aarch64_cpu::asm::barrier;
use aarch64_cpu::registers::{
    CurrentEL, ELR_EL1, ELR_EL2, ELR_EL3, ESR_EL1, ESR_EL2, ESR_EL3, FAR_EL1, FAR_EL2, FAR_EL3,
    Readable, SPSR_EL1, SPSR_EL2, SPSR_EL3, VBAR_EL1, VBAR_EL2, VBAR_EL3, Writeable,
};

core::arch::global_asm!(include_str!("vectors.S"));

unsafe extern "C" {
    static boot_vectors: u8;
}

pub fn install_boot_vectors() {
    unsafe { core::arch::asm!("msr daifset, #0xf") };
    let base = core::ptr::addr_of!(boot_vectors) as u64;
    assert!(base.is_multiple_of(2048));
    match CurrentEL.read(CurrentEL::EL) {
        1 => VBAR_EL1.set(base),
        2 => VBAR_EL2.set(base),
        3 => VBAR_EL3.set(base),
        _ => crate::processors::wait_forever(),
    }
    barrier::isb(barrier::SY);
}

struct Fault {
    syndrome: Syndrome,
    return_address: u64,
    status: u64,
    address: u64,
}

impl Fault {
    fn capture(level: u64) -> Self {
        let (syndrome, return_address, status, address) = match level {
            1 => (ESR_EL1.get(), ELR_EL1.get(), SPSR_EL1.get(), FAR_EL1.get()),
            2 => (ESR_EL2.get(), ELR_EL2.get(), SPSR_EL2.get(), FAR_EL2.get()),
            3 => (ESR_EL3.get(), ELR_EL3.get(), SPSR_EL3.get(), FAR_EL3.get()),
            _ => crate::processors::wait_forever(),
        };
        Self {
            syndrome: Syndrome(syndrome),
            return_address,
            status,
            address,
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn report_boot_fault(slot: usize) -> ! {
    crate::panic_cfg::begin_fatal_report();
    let level = CurrentEL.read(CurrentEL::EL);
    let fault = Fault::capture(level);
    let kind = ["synchronous", "IRQ", "FIQ", "SError"][slot % 4];
    crate::println!("Exception: {} EL{} slot {}", kind, level, slot);
    crate::println!(
        "ELR: {:#018x} SPSR: {:#018x}",
        fault.return_address,
        fault.status
    );
    if slot.is_multiple_of(4) {
        crate::println!(
            "ESR: {:#018x} {}",
            fault.syndrome.0,
            fault.syndrome.describe()
        );
        if fault.syndrome.has_fault_address() {
            crate::println!("FAR: {:#018x}", fault.address);
        }
    }
    crate::processors::wait_forever()
}
