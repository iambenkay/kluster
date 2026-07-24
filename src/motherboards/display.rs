use crate::color;
use crate::geometry;
#[cfg(any(feature = "generic-uefi"))]
use crate::motherboards::generic_uefi::display::UefiFrameBuffer;
use crate::types::KernelResult;

#[cfg(any(feature = "raspi"))]
use super::raspberrypi::hdmi::RaspiHdmiBuffer;

pub fn display_buffer() -> KernelResult<impl DisplayBuffer> {
    #[cfg(any(feature = "raspi"))]
    return RaspiHdmiBuffer::new();

    #[cfg(any(feature = "generic-uefi"))]
    UefiFrameBuffer::new()
}

pub trait DisplayBuffer {
    fn clear(&self, color: &color::Color);
    fn draw_rect(&self, p1: geometry::Point, p2: geometry::Point, color: &color::Color);
    fn draw_triangle(
        &self,
        p0: geometry::Point,
        p1: geometry::Point,
        p2: geometry::Point,
        color: &color::Color,
    );
    fn debug(&self);
}
