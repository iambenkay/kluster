use core::fmt;

use crate::motherboards;

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::print::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    motherboards::diagnostics(args);
    if motherboards::display::is_initialized() {
        let _ = motherboards::console::GenericWriter.write_fmt(args);
    }
}
