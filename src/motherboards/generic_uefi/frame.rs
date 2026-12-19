use uefi::boot::{self, ScopedProtocol};
use uefi::proto::console::gop::{GraphicsOutput, Mode, PixelFormat};

use crate::motherboards::display::FrameConfig;
use crate::types::{KernelError, KernelResult};

pub fn get_uefi_frame_config() -> KernelResult<FrameConfig> {
    let Ok(handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
        crate::println!("uefi: no GraphicsOutput protocol handle found");
        return Err(KernelError::BufferInitError);
    };
    let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(handle) else {
        crate::println!("uefi: failed to open GraphicsOutput protocol exclusively");
        return Err(KernelError::BufferInitError);
    };

    let mode = get_max_1920w_mode(&mut gop);
    let bgr = match mode.info().pixel_format() {
        PixelFormat::Rgb => false,
        PixelFormat::Bgr => true,
        _ => {
            crate::println!("uefi: GOP pixel format is Bitmask/BltOnly, unsupported");
            return Err(KernelError::BufferInitError);
        }
    };

    let (width, height) = mode.info().resolution();

    let stride_px = mode.info().stride();
    let bpp: u32 = 4;
    let stride = u32::try_from(stride_px)
        .ok()
        .and_then(|pixels| pixels.checked_mul(bpp))
        .ok_or(KernelError::BufferInitError)?;

    let mut fb = gop.frame_buffer();
    let base = fb.as_mut_ptr() as usize;
    let size = fb.size();

    crate::println!(
        "uefi: GOP ok {width}x{height} stride={stride} base={base:#x} size={size} bgr={bgr}"
    );

    Ok(FrameConfig {
        base,
        size,
        width: u32::try_from(width).map_err(|_| KernelError::BufferInitError)?,
        height: u32::try_from(height).map_err(|_| KernelError::BufferInitError)?,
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
