use arduino_hal::{hal::usart::Usart0, DefaultClock};
use avr_device::interrupt;
use core::{cell::RefCell, fmt::Write};
use ufmt::uWrite;

type Console = Usart0<DefaultClock>;
pub static CONSOLE: interrupt::Mutex<RefCell<Option<Console>>> =
    interrupt::Mutex::new(RefCell::new(None));

pub struct WriteWrapper<'a, W: uWrite>(pub &'a mut W);

impl<'a, W: uWrite> Write for WriteWrapper<'a, W> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.write_str(s).map_err(|_| core::fmt::Error)
    }
}

#[macro_export]
macro_rules! print {
    ($($t:tt)*) => {{
        use ::core::fmt::Write as _;
        ::avr_device::interrupt::free(|cs| {
            if let Some(console) = $crate::serial::CONSOLE.borrow(cs).borrow_mut().as_mut() {
                ::core::write!(&mut $crate::serial::WriteWrapper(console), $($t)*).unwrap();
            }
        });
    }};
}

#[macro_export]
macro_rules! println {
    ($($t:tt)*) => {{
        use ::core::fmt::Write as _;
        ::avr_device::interrupt::free(|cs| {
            if let Some(console) = $crate::serial::CONSOLE.borrow(cs).borrow_mut().as_mut() {
                ::core::writeln!(&mut $crate::serial::WriteWrapper(console), $($t)*).unwrap();
            }
        });
    }};
}

pub fn init(console: Console) {
    interrupt::free(|cs| {
        *CONSOLE.borrow(cs).borrow_mut() = Some(console);
    });
}

pub fn flush() {
    interrupt::free(|cs| {
        if let Some(console) = CONSOLE.borrow(cs).borrow_mut().as_mut() {
            console.flush();
        }
    });
}
