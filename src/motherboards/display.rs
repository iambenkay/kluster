use crate::geometry;
use crate::types::KernelResult;
use crate::{color::Color, println};

#[cfg(feature = "generic-uefi")]
use super::generic_uefi::frame::get_uefi_frame_config;
#[cfg(feature = "raspi")]
use super::raspberrypi::frame::get_raspi_frame_config;

static mut DISPLAY_BUFFER: DisplayBuffer = DisplayBuffer(FrameConfig::empty());

static mut DISPLAY_BUFFER_SET: bool = false;

pub fn set_display_buffer() -> KernelResult<()> {
    if unsafe { DISPLAY_BUFFER_SET } {
        panic!("Only call set_display_buffer once")
    }
    #[cfg(feature = "raspi")]
    let config = get_raspi_frame_config()?;

    #[cfg(feature = "generic-uefi")]
    let config = get_uefi_frame_config()?;

    unsafe {
        DISPLAY_BUFFER = DisplayBuffer(config);
        DISPLAY_BUFFER_SET = true
    }
    Ok(())
}

pub fn with_display_buffer<Func: Fn(DisplayBuffer)>(func: Func) {
    if unsafe { !DISPLAY_BUFFER_SET } {
        panic!("You have to call set_display_buffer at least once before with_display_buffer");
    }
    func(unsafe { DISPLAY_BUFFER });
}

#[derive(Clone, Copy)]
pub struct FrameConfig {
    pub base: usize,
    pub size: usize,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub bpp: u32,
    pub bgr: bool,
}

impl FrameConfig {
    pub const fn empty() -> Self {
        FrameConfig {
            base: 0,
            size: 0,
            width: 0,
            height: 0,
            stride: 0,
            bpp: 4,
            bgr: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DisplayBuffer(FrameConfig);

impl DisplayBuffer {
    pub fn height(&self) -> u32 {
        self.0.height
    }

    pub fn width(&self) -> u32 {
        self.0.width
    }

    pub fn clear(&self, color: &Color) {
        let (base, size) = (self.0.base, self.0.size);
        if base == 0 || size == 0 {
            return;
        }

        for i in 0..size / 4 {
            self.write_color(base + i * 4, color);
        }
    }

    pub fn draw_rect(&self, p1: geometry::Point, p2: geometry::Point, color: &Color) {
        let (x1, y1, x2, y2, color) = (p1.x(), p1.y(), p2.x(), p2.y(), color);

        let (w, h) = (self.0.width as i32, self.0.height as i32);
        let xa = x1.min(x2).max(0);
        let xb = x1.max(x2).min(w - 1);
        let ya = y1.min(y2).max(0);
        let yb = y1.max(y2).min(h - 1);
        if xa > xb || ya > yb {
            return; // fully off-screen
        }
        for y in ya..=yb {
            for x in xa..=xb {
                self.draw_pixel(x, y, color);
            }
        }
    }

    pub fn draw_triangle(
        &self,
        p0: geometry::Point,
        p1: geometry::Point,
        p2: geometry::Point,
        color: &Color,
    ) {
        let (x0, y0, x1, y1, x2, y2, color) =
            (p0.x(), p0.y(), p1.x(), p1.y(), p2.x(), p2.y(), color);

        let (w, h) = (self.0.width as i32, self.0.height as i32);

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
                    self.draw_pixel(x, y, color);
                }
            }
        }
    }

    pub fn debug(&self) {
        let (w, h, s, sz) = (self.0.width, self.0.height, self.0.stride, self.0.size);

        println!("Width: {}", w);
        println!("Height: {}", h);
        println!("Stride: {}", s);
        println!("Size: {}", sz);
    }

    fn draw_pixel(&self, x: i32, y: i32, color: &Color) {
        if self.0.base == 0
            || x < 0
            || y < 0
            || (x as u32) >= self.0.width
            || (y as u32) >= self.0.height
        {
            return;
        }
        let x = x as u32;
        let y = y as u32;
        let addr = self.0.base + (y * self.0.stride + x * self.0.bpp) as usize;

        self.write_color(addr, color);
    }

    fn write_color(&self, addr: usize, color: &Color) {
        let bgr = self.0.bgr;

        if self.0.bpp == 2 {
            let packed = if bgr { color.bgr565() } else { color.rgb565() };
            return unsafe {
                core::ptr::write_volatile(addr as *mut u16, packed);
            };
        }
        let packed = if bgr { color.bgra() } else { color.rgba() };
        unsafe {
            core::ptr::write_volatile(addr as *mut u32, packed);
        }
    }

    /// Draw a text glyph to the screen based on a bitmap
    pub fn draw_char(&self, c: u8, px: u32, py: u32, scale: u32) {
        let g = glyph(c);
        for row in 0..8u32 {
            let bits = g[row as usize];
            for col in 0..8u32 {
                let pixel_color = if (bits >> (7 - col)) & 1 == 1 {
                    Color::white()
                } else {
                    Color::black()
                };
                for sy in 0..scale {
                    for sx in 0..scale {
                        self.draw_pixel(
                            (px + col * scale + sx) as i32,
                            (py + row * scale + sy) as i32,
                            &pixel_color,
                        );
                    }
                }
            }
        }
    }
}

// Signed area of the triangle (a, b, p); sign tells which side of edge a->b p is on.
fn edge(ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32) -> i32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

fn glyph(c: u8) -> [u8; 8] {
    match c {
        b'0' => [0x70, 0x88, 0x98, 0xA8, 0xC8, 0x88, 0x70, 0x00],
        b'1' => [0x20, 0x60, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00],
        b'2' => [0x70, 0x88, 0x08, 0x10, 0x20, 0x40, 0xF8, 0x00],
        b'3' => [0x70, 0x88, 0x08, 0x30, 0x08, 0x88, 0x70, 0x00],
        b'4' => [0x10, 0x30, 0x50, 0x90, 0xF8, 0x10, 0x10, 0x00],
        b'5' => [0xF8, 0x80, 0xF0, 0x08, 0x08, 0x88, 0x70, 0x00],
        b'6' => [0x30, 0x40, 0x80, 0xF0, 0x88, 0x88, 0x70, 0x00],
        b'7' => [0xF8, 0x08, 0x10, 0x20, 0x40, 0x40, 0x40, 0x00],
        b'8' => [0x70, 0x88, 0x88, 0x70, 0x88, 0x88, 0x70, 0x00],
        b'9' => [0x70, 0x88, 0x88, 0x78, 0x08, 0x10, 0x60, 0x00],
        b'A' => [0x70, 0x88, 0x88, 0xF8, 0x88, 0x88, 0x88, 0x00],
        b'B' => [0xF0, 0x88, 0x88, 0xF0, 0x88, 0x88, 0xF0, 0x00],
        b'C' => [0x70, 0x88, 0x80, 0x80, 0x80, 0x88, 0x70, 0x00],
        b'D' => [0xF0, 0x88, 0x88, 0x88, 0x88, 0x88, 0xF0, 0x00],
        b'E' => [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0xF8, 0x00],
        b'F' => [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0x80, 0x00],
        b'G' => [0x70, 0x88, 0x80, 0xB8, 0x88, 0x88, 0x70, 0x00],
        b'H' => [0x88, 0x88, 0x88, 0xF8, 0x88, 0x88, 0x88, 0x00],
        b'I' => [0x70, 0x20, 0x20, 0x20, 0x20, 0x20, 0x70, 0x00],
        b'J' => [0x38, 0x10, 0x10, 0x10, 0x90, 0x90, 0x60, 0x00],
        b'K' => [0x88, 0x90, 0xA0, 0xC0, 0xA0, 0x90, 0x88, 0x00],
        b'L' => [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xF8, 0x00],
        b'M' => [0x88, 0xD8, 0xA8, 0xA8, 0x88, 0x88, 0x88, 0x00],
        b'N' => [0x88, 0xC8, 0xA8, 0x98, 0x88, 0x88, 0x88, 0x00],
        b'O' => [0x70, 0x88, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00],
        b'P' => [0xF0, 0x88, 0x88, 0xF0, 0x80, 0x80, 0x80, 0x00],
        b'Q' => [0x70, 0x88, 0x88, 0x88, 0xA8, 0x90, 0x68, 0x00],
        b'R' => [0xF0, 0x88, 0x88, 0xF0, 0xA0, 0x90, 0x88, 0x00],
        b'S' => [0x70, 0x88, 0x80, 0x70, 0x08, 0x88, 0x70, 0x00],
        b'T' => [0xF8, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x00],
        b'U' => [0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x70, 0x00],
        b'V' => [0x88, 0x88, 0x88, 0x88, 0x88, 0x50, 0x20, 0x00],
        b'W' => [0x88, 0x88, 0x88, 0xA8, 0xA8, 0xD8, 0x88, 0x00],
        b'X' => [0x88, 0x88, 0x50, 0x20, 0x50, 0x88, 0x88, 0x00],
        b'Y' => [0x88, 0x88, 0x50, 0x20, 0x20, 0x20, 0x20, 0x00],
        b'Z' => [0xF8, 0x08, 0x10, 0x20, 0x40, 0x80, 0xF8, 0x00],
        b':' => [0x00, 0x20, 0x20, 0x00, 0x00, 0x20, 0x20, 0x00],
        _ => [0x00; 8],
    }
}
