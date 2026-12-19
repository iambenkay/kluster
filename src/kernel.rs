use crate::boot::BootInfo;
use crate::color::Color;
use crate::geometry::Point;
use crate::motherboards::display;
use crate::processors::{self, BootCpu};

pub fn main(firmware_data: usize) -> ! {
    crate::motherboards::prepare();
    let cpu = BootCpu::detect();
    cpu.report_entry();
    #[cfg(feature = "smoke-panic")]
    trigger_early_panic();
    let info = BootInfo::discover(cpu, firmware_data)
        .unwrap_or_else(|error| panic!("Boot memory discovery failed: {:?}", error));
    if let Some(config) = info.framebuffer {
        display::set_display_buffer(config);
    }
    info.report_memory();
    processors::enter_kernel(info, run)
}

extern "C" fn run(info: &'static BootInfo) -> ! {
    processors::report_state();
    let mut frames = crate::frames::FrameAllocator::new(&info.memory);
    let heap = crate::heap::KernelHeap::reserve(&mut frames);
    let guards = heap.guards();
    processors::enable_memory(info, &mut frames, guards);
    unsafe { heap.initialize() };
    check_frame(&mut frames);
    crate::motherboards::console::reset_cursor();
    if info.framebuffer.is_some() {
        draw_boot_screen();
        info.report_summary();
    } else {
        crate::println!("Display unavailable");
    }
    #[cfg(feature = "smoke-guard")]
    processors::probe_guard(guards[1]);
    #[cfg(not(feature = "smoke-guard"))]
    processors::finish_boot()
}

fn draw_boot_screen() {
    display::with_display_buffer(|screen_buffer| {
        let black = Color::black();
        screen_buffer.clear(&black);
        screen_buffer.draw_rect(Point::xy(100), Point::xy(200), &Color::red());
        screen_buffer.draw_rect(Point::xy(300), Point::xy(400), &Color::green());
        screen_buffer.draw_rect(Point::xy(500), Point::xy(600), &Color::blue());
        screen_buffer.draw_rect(
            Point::new(700, 500),
            Point::new(900, 700),
            &Color::from_rgb(0xFF, 0xFF, 0),
        );
        screen_buffer.draw_triangle(
            Point::new(1100, 400),
            Point::new(1100, 600),
            Point::new(1200, 500),
            &Color::from_rgb(0, 0xFF, 0xFF),
        );
        screen_buffer.debug();
    });
}

#[cfg(feature = "smoke-panic")]
fn trigger_early_panic() {
    panic!("diagnostic test");
}

fn check_frame(frames: &mut crate::frames::FrameAllocator) {
    let page = frames.allocate(1).expect("No spare physical page");
    let address = page.start();
    let ptr = address as *mut u64;
    unsafe {
        ptr.write_volatile(0xfeed_f00d);
        assert_eq!(ptr.read_volatile(), 0xfeed_f00d);
    }
    frames.release(page).unwrap();
    let recycled = frames.allocate(1).unwrap();
    assert_eq!(recycled.start(), address);
    frames.release(recycled).unwrap();
    crate::println!("Frame recycled: {:#x}", address);
}
