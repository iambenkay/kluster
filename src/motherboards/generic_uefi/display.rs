use crate::{motherboards::display::DisplayBuffer, types::KernelResult};

pub struct UefiFrameBuffer;

impl UefiFrameBuffer {
    pub fn new() -> KernelResult<Self> {
        Ok(Self)
    }
}

impl DisplayBuffer for UefiFrameBuffer {
    fn clear(&self, color: &crate::color::Color) {
        todo!()
    }

    fn draw_rect(
        &self,
        p1: crate::geometry::Point,
        p2: crate::geometry::Point,
        color: &crate::color::Color,
    ) {
        todo!()
    }

    fn draw_triangle(
        &self,
        p0: crate::geometry::Point,
        p1: crate::geometry::Point,
        p2: crate::geometry::Point,
        color: &crate::color::Color,
    ) {
        todo!()
    }

    fn debug(&self) {
        todo!()
    }
}
