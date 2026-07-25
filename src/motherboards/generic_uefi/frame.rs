use uefi::boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

use crate::motherboards::display::FrameConfig;
use crate::types::{KernelError, KernelResult};

pub fn get_uefi_frame_config() -> KernelResult<FrameConfig> {
    let Ok(handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
        return Err(KernelError::BufferInitError);
    };
    let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(handle) else {
        return Err(KernelError::BufferInitError);
    };

    let bgr = match gop.current_mode_info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => return Err(KernelError::BufferInitError),
    };
    let (width, height) = gop.current_mode_info().resolution();
    let stride = gop.current_mode_info().stride();

    let mut fb = gop.frame_buffer();
    let base = fb.as_mut_ptr() as usize;
    let size = fb.size();

    Ok(FrameConfig {
        base,
        size,
        width: width as u32,
        height: height as u32,
        stride: stride as u32,
        bpp: if width != 0 {
            (stride / width) as u32
        } else {
            4
        },
        bgr,
    })
}
