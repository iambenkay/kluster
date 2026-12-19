use super::{cpu::BootCpu, exception::install_boot_vectors};
use crate::boot::BootInfo;
use core::{arch::asm, mem::MaybeUninit};

#[repr(C, align(4096))]
struct Stack<const N: usize> {
    guard: [u8; 4096],
    bytes: [u8; N],
}

static mut STACK: MaybeUninit<Stack<131072>> = MaybeUninit::uninit();
#[unsafe(no_mangle)]
static mut FAULT_STACK: MaybeUninit<Stack<16384>> = MaybeUninit::uninit();
static mut BOOT: MaybeUninit<BootInfo> = MaybeUninit::uninit();

impl BootCpu {
    pub fn report_entry(&self) {
        crate::println!("Kluster boot EL{}", self.exception_level);
        assert!(
            matches!(self.exception_level, 1 | 2),
            "Expected EL1 or EL2 firmware entry"
        );
    }
}

pub fn enter_kernel(info: BootInfo, entry: extern "C" fn(&'static BootInfo) -> !) -> ! {
    let level = info.cpu.exception_level;
    let ptr = (&raw mut BOOT).cast::<BootInfo>();
    let stack = (&raw mut STACK).wrapping_add(1);
    // Only the boot core runs. No pointers into the old stack survive the switch.
    unsafe {
        ptr.write(info);
        if level == 2 {
            asm!(
                "msr hcr_el2, {rw}",
                "msr cptr_el2, {cptr}",
                "msr sctlr_el1, {control}",
                "msr cpacr_el1, {fp}",
                "msr sp_el1, {stack}",
                "msr spsr_el2, {masked_el1h}",
                "msr elr_el2, {entry}",
                "mrs x1, vbar_el2",
                "msr vbar_el1, x1",
                "isb",
                "eret",
                rw = in(reg) 1u64 << 31, cptr = in(reg) 0x33ffu64,
                control = in(reg) 0x30d0_0800u64, fp = in(reg) 3u64 << 20,
                masked_el1h = in(reg) 0x3c5u64, stack = in(reg) stack,
                entry = in(reg) entry, in("x0") ptr, options(noreturn)
            );
        }
        asm!(
            "msr spsel, #1",
            "mov sp, {stack}",
            "br {entry}",
            stack = in(reg) stack, entry = in(reg) entry,
            in("x0") ptr, options(noreturn)
        );
    }
}

pub fn report_state() {
    install_boot_vectors();
    let cpu = BootCpu::detect();
    assert_eq!(cpu.exception_level, 1);
    crate::println!(
        "CPU EL{} MIDR: {:#010x} MPIDR: {:#018x}",
        cpu.exception_level,
        cpu.midr,
        cpu.mpidr
    );
    crate::println!("Boot vectors installed");
}

#[cfg(not(feature = "smoke-guard"))]
pub fn finish_boot() -> ! {
    #[cfg(feature = "smoke-exception")]
    unsafe {
        asm!("brk #0x42", options(noreturn));
    }

    #[cfg(feature = "smoke-abort")]
    {
        unsafe { asm!("ldxr xzr, [{address}]", address = in(reg) 0x80001u64) };
        panic!("unaligned exclusive load returned");
    }

    #[cfg(not(any(feature = "smoke-exception", feature = "smoke-abort")))]
    {
        crate::println!("Boot complete");
        super::cpu::wait_forever()
    }
}

pub(super) fn stack_guards() -> [u64; 2] {
    [(&raw mut STACK) as u64, (&raw mut FAULT_STACK) as u64]
}

#[cfg(feature = "smoke-guard")]
pub fn probe_guard(address: u64) -> ! {
    crate::println!("Guard probe: {:#018x}", address);
    unsafe { asm!("ldr xzr, [{}]", in(reg) address) };
    panic!("Guard page was accessible")
}
