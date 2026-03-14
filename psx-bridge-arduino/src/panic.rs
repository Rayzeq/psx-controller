use crate::format::Buffer;
use crate::Write;
use arduino_hal::{default_serial, delay_ms, pins, prelude::*, Peripherals};
use core::fmt::Write as _;
use psx_bridge::Event;

#[inline(never)]
#[panic_handler]
fn panic(info: &::core::panic::PanicInfo) -> ! {
    avr_device::interrupt::disable();

    // Safety: code has crashed and interrupts are disabled,
    // so we should be the only one using the peripherals
    let dp = unsafe { Peripherals::steal() };
    let pins = pins!(dp);
    let mut serial = default_serial!(dp, pins, 57600);
    let mut led = pins.d13.into_output();

    let mut buffer = Buffer::new();
    write!(&mut buffer, "Panic").unwrap();

    if let Some(location) = info.location() {
        write!(
            &mut buffer,
            " at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        )
        .unwrap();
    }

    if let Some(message) = info.message().and_then(core::fmt::Arguments::as_str) {
        write!(&mut buffer, ":\n{message}").unwrap();
    } else {
        write!(&mut buffer, " !").unwrap();
    }

    writeln!(&mut buffer).unwrap();

    Write::write(
        &mut serial,
        Event::Error {
            message: &buffer,
            fatal: true,
        },
    );

    serial.write_str("\x00\n\r").unwrap_infallible();
    serial.write_str(&buffer).unwrap_infallible();

    loop {
        led.toggle();
        delay_ms(100);
    }
}
