#![cfg_attr(not(feature = "std"), no_std)]

use bitflags::bitflags;

mod error;
pub use error::Error;

#[cfg(feature = "std")]
type String<'a> = std::borrow::Cow<'a, str>;
#[cfg(not(feature = "std"))]
type String<'a> = &'a str;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Type {
    /// PS1 digital controller or Dualshock
    Dualshock = 0x01,
    /// PS2 Dualshock (have more capabilities, like analog buttons)
    Dualshock2 = 0x03,
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Buttons: u16 {
        const SELECT = 1 << 0;
        const L3 = 1 << 1;
        const R3 = 1 << 2;
        const START = 1 << 3;
        const UP = 1 << 4;
        const RIGHT = 1 << 5;
        const DOWN = 1 << 6;
        const LEFT = 1 << 7;
        const L2 = 1 << 8;
        const R2 = 1 << 9;
        const L1 = 1 << 10;
        const R1 = 1 << 11;
        const TRIANGLE = 1 << 12;
        const CIRCLE = 1 << 13;
        const CROSS = 1 << 14;
        const SQUARE = 1 << 15;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum JoystickId {
    Left = 0x01,
    Right = 0x02,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Joystick {
    pub x: u8,
    pub y: u8,
}

#[derive(Debug)]
#[repr(u8)]
pub enum Event<'a> {
    Error { message: String<'a>, fatal: bool } = 0x01,
    ControllerPlugged(Type) = 0x02,
    ControllerUnplugged = 0x03,
    ButtonsPressed(Buttons) = 0x04,
    ButtonsReleased(Buttons) = 0x05,
    JoystickMoved(JoystickId, Joystick) = 0x06,
}

#[derive(Debug)]
#[repr(u8)]
pub enum Command {
    SetSmallMotorEnabled(bool) = 0x01,
    SetBigMotorPower(u8) = 0x02,
}

// See: https://doc.rust-lang.org/std/mem/fn.discriminant.html
pub trait EnumExt {
    fn discriminant(&self) -> u8 {
        // SAFETY: Because `Self` is marked `repr(u8)`, its layout is a `repr(C)` `union`
        // between `repr(C)` structs, each of which has the `u8` discriminant as its first
        // field, so we can read the discriminant without offsetting the pointer.
        unsafe { *<*const _>::from(self).cast::<u8>() }
    }
}

impl<'a> EnumExt for Event<'a> {}
impl EnumExt for Command {}

impl TryFrom<u8> for Type {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0x01 => Self::Dualshock,
            0x03 => Self::Dualshock2,
            value => return Err(Error::UnknownType(value)),
        })
    }
}

impl TryFrom<u8> for JoystickId {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0x01 => Self::Left,
            0x02 => Self::Right,
            value => return Err(Error::UnknownJoystick(value)),
        })
    }
}
