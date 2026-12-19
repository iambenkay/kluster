use core::sync::atomic::{AtomicBool, Ordering};

static REPORTING: AtomicBool = AtomicBool::new(false);

pub fn begin_fatal_report() {
    // Only the boot core runs. A fault in the diagnostic path must not recurse.
    if REPORTING.load(Ordering::Relaxed) {
        crate::processors::wait_forever();
    }
    REPORTING.store(true, Ordering::Relaxed);
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    begin_fatal_report();
    if let Some(location) = info.location() {
        crate::println!(
            "Panic at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    crate::println!("Panic: {}", info.message());
    crate::processors::wait_forever()
}

#[lang = "eh_personality"]
extern "C" fn eh_personality() {}
