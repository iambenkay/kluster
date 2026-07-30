use core::fmt::Write;

use uefi::boot::{self, ScopedProtocol};
use uefi::proto::console::gop::{GraphicsOutput, Mode, PixelFormat};

use crate::motherboards::display::FrameConfig;
use crate::types::{KernelError, KernelResult};

macro_rules! serial_log {
    ($($arg:tt)*) => (uefi::system::with_stdout(|stdout| stdout.write_fmt(format_args!("{}\r\n", $($arg)*)).ok()));
}

pub fn get_uefi_frame_config() -> KernelResult<FrameConfig> {
    let Ok(handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
        serial_log!("uefi: no GraphicsOutput protocol handle found");
        return Err(KernelError::BufferInitError);
    };
    let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(handle) else {
        serial_log!("uefi: failed to open GraphicsOutput protocol exclusively");
        return Err(KernelError::BufferInitError);
    };

    let bgr = match gop.current_mode_info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => {
            serial_log!("uefi: GOP pixel format is Bitmask/BltOnly, unsupported");
            return Err(KernelError::BufferInitError);
        }
    };

    let mode = get_max_1920w_mode(&mut gop);

    let (width, height) = mode.info().resolution();

    let stride_px = mode.info().stride();
    let bpp: u32 = 4;
    let stride = stride_px as u32 * bpp;

    let mut fb = gop.frame_buffer();
    let base = fb.as_mut_ptr() as usize;
    let size = fb.size();

    serial_log!(
        "uefi: GOP ok {width}x{height} stride={stride} base={base:#x} size={size} bgr={bgr}"
    );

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

fn get_max_1920w_mode(gop: &mut ScopedProtocol<GraphicsOutput>) -> Mode {
    let mut modes = gop.modes();

    let mut max_mode = modes.next().expect("GOP modes was empty so it panicked");

    for mode in modes {
        let (w, _) = mode.info().resolution();

        if w >= 1920 {
            gop.set_mode(&mode)
                .expect("ModeInfo was invalid so it panicked");
            return mode;
        } else {
            max_mode = mode;
        }
    }

    gop.set_mode(&max_mode)
        .expect("ModeInfo was invalid so it panicked");
    max_mode
}
