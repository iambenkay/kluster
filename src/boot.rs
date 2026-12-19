use crate::memory::{ImageLayout, MemoryError, MemoryMap, Region};
use crate::motherboards::{self, display::FrameConfig};
use crate::processors::BootCpu;

#[derive(Debug)]
pub enum MemorySource {
    #[cfg(feature = "generic-uefi")]
    Uefi,
    #[cfg(feature = "raspi")]
    DeviceTree { address: usize, size: usize },
    #[cfg(feature = "raspi")]
    Mailbox,
}

pub struct BootInfo {
    pub cpu: BootCpu,
    pub framebuffer: Option<FrameConfig>,
    pub source: MemorySource,
    pub image: ImageLayout,
    pub memory: MemoryMap,
}

impl BootInfo {
    pub fn discover(cpu: BootCpu, firmware_data: usize) -> Result<Self, MemoryError> {
        let framebuffer = motherboards::frame_config().ok();
        let mut memory = MemoryMap::new();
        let (source, image) = motherboards::discover_memory(&mut memory, firmware_data)?;
        #[cfg(feature = "smoke-invalid-map")]
        memory.reserve(Region::new(
            image.bounds.start,
            1,
            crate::memory::Kind::Reserved,
        )?)?;
        memory.reserve_kernel(image.bounds)?;
        if let Some(frame) = framebuffer {
            let region = Region::framebuffer(
                frame.base as u64,
                frame.size as u64,
                frame.width,
                frame.height,
                frame.stride,
                frame.bpp,
            )?;
            memory.reserve(region)?;
        }
        memory.normalize()?;
        Ok(Self {
            cpu,
            framebuffer,
            source,
            image,
            memory,
        })
    }

    pub fn report_memory(&self) {
        crate::println!(
            "Kernel image: {:#x}..{:#x}",
            self.image.bounds.start,
            self.image.bounds.end
        );
        for region in self.memory.regions() {
            crate::println!(
                "Range {:?} {:#x}..{:#x}",
                region.kind,
                region.start,
                region.end
            );
        }
        #[cfg(feature = "raspi")]
        if let MemorySource::DeviceTree { address, size } = self.source {
            crate::println!("Device tree: {:#x} {} bytes", address, size);
        }
        self.report_summary();
    }

    pub fn report_summary(&self) {
        let source = match self.source {
            #[cfg(feature = "generic-uefi")]
            MemorySource::Uefi => "Uefi",
            #[cfg(feature = "raspi")]
            MemorySource::DeviceTree { .. } => "DeviceTree",
            #[cfg(feature = "raspi")]
            MemorySource::Mailbox => "Mailbox",
        };
        crate::println!(
            "Boot memory: {} {} regions {} usable bytes",
            source,
            self.memory.regions().len(),
            self.memory.usable_bytes()
        );
    }
}
