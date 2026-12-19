#[path = "../src/processors/aarch64/syndrome.rs"]
mod syndrome;

use syndrome::Syndrome;

#[test]
fn identifies_breakpoint_without_reporting_stale_far() {
    let brk = Syndrome(0xf200_0042);
    assert_eq!(brk.describe(), "breakpoint");
    assert!(!brk.has_fault_address());
}

#[test]
fn distinguishes_instruction_and_data_aborts_at_both_origins() {
    for (class, description) in [
        (0x20, "instruction abort"),
        (0x21, "instruction abort"),
        (0x24, "data abort"),
        (0x25, "data abort"),
    ] {
        let abort = Syndrome(class << 26);
        assert_eq!(abort.describe(), description);
        assert!(abort.has_fault_address());
        let invalid_address = Syndrome(abort.0 | (1 << 10) | 0x10);
        assert!(!invalid_address.has_fault_address());
    }
}

#[test]
fn ignores_non_class_bits_and_handles_unknown_classes() {
    assert_eq!(Syndrome(0xffff_ffff_f200_0001).describe(), "breakpoint");
    assert_eq!(Syndrome(0x15 << 26).describe(), "supervisor call");
    assert_eq!(Syndrome(0x22 << 26).describe(), "PC alignment fault");
    assert_eq!(Syndrome(0x26 << 26).describe(), "SP alignment fault");
    assert_eq!(Syndrome(0).describe(), "unknown instruction");
    assert_eq!(Syndrome(0x3f << 26).describe(), "unclassified");
}

#[path = "../src/motherboards/generic_uefi/acpi.rs"]
mod acpi;
#[path = "../src/motherboards/raspberrypi/fdt.rs"]
mod fdt;
#[path = "../src/frames.rs"]
mod frames;
#[path = "../src/motherboards/generic_uefi/image.rs"]
mod image;
#[path = "../src/mappings.rs"]
mod mappings;
#[path = "../src/memory.rs"]
mod memory;
mod physical_memory;
