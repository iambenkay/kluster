//! Boot-time physical allocator. Only complete, usable, nonzero pages enter the free list.
use crate::memory::{MAX_REGIONS, MemoryMap, PAGE_SIZE};
use core::ops::Range;

#[derive(Debug)]
pub struct Frames(Range<u64>);

impl Frames {
    pub fn start(&self) -> u64 {
        self.0.start
    }

    pub fn end(&self) -> u64 {
        self.0.end
    }
}

pub struct FrameAllocator {
    free: [Range<u64>; MAX_REGIONS],
    len: usize,
}

impl FrameAllocator {
    pub fn new(map: &MemoryMap) -> Self {
        let mut allocator = Self {
            free: [const { 0..0 }; MAX_REGIONS],
            len: 0,
        };
        for region in map.usable() {
            let start = region.start.max(PAGE_SIZE);
            if start < region.end {
                allocator.free[allocator.len] = start..region.end;
                allocator.len += 1;
            }
        }
        allocator
    }

    pub fn allocate(&mut self, pages: u64) -> Option<Frames> {
        let bytes = pages.checked_mul(PAGE_SIZE)?;
        if bytes == 0 {
            return None;
        }
        let index = self.free[..self.len]
            .iter()
            .position(|r| r.end - r.start >= bytes)?;
        let extent = &mut self.free[index];
        let start = extent.start;
        extent.start += bytes;
        if extent.is_empty() {
            self.remove(index);
        }
        Some(Frames(start..start + bytes))
    }

    fn remove(&mut self, index: usize) {
        self.free[index..self.len].rotate_left(1);
        self.len -= 1;
    }

    // Ownership of a run is consumed only on success, including at capacity.
    pub fn release(&mut self, frames: Frames) -> Result<(), Frames> {
        let i = self.free[..self.len].partition_point(|r| r.end <= frames.start());
        if i < self.len && self.free[i].start < frames.end() {
            return Err(frames);
        }
        let left = i > 0 && self.free[i - 1].end == frames.start();
        let right = i < self.len && self.free[i].start == frames.end();
        match (left, right) {
            (true, true) => {
                self.free[i - 1].end = self.free[i].end;
                self.remove(i);
            }
            (true, false) => self.free[i - 1].end = frames.end(),
            (false, true) => self.free[i].start = frames.start(),
            _ if self.len == MAX_REGIONS => return Err(frames),
            _ => {
                self.free[i..=self.len].rotate_right(1);
                self.free[i] = frames.0;
                self.len += 1;
            }
        }
        Ok(())
    }
}
