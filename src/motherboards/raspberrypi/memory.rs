use super::{fdt, mailbox};
use crate::boot::MemorySource;
use crate::memory::{ImageLayout, Kind, MemoryError, MemoryMap, Region};

unsafe extern "C" {
    static __kernel_start: u8;
    static __rodata_start: u8;
    static __data_start: u8;
    static __kernel_end: u8;
}

pub fn discover(
    map: &mut MemoryMap,
    firmware_data: usize,
) -> Result<(MemorySource, ImageLayout), MemoryError> {
    let start = core::ptr::addr_of!(__kernel_start) as u64;
    let end = core::ptr::addr_of!(__kernel_end) as u64;
    let image = Region::new(
        start,
        end.checked_sub(start).ok_or(MemoryError::Overflow)?,
        Kind::Kernel,
    )?;

    let source = if firmware_data == 0 || has_legacy_tags(firmware_data) {
        map.add(arm_memory()?)?;
        MemorySource::Mailbox
    } else {
        // Firmware passes an identity-mapped DTB in x0. Read it before reusing any RAM.
        let size = unsafe { read_firmware_tree(firmware_data, map)? };
        map.reserve(Region::new(
            firmware_data as u64,
            size as u64,
            Kind::DeviceTree,
        )?)?;
        MemorySource::DeviceTree {
            address: firmware_data,
            size,
        }
    };

    map.reserve(Region::new(0, start, Kind::BootStack)?)?;
    map.reserve(Region::new(
        mailbox::base_address() as u64,
        0x24,
        Kind::Device,
    )?)?;
    #[cfg(feature = "rpi4")]
    map.reserve(Region::new(0xfe00_0000, 0x0200_0000, Kind::Device)?)?;
    let rodata = core::ptr::addr_of!(__rodata_start) as u64;
    let data = core::ptr::addr_of!(__data_start) as u64;
    Ok((source, ImageLayout::new(image, start..rodata, data..end)?))
}

fn has_legacy_tags(address: usize) -> bool {
    // QEMU raspi4b without -dtb places ATAG_CORE at 0x100 in the reserved low bank.
    address == 0x100 && unsafe { ((address + 4) as *const u32).read_volatile() == 0x5441_0001 }
}

unsafe fn read_firmware_tree(address: usize, map: &mut MemoryMap) -> Result<usize, MemoryError> {
    if !address.is_multiple_of(8) || address.checked_add(8).is_none() {
        return Err(MemoryError::InvalidTree);
    }
    // The boot protocol guarantees readable firmware storage. Bound the slice before parsing.
    let header = unsafe { core::slice::from_raw_parts(address as *const u8, 8) };
    let size = fdt::size(header)?;
    address.checked_add(size).ok_or(MemoryError::Overflow)?;
    let tree = unsafe { core::slice::from_raw_parts(address as *const u8, size) };
    fdt::populate(tree, map)?;
    Ok(size)
}

fn arm_memory() -> Result<Region, MemoryError> {
    const GET_ARM_MEMORY: u32 = 0x0001_0005;
    let request = [32, 0, GET_ARM_MEMORY, 8, 0, 0, 0, 0];
    for (index, word) in request.into_iter().enumerate() {
        mailbox::mbox_set(index, word);
    }
    if !mailbox::mbox_call(8) || mailbox::mbox_get(4) != 0x8000_0008 {
        return Err(MemoryError::Firmware);
    }
    Region::new(
        mailbox::mbox_get(5) as u64,
        mailbox::mbox_get(6) as u64,
        Kind::Usable,
    )
}
