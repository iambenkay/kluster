use core::fmt::{self, Write};

pub(super) struct Pl011(pub usize);

impl Write for Pl011 {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let data = self.0 as *mut u32;
        let flags = (self.0 + 0x18) as *const u32;
        for byte in text.bytes() {
            // Firmware has already configured the UART. Never block a fatal report forever.
            let mut retries = 100_000;
            const BUSY: u32 = 1 << 3;
            const TX_EMPTY: u32 = 1 << 7;
            while unsafe { flags.read_volatile() } & (BUSY | TX_EMPTY) != TX_EMPTY {
                if retries == 0 {
                    return Err(fmt::Error);
                }
                retries -= 1;
            }
            unsafe { data.write_volatile(u32::from(byte)) };
        }
        Ok(())
    }
}
