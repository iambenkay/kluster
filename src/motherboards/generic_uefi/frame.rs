use uefi::boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

use crate::{
    color::Color,
    geometry,
    motherboards::display::DisplayBuffer,
    println,
    types::{KernelError, KernelResult},
};

struct FrameConfig {
    base: usize,
    size: usize,
    width: u32,
    height: u32,
    stride: u32,
    bgr: bool,
}

impl FrameConfig {
    const fn new() -> Self {
        FrameConfig {
            base: 0,
            size: 0,
            width: 0,
            height: 0,
            stride: 0,
            bgr: false,
        }
    }
}

static mut FRAME_CONFIG: FrameConfig = FrameConfig::new();

pub struct UefiFrameBuffer;

impl UefiFrameBuffer {
    pub fn new() -> KernelResult<Self> {
        if init_buffer() {
            Ok(Self)
        } else {
            Err(KernelError::BufferInitError)
        }
    }
}

impl DisplayBuffer for UefiFrameBuffer {
    fn clear(&self, color: &Color) {
        clear(color);
    }

    fn draw_rect(&self, p1: geometry::Point, p2: geometry::Point, color: &Color) {
        draw_rect(p1.x(), p1.y(), p2.x(), p2.y(), color);
    }

    fn draw_triangle(
        &self,
        p0: geometry::Point,
        p1: geometry::Point,
        p2: geometry::Point,
        color: &Color,
    ) {
        draw_triangle(p0.x(), p0.y(), p1.x(), p1.y(), p2.x(), p2.y(), color);
    }

    fn debug(&self) {
        debug_dump();
    }
}

fn init_buffer() -> bool {
    let Ok(handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
        return false;
    };
    let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(handle) else {
        return false;
    };

    let bgr = match gop.current_mode_info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => return false,
    };
    let (width, height) = gop.current_mode_info().resolution();
    let stride = gop.current_mode_info().stride();

    let mut fb = gop.frame_buffer();
    let base = fb.as_mut_ptr() as usize;
    let size = fb.size();

    unsafe {
        FRAME_CONFIG = FrameConfig {
            base,
            size,
            width: width as u32,
            height: height as u32,
            stride: stride as u32,
            bgr,
        };
    }
    true
}

fn clear(color: &Color) {
    let (base, size) = unsafe { (FRAME_CONFIG.base, FRAME_CONFIG.size) };
    if base == 0 || size == 0 {
        return;
    }

    for i in 0..size / 4 {
        write_color(base + i * 4, color);
    }
}

/// Write a color to a single pixel, honoring the framebuffer's stride.
/// Coordinates outside the screen (including negative) are silently dropped.
fn draw_pixel(x: i32, y: i32, color: &Color) {
    unsafe {
        if FRAME_CONFIG.base == 0
            || x < 0
            || y < 0
            || (x as u32) >= FRAME_CONFIG.width
            || (y as u32) >= FRAME_CONFIG.height
        {
            return;
        }
        let x = x as u32;
        let y = y as u32;
        let addr = FRAME_CONFIG.base + (y * FRAME_CONFIG.stride + x) as usize * 4;
        write_color(addr, color);
    }
}

/// Fill a solid rectangle with the given color. The rect is clipped to the
/// screen, so off-screen (including negative) corners are fine.
fn draw_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: &Color) {
    let (w, h) = unsafe { (FRAME_CONFIG.width as i32, FRAME_CONFIG.height as i32) };
    let xa = x1.min(x2).max(0);
    let xb = x1.max(x2).min(w - 1);
    let ya = y1.min(y2).max(0);
    let yb = y1.max(y2).min(h - 1);
    if xa > xb || ya > yb {
        return; // fully off-screen
    }
    for y in ya..=yb {
        for x in xa..=xb {
            draw_pixel(x, y, color);
        }
    }
}

// Signed area of the triangle (a, b, p); sign tells which side of edge a->b p is on.
fn edge(ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32) -> i32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

/// Fill a triangle given by three vertices, using half-space rasterization.
fn draw_triangle(x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32, color: &Color) {
    let (w, h) = unsafe { (FRAME_CONFIG.width as i32, FRAME_CONFIG.height as i32) };

    let min_x = x0.min(x1).min(x2).max(0);
    let min_y = y0.min(y1).min(y2).max(0);
    let max_x = x0.max(x1).max(x2).min(w - 1);
    let max_y = y0.max(y1).max(y2).min(h - 1);

    let area = edge(x0, y0, x1, y1, x2, y2);
    if area == 0 {
        return;
    }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let w0 = edge(x1, y1, x2, y2, x, y);
            let w1 = edge(x2, y2, x0, y0, x, y);
            let w2 = edge(x0, y0, x1, y1, x, y);
            let inside = if area > 0 {
                w0 >= 0 && w1 >= 0 && w2 >= 0
            } else {
                w0 <= 0 && w1 <= 0 && w2 <= 0
            };
            if inside {
                draw_pixel(x, y, color);
            }
        }
    }
}

fn write_color(addr: usize, color: &Color) {
    let bgr = unsafe { FRAME_CONFIG.bgr };
    let (r, g, b, a) = color.rgba();
    let packed = if bgr {
        u32::from_le_bytes([b, g, r, a])
    } else {
        u32::from_le_bytes([r, g, b, a])
    };
    unsafe {
        core::ptr::write_volatile(addr as *mut u32, packed);
    }
}

fn debug_dump() {
    let (w, h, s, sz) = unsafe {
        (
            FRAME_CONFIG.width,
            FRAME_CONFIG.height,
            FRAME_CONFIG.stride,
            FRAME_CONFIG.size,
        )
    };
    println!("Width: {}", w);
    println!("Height: {}", h);
    println!("Stride: {}", s);
    println!("Size: {}", sz);
}
