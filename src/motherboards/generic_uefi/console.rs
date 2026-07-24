use core::fmt::Write;

pub struct UefiWriter;

impl core::fmt::Write for UefiWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        uefi::system::with_stdout(|stdout| stdout.write_str(s))
    }
}
