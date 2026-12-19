//! Shared identity mapping policy. Backends encode these permissions for their MMU.
use crate::memory::{ImageLayout, Kind, MemoryMap, PAGE_SIZE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Code,
    ReadOnly,
    Data,
    Device,
    Framebuffer,
}

pub fn identity_map(
    memory: &MemoryMap,
    image: &ImageLayout,
    guards: &[u64],
    mut map: impl FnMut(u64, u64, Access),
) {
    for region in memory.regions() {
        let mut start = region.start.max(PAGE_SIZE);
        while start < region.end {
            if guards.contains(&start) {
                start += PAGE_SIZE;
                continue;
            }
            let mut end = guards
                .iter()
                .copied()
                .filter(|g| *g > start)
                .fold(region.end, u64::min);
            let access = match region.kind {
                Kind::Kernel => {
                    // Section ends may be inside the last page of a section.
                    end = end.min(start + PAGE_SIZE);
                    if image.code.contains(&start) {
                        Access::Code
                    } else if image.data.contains(&start) {
                        Access::Data
                    } else {
                        Access::ReadOnly
                    }
                }
                Kind::Usable => Access::Data,
                Kind::Device => Access::Device,
                Kind::Framebuffer => Access::Framebuffer,
                _ => break,
            };
            map(start, end, access);
            start = end;
        }
    }
}
