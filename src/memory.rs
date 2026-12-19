//! Allocation-free physical memory inventory. Ranges are half-open byte intervals.
pub const PAGE_SIZE: u64 = 4096;
pub const MAX_REGIONS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryError {
    Empty,
    Overflow,
    Unaligned,
    Overlap,
    Capacity,
    MissingImage,
    InvalidImage,
    InvalidFramebuffer,
    NoUsableMemory,
    #[cfg(not(test))]
    Firmware,
    #[cfg(any(feature = "raspi", test))]
    InvalidTree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Usable,
    Reserved,
    Device,
    Kernel,
    Framebuffer,
    #[cfg(any(feature = "raspi", test))]
    BootStack,
    #[cfg(any(feature = "raspi", test))]
    DeviceTree,
    #[cfg(feature = "generic-uefi")]
    BootServices,
    #[cfg(feature = "generic-uefi")]
    Runtime,
    #[cfg(any(feature = "generic-uefi", test))]
    Loader,
    #[cfg(feature = "generic-uefi")]
    Acpi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub start: u64,
    pub end: u64,
    pub kind: Kind,
}

impl Region {
    pub fn new(start: u64, bytes: u64, kind: Kind) -> Result<Self, MemoryError> {
        let end = start.checked_add(bytes).ok_or(MemoryError::Overflow)?;
        if bytes == 0 {
            return Err(MemoryError::Empty);
        }
        Ok(Self { start, end, kind })
    }

    pub fn framebuffer(
        base: u64,
        size: u64,
        width: u32,
        height: u32,
        stride: u32,
        bpp: u32,
    ) -> Result<Self, MemoryError> {
        if base == 0
            || width == 0
            || height == 0
            || !matches!(bpp, 2 | 4)
            || !base.is_multiple_of(bpp.into())
            || !stride.is_multiple_of(bpp)
            || u64::from(width) * u64::from(bpp) > u64::from(stride)
            || stride
                .checked_mul(height)
                .is_none_or(|used| u64::from(used) > size)
        {
            return Err(MemoryError::InvalidFramebuffer);
        }
        Self::new(base, size, Kind::Framebuffer)
    }

    pub fn size(self) -> u64 {
        self.end - self.start
    }

    fn page_cover(self) -> Result<Self, MemoryError> {
        Ok(Self {
            start: self.start & !(PAGE_SIZE - 1),
            end: self
                .end
                .checked_next_multiple_of(PAGE_SIZE)
                .ok_or(MemoryError::Overflow)?,
            ..self
        })
    }
}

pub struct MemoryMap {
    entries: [Region; MAX_REGIONS],
    len: usize,
}

impl MemoryMap {
    pub fn new() -> Self {
        Self {
            entries: [Region {
                start: 0,
                end: 0,
                kind: Kind::Reserved,
            }; MAX_REGIONS],
            len: 0,
        }
    }

    pub fn regions(&self) -> &[Region] {
        &self.entries[..self.len]
    }

    pub fn usable(&self) -> impl Iterator<Item = &Region> {
        self.regions().iter().filter(|r| r.kind == Kind::Usable)
    }

    pub fn usable_bytes(&self) -> u64 {
        self.usable().map(|r| r.size()).sum()
    }

    #[cfg(any(feature = "raspi", test))]
    pub fn add_ram(&mut self, start: u64, size: u64) -> Result<(), MemoryError> {
        let bank = Region::new(start, size, Kind::Usable)?;
        let start = bank
            .start
            .checked_next_multiple_of(PAGE_SIZE)
            .ok_or(MemoryError::Overflow)?;
        let end = bank.end & !(PAGE_SIZE - 1);
        if start < end {
            self.add(Region { start, end, ..bank })?;
        }
        Ok(())
    }

    /// Firmware descriptors must be disjoint. Only explicit reservations may carve them up.
    pub fn add(&mut self, region: Region) -> Result<(), MemoryError> {
        if region.start >= region.end {
            return Err(MemoryError::Empty);
        }
        if !region.start.is_multiple_of(PAGE_SIZE) || !region.end.is_multiple_of(PAGE_SIZE) {
            return Err(MemoryError::Unaligned);
        }
        let index = self.regions().partition_point(|r| r.end <= region.start);
        if self
            .regions()
            .get(index)
            .is_some_and(|r| r.start < region.end)
        {
            return Err(MemoryError::Overlap);
        }
        if self.len == MAX_REGIONS {
            return Err(MemoryError::Capacity);
        }
        self.entries.copy_within(index..self.len, index + 1);
        self.entries[index] = region;
        self.len += 1;
        Ok(())
    }

    /// Reserve complete pages, even when firmware omits the range from its map.
    pub fn reserve(&mut self, region: Region) -> Result<(), MemoryError> {
        if region.kind == Kind::Usable || region.start >= region.end {
            return Err(MemoryError::Overlap);
        }
        let reserved = region.page_cover()?;
        let mut next = Self::new();
        for &r in self.regions() {
            if r.end <= reserved.start || r.start >= reserved.end {
                next.add(r)?;
                continue;
            }
            if r.kind == Kind::Kernel {
                return Err(MemoryError::Overlap);
            }
            #[cfg(any(feature = "raspi", test))]
            if matches!(r.kind, Kind::DeviceTree | Kind::BootStack) {
                return Err(MemoryError::Overlap);
            }
            if r.start < reserved.start {
                next.add(Region {
                    end: reserved.start,
                    ..r
                })?;
            }
            if r.end > reserved.end {
                next.add(Region {
                    start: reserved.end,
                    ..r
                })?;
            }
        }
        next.add(reserved)?;
        *self = next;
        Ok(())
    }

    pub fn reserve_kernel(&mut self, image: Region) -> Result<(), MemoryError> {
        let mut cursor = image.start;
        for region in self.regions() {
            if cursor >= image.end {
                break;
            }
            if region.start <= cursor && cursor < region.end {
                match region.kind {
                    Kind::Usable => {}
                    #[cfg(any(feature = "generic-uefi", test))]
                    Kind::Loader => {}
                    _ => return Err(MemoryError::Overlap),
                }
                cursor = region.end;
            }
        }
        if cursor < image.end {
            return Err(MemoryError::MissingImage);
        }
        self.reserve(image)
    }

    pub fn normalize(&mut self) -> Result<(), MemoryError> {
        if self.usable().next().is_none() {
            return Err(MemoryError::NoUsableMemory);
        }
        let mut last = 0;
        for i in 1..self.len {
            let region = self.entries[i];
            if self.entries[last].end == region.start && self.entries[last].kind == region.kind {
                self.entries[last].end = region.end;
            } else {
                last += 1;
                self.entries[last] = region;
            }
        }
        self.len = last + 1;
        Ok(())
    }
}

pub struct ImageLayout {
    pub bounds: Region,
    pub code: core::ops::Range<u64>,
    pub data: core::ops::Range<u64>,
}

impl ImageLayout {
    pub fn new(
        bounds: Region,
        code: core::ops::Range<u64>,
        data: core::ops::Range<u64>,
    ) -> Result<Self, MemoryError> {
        for part in [&code, &data] {
            if part.is_empty()
                || part.start < bounds.start
                || part.end > bounds.end
                || !part.start.is_multiple_of(PAGE_SIZE)
            {
                return Err(MemoryError::InvalidImage);
            }
        }
        if code.end > data.start || !bounds.start.is_multiple_of(PAGE_SIZE) {
            return Err(MemoryError::InvalidImage);
        }
        Ok(Self { bounds, code, data })
    }
}
