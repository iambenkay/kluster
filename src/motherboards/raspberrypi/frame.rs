use super::mailbox::{mbox_call, mbox_get, mbox_set};
use crate::motherboards::display::FrameConfig;

use crate::types::{KernelError, KernelResult};

#[cfg(feature = "device")]
const PHYSICAL_WIDTH: u32 = 3440;
#[cfg(feature = "device")]
const PHYSICAL_HEIGHT: u32 = 1440;

#[cfg(feature = "emulator")]
const PHYSICAL_WIDTH: u32 = 1500;
#[cfg(feature = "emulator")]
const PHYSICAL_HEIGHT: u32 = 900;

const MBOX_REQUEST: u32 = 0;
const MBOX_CH_PROP: u32 = 8;
const MBOX_TAG_LAST: u32 = 0;

const PHYSICAL_SIZE_TAG: u32 = 0x0004_8003;
const VIRTUAL_SIZE_TAG: u32 = 0x0004_8004;
const VIRTUAL_OFFSET_TAG: u32 = 0x0004_8009;
const DEPTH_TAG: u32 = 0x0004_8005;
const PIXEL_ORDER_TAG: u32 = 0x0004_8006;
const FRAME_BUFFER_TAG: u32 = 0x0004_0001;
const PITCH_TAG: u32 = 0x0004_0008;

pub fn get_raspi_frame_config() -> KernelResult<FrameConfig> {
    const BUFFER_SIZE: u32 = 35 * 4;

    mbox_set(0, BUFFER_SIZE);
    mbox_set(1, MBOX_REQUEST);

    mbox_set(2, PHYSICAL_SIZE_TAG);
    mbox_set(3, 8);
    mbox_set(4, 8);
    mbox_set(5, PHYSICAL_WIDTH);
    mbox_set(6, PHYSICAL_HEIGHT);

    mbox_set(7, VIRTUAL_SIZE_TAG);
    mbox_set(8, 8);
    mbox_set(9, 8);
    mbox_set(10, PHYSICAL_WIDTH);
    mbox_set(11, PHYSICAL_HEIGHT);

    mbox_set(12, VIRTUAL_OFFSET_TAG);
    mbox_set(13, 8);
    mbox_set(14, 8);
    mbox_set(15, 0);
    mbox_set(16, 0);

    mbox_set(17, DEPTH_TAG);
    mbox_set(18, 4);
    mbox_set(19, 4);
    mbox_set(20, 32);

    mbox_set(21, PIXEL_ORDER_TAG);
    mbox_set(22, 4);
    mbox_set(23, 4);
    mbox_set(24, 1); // 1 = RGB

    mbox_set(25, FRAME_BUFFER_TAG);
    mbox_set(26, 8);
    mbox_set(27, 8);
    mbox_set(28, 4096); // request 4096-byte alignment; returns frame buffer ptr here
    mbox_set(29, 0); //    returns size here

    mbox_set(30, PITCH_TAG);
    mbox_set(31, 4);
    mbox_set(32, 4);
    mbox_set(33, 0); // returns pitch here

    mbox_set(34, MBOX_TAG_LAST);

    if mbox_call(MBOX_CH_PROP) && mbox_get(20) == 32 && mbox_get(28) != 0 {
        let base = (mbox_get(28) & 0x3FFF_FFFF) as usize;
        let size = mbox_get(29) as usize;
        let width = mbox_get(5);
        let height = mbox_get(6);
        let stride = mbox_get(33);
        let bpp = stride
            .checked_div(width)
            .ok_or(KernelError::BufferInitError)?;
        let bgr = mbox_get(24) != 1;

        Ok(FrameConfig {
            base,
            size,
            width,
            height,
            stride,
            bpp,
            bgr,
        })
    } else {
        Err(KernelError::BufferInitError)
    }
}
