use core::convert::Infallible;

use arduino_hal::prelude::_unwrap_infallible_UnwrapInfallible;
use embedded_hal::serial;
use nb::block;
use psx_bridge::{Command, EnumExt, Event};

pub trait Write<T> {
    fn write(&mut self, data: T);
}

pub trait Read<T> {
    fn read(serial: &mut T) -> Option<Self>
    where
        Self: Sized;

    fn read_blocking(serial: &mut T) -> Self
    where
        Self: Sized;
}

impl<T> Write<u8> for T
where
    T: serial::Write<u8, Error = Infallible>,
{
    fn write(&mut self, data: u8) {
        block!(serial::Write::write(self, data)).unwrap_infallible();
    }
}

impl<T> Write<bool> for T
where
    T: Write<u8>,
{
    fn write(&mut self, data: bool) {
        self.write(data as u8);
    }
}

impl<const N: usize, T> Write<[u8; N]> for T
where
    T: Write<u8>,
{
    fn write(&mut self, data: [u8; N]) {
        for x in data {
            self.write(x);
        }
    }
}

impl<T> Write<&[u8]> for T
where
    T: Write<u8>,
{
    fn write(&mut self, data: &[u8]) {
        for x in data {
            self.write(*x);
        }
    }
}

impl<T> Write<u16> for T
where
    T: Write<[u8; 2]>,
{
    fn write(&mut self, data: u16) {
        self.write(data.to_le_bytes());
    }
}

impl<T> Write<u64> for T
where
    T: Write<[u8; 8]>,
{
    fn write(&mut self, data: u64) {
        self.write(data.to_le_bytes());
    }
}

impl<'a, T> Write<&'a str> for T
where
    T: Write<u64> + Write<&'a [u8]>,
{
    fn write(&mut self, data: &'a str) {
        self.write(data.len() as u64);
        self.write(data.as_bytes());
    }
}

impl<'a, T> Write<&Event<'a>> for T
where
    T: Write<u8> + for<'b> Write<&'b str>,
{
    fn write(&mut self, data: &Event) {
        self.write(data.discriminant());
        match data {
            Event::Error { message, fatal } => {
                self.write(*message);
                self.write(*fatal);
            }
            Event::ControllerPlugged(r#type) => self.write(*r#type as u8),
            Event::ControllerUnplugged => (),
            Event::ButtonsPressed(buttons) | Event::ButtonsReleased(buttons) => {
                self.write(buttons.bits());
            }
            Event::JoystickMoved(id, position) => {
                self.write(*id as u8);
                self.write(position.x);
                self.write(position.y);
            }
        }
    }
}

impl<'a, T> Write<Event<'a>> for T
where
    T: for<'b> Write<&'b Event<'a>>,
{
    fn write(&mut self, data: Event<'a>) {
        self.write(&data);
    }
}

impl<T> Read<T> for u8
where
    T: serial::Read<Self, Error = Infallible>,
{
    fn read(serial: &mut T) -> Option<Self>
    where
        Self: Sized,
    {
        serial.read().ok()
    }

    fn read_blocking(serial: &mut T) -> Self
    where
        Self: Sized,
    {
        block!(serial.read()).unwrap_infallible()
    }
}

impl<T> Read<T> for Command
where
    u8: Read<T>,
{
    fn read(serial: &mut T) -> Option<Self>
    where
        Self: Sized,
    {
        let discriminant = u8::read(serial)?;
        Some(match discriminant {
            0x01 => Self::SetSmallMotorEnabled(u8::read_blocking(serial) != 0),
            0x02 => Self::SetBigMotorPower(u8::read_blocking(serial)),
            // TODO: make this a soft error
            value => panic!("Invalid command discriminant: {value}"),
        })
    }

    // unused, but necessary for the trait
    fn read_blocking(serial: &mut T) -> Self
    where
        Self: Sized,
    {
        let discriminant = u8::read_blocking(serial);
        match discriminant {
            0x01 => Self::SetSmallMotorEnabled(u8::read_blocking(serial) != 0),
            0x02 => Self::SetBigMotorPower(u8::read_blocking(serial)),
            // TODO: make this a soft error
            value => panic!("Invalid command discriminant: {value}"),
        }
    }
}
