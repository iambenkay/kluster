pub struct UefiWriter;

impl core::fmt::Write for UefiWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        Ok(())
    }
}
