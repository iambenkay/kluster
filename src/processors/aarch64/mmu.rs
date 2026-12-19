//! EL1 stage 1, 4 KiB granule, identity mapped TTBR0. TTBR1 walks are disabled.
use super::transition::stack_guards;
use crate::boot::BootInfo;
use crate::frames::FrameAllocator;
use crate::mappings::{Access, identity_map};
use crate::memory::PAGE_SIZE;
use core::arch::asm;

const BLOCK: u64 = 2 << 20;
const ADDRESS: u64 = 0x0000_ffff_ffff_f000;
const TABLE_OR_PAGE: u64 = 3;
const BLOCK_ENTRY: u64 = 1;
const MAIR: u64 = 0x44_04_ff; // Normal WB, Device-nGnRE, Normal non-cacheable.

fn attributes(access: Access) -> u64 {
    const READ_ONLY: u64 = 1 << 7;
    const INNER_SHAREABLE: u64 = 3 << 8;
    const ACCESSED: u64 = 1 << 10;
    const PXN: u64 = 1 << 53;
    const UXN: u64 = 1 << 54;
    let flags = match access {
        Access::Code => READ_ONLY,
        Access::ReadOnly => READ_ONLY | PXN,
        Access::Data => PXN,
        Access::Device => PXN | (1 << 2),
        Access::Framebuffer => PXN | (2 << 2),
    };
    ACCESSED | INNER_SHAREABLE | UXN | flags
}

struct Tables<'a> {
    frames: &'a mut FrameAllocator,
    root: u64,
}

fn new_table(frames: &mut FrameAllocator) -> u64 {
    let page = frames
        .allocate(1)
        .expect("Out of translation table frames")
        .start();
    // Allocated table pages remain pinned. Boot RAM is still identity mapped.
    unsafe { core::ptr::write_bytes(page as *mut u8, 0, PAGE_SIZE as usize) };
    page
}

impl Tables<'_> {
    fn map(&mut self, mut start: u64, end: u64, access: Access) {
        while start < end {
            let block = start.is_multiple_of(BLOCK) && end - start >= BLOCK;
            let (shift, kind, size) = if block {
                (21, BLOCK_ENTRY, BLOCK)
            } else {
                (12, TABLE_OR_PAGE, PAGE_SIZE)
            };
            let mut table = self.root;
            for level in [39, 30, 21, 12] {
                let index = (start >> level) & 511;
                // Tables are private to the boot core until activate().
                let slot = unsafe { &mut *((table as *mut u64).add(index as usize)) };
                if level == shift {
                    assert_eq!(*slot, 0, "Overlapping translation");
                    *slot = start | attributes(access) | kind;
                    break;
                }
                if *slot == 0 {
                    *slot = new_table(self.frames) | TABLE_OR_PAGE;
                }
                assert_eq!(*slot & 3, TABLE_OR_PAGE);
                table = *slot & ADDRESS;
            }
            start += size;
        }
    }
}

fn translation_control(info: &BootInfo) -> u64 {
    let features: u64;
    unsafe { asm!("mrs {}, id_aa64mmfr0_el1", out(reg) features) };
    assert_ne!((features >> 28) & 15, 15, "CPU lacks 4 KiB pages");
    let ips = (features & 15).min(5);
    let bits = [32, 36, 40, 42, 44, 48][ips as usize];
    assert!(
        info.memory.regions().iter().all(|r| r.end <= 1u64 << bits),
        "Memory exceeds supported physical address width"
    );
    // T0SZ=16, WBWA walks, inner-shareable, T1SZ=16, EPD1, TG1=4K.
    16 | (1 << 8) | (1 << 10) | (3 << 12) | (16 << 16) | (1 << 23) | (2 << 30) | (ips << 32)
}

unsafe fn activate(root: u64, control: u64) {
    // Execute the entire change in identity-mapped code without touching the stack.
    unsafe {
        asm!(
            "dsb sy",
            "mrs {sctlr}, sctlr_el1",
            "bic {sctlr}, {sctlr}, #1",
            "msr sctlr_el1, {sctlr}",
            "isb",
            "msr mair_el1, {mair}",
            "msr ttbr0_el1, {root}",
            "msr tcr_el1, {control}",
            "isb",
            "tlbi vmalle1",
            "dsb sy",
            "isb",
            "orr {sctlr}, {sctlr}, {enable}",
            "msr sctlr_el1, {sctlr}",
            "isb",
            sctlr = out(reg) _, mair = in(reg) MAIR, root = in(reg) root,
            control = in(reg) control, enable = in(reg) 1u64 | 4 | (1 << 12) | (1 << 19),
            options(nostack)
        );
    }
}

fn translates(address: u64, write: bool) -> bool {
    let result: u64;
    unsafe {
        if write {
            asm!("at s1e1w, {}", in(reg) address);
        } else {
            asm!("at s1e1r, {}", in(reg) address);
        }
        asm!("isb", "mrs {}, par_el1", out(reg) result);
    }
    result & 1 == 0
}

pub fn enable_memory(info: &BootInfo, frames: &mut FrameAllocator, heap: [u64; 2]) {
    let [stack, fault] = stack_guards();
    let guards = [stack, fault, heap[0], heap[1]];
    for guard in guards {
        assert!(guard.is_multiple_of(PAGE_SIZE));
    }
    let control = translation_control(info);
    let root = new_table(frames);
    let mut tables = Tables { frames, root };
    identity_map(&info.memory, &info.image, &guards, |start, end, access| {
        tables.map(start, end, access)
    });
    unsafe { activate(root, control) };
    assert!(translates(info.image.code.start, false));
    assert!(!translates(info.image.code.start, true));
    assert!(translates(heap[0] + PAGE_SIZE, true));
    assert!(!translates(0, false));
    assert!(guards.iter().all(|g| !translates(*g, false)));
    crate::println!(
        "MMU active: root={:#x} code read-only, stack and heap guards verified",
        root
    );
}
