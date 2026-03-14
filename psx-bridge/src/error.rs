#[derive(Debug)]
#[cfg_attr(feature = "std", derive(thiserror::Error))]
pub enum Error {
    #[cfg_attr(feature = "std", error("Unknown controller type: {0}"))]
    UnknownType(u8),
    #[cfg_attr(feature = "std", error("Unknown joystick identifier: {0}"))]
    UnknownJoystick(u8),
}
