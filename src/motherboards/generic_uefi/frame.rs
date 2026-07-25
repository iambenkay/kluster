use core::fmt::Write;

use uefi::boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

use crate::motherboards::display::FrameConfig;
use crate::types::{KernelError, KernelResult};

fn diag(msg: &str) {
    uefi::system::with_stdout(|stdout| stdout.write_str(msg)).ok();
}

pub fn get_uefi_frame_config() -> KernelResult<FrameConfig> {
    let Ok(handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
        diag("uefi: no GraphicsOutput protocol handle found\r\n");
        return Err(KernelError::BufferInitError);
    };
    let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(handle) else {
        diag("uefi: failed to open GraphicsOutput protocol exclusively\r\n");
        return Err(KernelError::BufferInitError);
    };

    if let Some(biggest) = gop.modes().max_by_key(|mode| {
        let (w, h) = mode.info().resolution();
        w * h
    }) {
        gop.set_mode(&biggest).ok();
    }

    let bgr = match gop.current_mode_info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => {
            diag("uefi: GOP pixel format is Bitmask/BltOnly, unsupported\r\n");
            return Err(KernelError::BufferInitError);
        }
    };

    let (width, height) = gop.current_mode_info().resolution();

    let stride_px = gop.current_mode_info().stride();
    let bpp: u32 = 4;
    let stride = stride_px as u32 * bpp;

    let mut fb = gop.frame_buffer();
    let base = fb.as_mut_ptr() as usize;
    let size = fb.size();

    uefi::system::with_stdout(|stdout| {
        write!(
            stdout,
            "uefi: GOP ok {}x{} stride={} base={:#x} size={} bgr={}\r\n",
            width, height, stride, base, size, bgr
        )
    })
    .ok();

    Ok(FrameConfig {
        base,
        size,
        width: width as u32,
        height: height as u32,
        stride,
        bpp,
        bgr,
    })
}
