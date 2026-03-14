#[derive(Debug)]
pub enum Error {
    MissingAck,
    InvalidMode(u8),
    InvalidResponseLength { expected: usize, found: usize },
    InvalidHeaderValue { expected: u8, found: u8 },
    WrongMode,
    Bridge(psx_bridge::Error),
}

impl From<psx_bridge::Error> for Error {
    fn from(value: psx_bridge::Error) -> Self {
        Self::Bridge(value)
    }
}
