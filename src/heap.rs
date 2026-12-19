use crate::frames::{FrameAllocator, Frames};
use crate::memory::PAGE_SIZE;
use core::alloc::{GlobalAlloc, Layout};
use linked_list_allocator::LockedHeap;

#[global_allocator]
static HEAP: LockedHeap = LockedHeap::empty();

pub struct KernelHeap(Frames);

impl KernelHeap {
    pub fn reserve(frames: &mut FrameAllocator) -> Self {
        Self(frames.allocate(16 + 2).expect("No room for guarded heap"))
    }

    pub fn guards(&self) -> [u64; 2] {
        [self.0.start(), self.0.end() - PAGE_SIZE]
    }

    /// The reserved run must be exclusively mapped, with both guards absent.
    pub unsafe fn initialize(self) {
        let [low, end] = self.guards();
        let start = low + PAGE_SIZE;
        let size = (end - start) as usize;
        unsafe { HEAP.lock().init(start as *mut u8, size) };
        check_heap(start, end);
        crate::println!("Heap ready: {:#x}..{:#x}", start, end);
    }
}

fn check_heap(start: u64, end: u64) {
    let layout = Layout::from_size_align(257, 64).unwrap();
    let oversized = Layout::from_size_align((end - start) as usize + 1, 8).unwrap();
    unsafe {
        let ptr = HEAP.alloc(layout);
        assert!(
            (ptr as u64) >= start && (ptr as u64) + 257 <= end && (ptr as usize).is_multiple_of(64)
        );
        ptr.add(256).write_volatile(0xa5);
        assert_eq!(ptr.add(256).read_volatile(), 0xa5);
        assert!(HEAP.alloc(oversized).is_null());
        HEAP.dealloc(ptr, layout);
    }
    assert_eq!(HEAP.lock().used(), 0);
}
