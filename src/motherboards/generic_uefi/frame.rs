use core::fmt::Write;

use uefi::boot::{self, ScopedProtocol};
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

    let bgr = match gop.current_mode_info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => {
            diag("uefi: GOP pixel format is Bitmask/BltOnly, unsupported\r\n");
            return Err(KernelError::BufferInitError);
        }
    };

    let (width, height) = get_max_1920w_resolution(&mut gop);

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
        width,
        height,
        stride,
        bpp,
        bgr,
    })
}

fn get_max_1920w_resolution(gop: &mut ScopedProtocol<GraphicsOutput>) -> (u32, u32) {
    let mut modes = gop.modes();

    let mut max_mode = modes.next().expect("GOP modes was empty so it panicked");

    for mode in gop.modes() {
        let (w, h) = mode.info().resolution();

        if w >= 1920 {
            gop.set_mode(&mode)
                .expect("ModeInfo was invalid so it panicked");
            return (w as u32, h as u32);
        } else {
            max_mode = mode;
        }
    }

    gop.set_mode(&max_mode)
        .expect("ModeInfo was invalid so it panicked");

    let (w, h) = max_mode.info().resolution();
    (w as u32, h as u32)
}
