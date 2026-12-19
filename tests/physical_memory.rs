use crate::fdt;
use crate::memory::{Kind::*, MAX_REGIONS, MemoryError::*, MemoryMap, PAGE_SIZE, Region};

fn pages(first: u64, count: u64, kind: crate::memory::Kind) -> Region {
    Region::new(first * PAGE_SIZE, count * PAGE_SIZE, kind).unwrap()
}

#[test]
fn normalizes_out_of_order_banks_without_filling_holes() {
    let mut map = MemoryMap::new();
    let high = 1 << 21; // 8 GiB
    map.add(pages(high, 2, Usable)).unwrap();
    map.add(pages(2, 2, Usable)).unwrap();
    map.add(pages(0, 2, Usable)).unwrap();
    map.normalize().unwrap();
    assert_eq!(
        map.regions(),
        &[pages(0, 4, Usable), pages(high, 2, Usable)]
    );
    assert_eq!(map.usable_bytes(), 6 * PAGE_SIZE);
}

#[test]
fn trims_ram_inward_and_rounds_reservations_outward() {
    let mut map = MemoryMap::new();
    map.add_ram(1, 8 * PAGE_SIZE - 2).unwrap();
    map.reserve(Region::new(3 * PAGE_SIZE - 1, 2, Reserved).unwrap())
        .unwrap();
    assert_eq!(
        map.regions(),
        &[
            pages(1, 1, Usable),
            pages(2, 2, Reserved),
            pages(4, 3, Usable),
        ]
    );
}

#[test]
fn reserves_across_multiple_descriptors_and_gaps() {
    let mut map = MemoryMap::new();
    map.add(pages(0, 4, Usable)).unwrap();
    map.add(pages(5, 4, Usable)).unwrap();
    map.reserve(pages(2, 4, Device)).unwrap();
    map.reserve(pages(3, 2, Framebuffer)).unwrap();
    assert_eq!(
        map.regions(),
        &[
            pages(0, 2, Usable),
            pages(2, 1, Device),
            pages(3, 2, Framebuffer),
            pages(5, 1, Device),
            pages(6, 3, Usable),
        ]
    );
    assert_eq!(map.usable_bytes(), 5 * PAGE_SIZE);
}

#[test]
fn rejects_bad_ranges_and_maps_without_ram() {
    let mut map = MemoryMap::new();
    assert_eq!(Region::new(0, 0, Usable), Err(Empty));
    assert_eq!(Region::new(u64::MAX, 1, Usable), Err(Overflow));
    assert_eq!(
        map.reserve(Region::new(u64::MAX - 1, 1, Reserved).unwrap()),
        Err(Overflow)
    );
    assert_eq!(
        map.add(Region::new(7, PAGE_SIZE, Usable).unwrap()),
        Err(Unaligned)
    );
    map.add(pages(1, 2, Reserved)).unwrap();
    assert_eq!(map.add(pages(0, 3, Usable)), Err(Overlap));
    assert_eq!(map.normalize(), Err(NoUsableMemory));
}

#[test]
fn image_requires_contiguous_backing_and_protects_every_page() {
    let mut map = MemoryMap::new();
    map.add(pages(0, 1, BootStack)).unwrap();
    map.add(pages(1, 1, Loader)).unwrap();
    map.add(pages(3, 2, Usable)).unwrap();
    let image = Region::new(PAGE_SIZE + 3, PAGE_SIZE, Kernel).unwrap();
    assert_eq!(map.reserve_kernel(image), Err(MissingImage));
    map.add(pages(2, 1, Loader)).unwrap();
    map.reserve_kernel(image).unwrap();
    assert_eq!(map.regions()[1], pages(1, 2, Kernel));
    map.reserve(pages(4, 1, DeviceTree)).unwrap();
    for first in [0, 1, 2, 4] {
        assert_eq!(map.reserve(pages(first, 1, Framebuffer)), Err(Overlap));
    }
    assert_eq!(map.usable_bytes(), PAGE_SIZE);
}

#[test]
fn capacity_errors_leave_the_original_map_untouched() {
    let mut map = MemoryMap::new();
    for i in 0..MAX_REGIONS as u64 {
        map.add(pages(i * 4, 3, Usable)).unwrap();
    }
    let before = map.regions().to_vec();
    assert_eq!(map.reserve(pages(1, 1, Reserved)), Err(Capacity));
    assert_eq!(map.regions(), before);
}

#[test]
fn framebuffer_requires_valid_geometry_and_backing() {
    assert!(Region::framebuffer(4096, 4096, 32, 32, 128, 4).is_ok());
    assert!(Region::framebuffer(4096, 4096, 32, 32, 128, 2).is_ok());
    for (base, size, width, height, stride, bpp) in [
        (0, 4096, 32, 32, 128, 4),
        (4097, 4096, 32, 32, 128, 4),
        (4096, 4095, 32, 32, 128, 4),
        (4096, 4096, 33, 32, 128, 4),
        (4096, 4096, 32, 32, 128, 3),
        (4096, u64::MAX, 32, u32::MAX, 128, 4),
    ] {
        assert_eq!(
            Region::framebuffer(base, size, width, height, stride, bpp),
            Err(InvalidFramebuffer)
        );
    }
}

fn tree_with_two_banks() -> Vec<u8> {
    // The default root layout is two address cells and one size cell.
    let mut nodes = vec![1u32, 0, 1, 0x6d656d6f, 0x72790000]; // root and memory
    nodes.extend([3, 24, 0, 0, 0, 0x2000, 2, 0, 0x5000, 2, 2, 9]);
    let end = 56 + nodes.len() as u32 * 4;
    let mut words = vec![
        0xd00dfeed,
        end + 4,
        56,
        end,
        40,
        17,
        16,
        0,
        4,
        end - 56,
        0,
        0,
        0,
        0,
    ];
    words.extend(nodes);
    words.push(0x72656700); // reg
    words.into_iter().flat_map(u32::to_be_bytes).collect()
}

#[test]
fn parses_a_64_bit_tree_and_rejects_truncated_data() {
    let tree = tree_with_two_banks();
    let mut map = MemoryMap::new();
    fdt::populate(&tree, &mut map).unwrap();
    assert_eq!(
        map.regions(),
        &[pages(0, 2, Usable), pages(1 << 21, 5, Usable)]
    );
    for len in 0..tree.len() {
        assert_eq!(
            fdt::populate(&tree[..len], &mut MemoryMap::new()),
            Err(InvalidTree)
        );
    }
    for index in [0, 8, 12, 16, 24, 32, 36, 56, 80, 84] {
        let mut invalid = tree.clone();
        invalid[index..index + 4].fill(0xff);
        assert!(
            fdt::populate(&invalid, &mut MemoryMap::new()).is_err(),
            "offset {index}"
        );
    }
}

use crate::frames::FrameAllocator;
use crate::mappings::{Access, identity_map};
use crate::memory::ImageLayout;

#[test]
fn allocator_excludes_zero_reserved_and_gaps_even_under_exhaustion() {
    let mut map = MemoryMap::new();
    map.add(pages(0, 8, Usable)).unwrap();
    let high = 1 << 21;
    map.add(pages(high, 2, Usable)).unwrap();
    map.reserve(pages(3, 3, Reserved)).unwrap();
    let mut allocator = FrameAllocator::new(&map);
    for count in [0, u64::MAX, 3] {
        assert!(allocator.allocate(count).is_none());
    }
    for first in [1, 6, high] {
        let run = allocator.allocate(2).unwrap();
        assert_eq!(run.start(), first * PAGE_SIZE);
        assert_eq!(run.end(), (first + 2) * PAGE_SIZE);
    }
    assert!(allocator.allocate(1).is_none());
}

#[test]
fn free_runs_coalesce_in_arbitrary_order() {
    let mut map = MemoryMap::new();
    map.add(pages(1, 9, Usable)).unwrap();
    let mut frames = FrameAllocator::new(&map);
    let first = frames.allocate(3).unwrap();
    let mid = frames.allocate(3).unwrap();
    let last = frames.allocate(3).unwrap();
    frames.release(last).unwrap();
    frames.release(first).unwrap();
    assert!(frames.allocate(4).is_none());
    frames.release(mid).unwrap();
    assert_eq!(frames.allocate(9).unwrap().start(), PAGE_SIZE);
}

#[test]
fn full_extent_list_preserves_ownership_when_release_cannot_fit() {
    let mut map = MemoryMap::new();
    for i in 0..MAX_REGIONS as u64 {
        map.add(pages(1 + i * 4, 3, Usable)).unwrap();
    }
    let mut frames = FrameAllocator::new(&map);
    let first = frames.allocate(1).unwrap();
    let second = frames.allocate(1).unwrap();
    let first = frames.release(first).unwrap_err();
    frames.release(second).unwrap();
    frames.release(first).unwrap();
    assert_eq!(frames.allocate(3).unwrap().start(), PAGE_SIZE);
}

#[test]
fn maps_only_permitted_pages_and_skips_all_guards() {
    let mut map = MemoryMap::new();
    let p = PAGE_SIZE;
    map.add(pages(0, 14, Usable)).unwrap();
    let image = ImageLayout::new(pages(1, 4, Kernel), p..p + 100, 3 * p..5 * p).unwrap();
    map.reserve_kernel(image.bounds).unwrap();
    map.reserve(pages(6, 1, Framebuffer)).unwrap();
    map.reserve(pages(7, 1, Device)).unwrap();
    map.reserve(pages(8, 1, Reserved)).unwrap();
    let mut access = [None; 14];
    identity_map(&map, &image, &[12 * p, 3 * p, 9 * p], |start, end, kind| {
        for page in start / p..end / p {
            assert!(access[page as usize].replace(kind).is_none());
        }
    });
    assert_eq!(
        access,
        [
            None,
            Some(Access::Code),
            Some(Access::ReadOnly),
            None,
            Some(Access::Data),
            Some(Access::Data),
            Some(Access::Framebuffer),
            Some(Access::Device),
            None,
            None,
            Some(Access::Data),
            Some(Access::Data),
            None,
            Some(Access::Data)
        ]
    );
}

#[test]
fn image_sections_must_be_backed_aligned_and_separate() {
    let p = PAGE_SIZE;
    let bounds = pages(1, 4, Kernel);
    for (rx, rw) in [
        (p..2 * p, 2 * p..6 * p),
        (p + 4..2 * p, 3 * p..4 * p),
        (p..4 * p, 3 * p..5 * p),
    ] {
        assert!(ImageLayout::new(bounds, rx, rw).is_err());
    }
}

#[test]
fn loaded_pe_rejects_truncation_and_write_execute_sections() {
    let bounds = pages(20, 5, Kernel);
    let mut pe = [0u8; 256];
    pe[0x3c] = 64;
    pe[64..68].copy_from_slice(b"PE\0\0");
    pe[70] = 2;
    for (offset, rva, flags) in [(88, 0x1000u32, 0x2000_0000u32), (128, 0x3000, 0x8000_0000)] {
        pe[offset + 8] = 64;
        pe[offset + 12..offset + 16].copy_from_slice(&rva.to_le_bytes());
        pe[offset + 36..offset + 40].copy_from_slice(&flags.to_le_bytes());
    }
    let layout = crate::image::layout(bounds, &pe).unwrap();
    assert_eq!(layout.code.start, bounds.start + PAGE_SIZE);
    assert_eq!(layout.data.start, bounds.start + 3 * PAGE_SIZE);
    for len in 0..168 {
        assert!(crate::image::layout(bounds, &pe[..len]).is_none());
    }
    pe[127] |= 0x80;
    assert!(crate::image::layout(bounds, &pe).is_none());
}
