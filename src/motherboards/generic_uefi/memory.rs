use crate::boot::MemorySource;
use crate::memory::{ImageLayout, Kind, MemoryError, MemoryMap, PAGE_SIZE, Region};
use uefi::boot;
use uefi::mem::memory_map::{MemoryAttribute, MemoryDescriptor, MemoryMap as _, MemoryType};
use uefi::proto::loaded_image::LoadedImage;

fn classify(descriptor: &MemoryDescriptor) -> Kind {
    match descriptor.ty {
        MemoryType::MMIO | MemoryType::MMIO_PORT_SPACE => Kind::Device,
        _ if descriptor.att.contains(MemoryAttribute::RUNTIME) => Kind::Runtime,
        MemoryType::CONVENTIONAL
            if !descriptor
                .att
                .intersects(MemoryAttribute::SPECIAL_PURPOSE | MemoryAttribute::NON_VOLATILE) =>
        {
            Kind::Usable
        }
        MemoryType::LOADER_CODE | MemoryType::LOADER_DATA => Kind::Loader,
        MemoryType::BOOT_SERVICES_CODE | MemoryType::BOOT_SERVICES_DATA => Kind::BootServices,
        MemoryType::RUNTIME_SERVICES_CODE | MemoryType::RUNTIME_SERVICES_DATA => Kind::Runtime,
        MemoryType::ACPI_RECLAIM | MemoryType::ACPI_NON_VOLATILE => Kind::Acpi,
        _ => Kind::Reserved,
    }
}

pub fn discover(map: &mut MemoryMap, _: usize) -> Result<(MemorySource, ImageLayout), MemoryError> {
    let (base, size) = boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle())
        .map_err(|_| MemoryError::Firmware)?
        .info();
    let image = Region::new(base as u64, size, Kind::Kernel)?;

    if base.is_null() || size < PAGE_SIZE {
        return Err(MemoryError::InvalidImage);
    }
    let header = unsafe { core::slice::from_raw_parts(base.cast::<u8>(), PAGE_SIZE as usize) };
    let layout = super::image::layout(image, header).ok_or(MemoryError::InvalidImage)?;
    let uart = super::UART.load(core::sync::atomic::Ordering::Relaxed);
    // All scoped protocols are closed. Never call the firmware console again.
    super::FIRMWARE.store(false, core::sync::atomic::Ordering::Relaxed);
    let snapshot = unsafe { boot::exit_boot_services(None) };
    crate::processors::install_boot_vectors();
    crate::println!("UEFI boot services exited");
    for entry in snapshot.entries() {
        let bytes = entry
            .page_count
            .checked_mul(PAGE_SIZE)
            .ok_or(MemoryError::Overflow)?;
        map.add(Region::new(entry.phys_start, bytes, classify(entry))?)?;
    }
    if uart != 0 {
        map.reserve(Region::new(uart as u64, 0x1c, Kind::Device)?)?;
    }
    Ok((MemorySource::Uefi, layout))
}
