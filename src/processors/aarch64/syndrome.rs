pub struct Syndrome(pub u64);

impl Syndrome {
    fn class(&self) -> u64 {
        (self.0 >> 26) & 0x3f
    }

    pub fn describe(&self) -> &'static str {
        match self.class() {
            0x00 => "unknown instruction",
            0x15 => "supervisor call",
            0x20 | 0x21 => "instruction abort",
            0x22 => "PC alignment fault",
            0x24 | 0x25 => "data abort",
            0x26 => "SP alignment fault",
            0x3c => "breakpoint",
            _ => "unclassified",
        }
    }

    pub fn has_fault_address(&self) -> bool {
        const FAR_NOT_VALID: u64 = 1 << 10;
        matches!(self.class(), 0x20 | 0x21 | 0x24 | 0x25) && self.0 & FAR_NOT_VALID == 0
    }
}
