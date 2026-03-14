use core::{fmt::Write, ops::Deref};

pub struct Buffer {
    position: usize,
    buffer: [u8; 512],
}

impl Buffer {
    pub const fn new() -> Self {
        Self {
            position: 0,
            buffer: [0; 512],
        }
    }
}

impl Write for Buffer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for (i, byte) in s.as_bytes().iter().copied().enumerate() {
            self.buffer[self.position + i] = byte;
        }
        self.position += s.len();

        Ok(())
    }
}

impl Deref for Buffer {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        // Safety: only Write::write_str can write into the buffer, so it's valid utf8
        unsafe { core::str::from_utf8_unchecked(&self.buffer[..self.position]) }
    }
}

#[macro_export]
macro_rules! format {
    ($($t:tt)*) => {&{
        use ::core::fmt::Write as _;
        let mut buffer = $crate::format::Buffer::new();
        ::core::write!(&mut buffer, $($t)*).unwrap();
        buffer
    }};
}
