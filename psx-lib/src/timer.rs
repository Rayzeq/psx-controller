use arduino_hal::pac::TC0;

pub struct Timer {
    tc0: TC0,
}

impl Timer {
    /// The time (µs) between two increments of the timer
    const TICK_TIME: u8 = 4;

    pub fn new(tc0: TC0) -> Self {
        // If I'm not dumb, this means that the timer increments each 4 µs (16Mhz / 64)
        // and it overflows each 256 * 4 µs = 1024 µs
        // The maximum time I measure with this timer is 100 µs, so it's okay
        tc0.tccr0b.write(|w| w.cs0().prescale_64());

        Self { tc0 }
    }

    pub fn reset(&self) {
        self.tc0.tcnt0.write(|w| w.bits(0));
    }

    pub fn ticks(&self) -> u8 {
        self.tc0.tcnt0.read().bits()
    }

    pub fn micros(&self) -> u16 {
        self.ticks() as u16 * Self::TICK_TIME as u16
    }
}
