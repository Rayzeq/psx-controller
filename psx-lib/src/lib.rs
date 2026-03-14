#![no_std]
#![feature(error_in_core)]
#![feature(inline_const)]
#![feature(try_blocks)]

use arduino_hal::{
    delay_ms, delay_us,
    pac::TC0,
    port::{
        mode::{Input, Output, PullUp},
        Pin, PinOps,
    },
};
use core::cmp::max;
pub use psx_bridge::{Buttons, Joystick, Type};

mod error;
mod timer;

pub use error::Error;
use timer::Timer;

/// Clock Period (µs)
///
/// Inverse of clock frequency, i.e.: time for a *full* clock cycle, from falling
/// edge to the next falling edge.
const CLK_PERIOD: u32 = 40;

/// Time to wait after inverting clock (µs)
///
/// Must be less than [`CLK_PERIOD`] / 2
const HOLD_TIME: u32 = 2;

/// Attention Delay (µs)
///
/// Time between attention being issued to the controller and the first clock edge.
const ATTN_DELAY: u32 = 15;

/// Command delay (ms)
///
/// Minimum time between two commands.
const COMMAND_DELAY: u16 = 16;

/// Timeout to receive the ack (µs)
const ACK_TIMEOUT: u16 = 100;

pub struct Controller<CLK: PinOps, DAT: PinOps, CMD: PinOps, ATT: PinOps, ACK: PinOps> {
    pins: Pins<CLK, DAT, CMD, ATT, ACK>,
    timer: Timer,
    mode: Mode,
    small_motor_on: bool,
    big_motor_power: u8,
    buttons: Buttons,
    left_joystick: Joystick,
    right_joystick: Joystick,
}

/// -------------------------------
/// | o  o  o | o  o  o | o  o  o |
/// \_____________________________/
///
/// Data, Command, N/C (7.6V-9V, vibration motor power ?), Ground, VCC (5V),
/// Attention, Clock, N/C, Acknowledge
struct Pins<CLK: PinOps, DAT: PinOps, CMD: PinOps, ATT: PinOps, ACK: PinOps> {
    clock: Pin<Output, CLK>,
    data: Pin<Input<PullUp>, DAT>,
    command: Pin<Output, CMD>,
    attention: Pin<Output, ATT>,
    ack: Pin<Input<PullUp>, ACK>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Digital = 0x04,
    Analog = 0x07,
    Configuration = 0x0f,
}

impl<CLK: PinOps, DAT: PinOps, CMD: PinOps, ATT: PinOps, ACK: PinOps>
    Controller<CLK, DAT, CMD, ATT, ACK>
{
    #[must_use]
    pub fn new(
        data: Pin<Input<PullUp>, DAT>,
        mut command: Pin<Output, CMD>,
        (): (),
        (): (),
        (): (),
        mut attention: Pin<Output, ATT>,
        mut clock: Pin<Output, CLK>,
        (): (),
        ack: Pin<Input<PullUp>, ACK>,
        timer: TC0,
    ) -> Self {
        clock.set_high();
        command.set_high();
        attention.set_high();

        Self {
            pins: Pins {
                clock,
                data,
                command,
                attention,
                ack,
            },
            timer: Timer::new(timer),
            mode: Mode::Digital,
            small_motor_on: false,
            big_motor_power: 0,
            buttons: Buttons::empty(),
            left_joystick: Joystick::default(),
            right_joystick: Joystick::default(),
        }
    }

    /// Try to connect to the controller.
    pub fn connect(&mut self) -> Option<Result<(Type, bool), Error>> {
        // use basic_poll because the controller might not be in digital mode
        // if it was alredy connected before
        match self.basic_poll() {
            Ok(()) => (),
            Err(Error::MissingAck) => return None,
            Err(e) => return Some(Err(e)),
        }

        Some(self._connect())
    }

    fn _connect(&mut self) -> Result<(Type, bool), Error> {
        self.set_config_mode(true)?;
        self.set_analog_mode(true, true)?;
        self.set_vibration_motors_enabled(true, true)?;
        let infos = self.get_controller_infos()?;
        self.set_config_mode(false)?;

        Ok(infos)
    }

    pub const fn buttons(&self) -> Buttons {
        self.buttons
    }

    pub const fn left_joystick(&self) -> Joystick {
        self.left_joystick
    }

    pub const fn right_joystick(&self) -> Joystick {
        self.right_joystick
    }

    pub fn small_motor_on(&mut self) -> bool {
        self.small_motor_on
    }

    pub fn set_small_motor_on(&mut self, enable: bool) {
        self.small_motor_on = enable;
    }

    pub fn big_motor_power(&mut self) -> u8 {
        self.big_motor_power
    }

    pub fn set_big_motor_power(&mut self, power: u8) {
        self.big_motor_power = power;
    }
}

/// Low-level commands.
impl<CLK: PinOps, DAT: PinOps, CMD: PinOps, ATT: PinOps, ACK: PinOps>
    Controller<CLK, DAT, CMD, ATT, ACK>
{
    pub fn poll(&mut self) -> Result<(), Error> {
        let small_motor = if self.small_motor_on { 0xff } else { 0x00 };
        let command = &[small_motor, self.big_motor_power];

        match self.mode {
            Mode::Digital => {
                let mut buffer = [0; 2];
                self.command(0x42, command, &mut buffer, false)?;
                // bit is 1 for "released" and 0 for "pressed", so we invert that
                self.buttons = Buttons::from_bits_retain(!u16::from_ne_bytes(buffer));
            }
            Mode::Analog | Mode::Configuration => {
                let mut buffer = [0; 6];
                self.command(0x42, command, &mut buffer, false)?;

                let [b1, b2, rx, ry, lx, ly] = buffer;
                self.buttons = Buttons::from_bits_retain(!u16::from_ne_bytes([b1, b2]));
                self.left_joystick.x = lx;
                self.left_joystick.y = ly;
                self.right_joystick.x = rx;
                self.right_joystick.y = ry;
            }
        }

        Ok(())
    }

    /// More basic and error-tolerant version of the poll command.
    ///
    /// This is used to get the new mode after exiting coniguration
    /// mode, because we don't know the current mode anymore.
    fn basic_poll(&mut self) -> Result<(), Error> {
        let small_motor = if self.small_motor_on { 0xff } else { 0x00 };
        let command = &[small_motor, self.big_motor_power];

        let mut buffer = [0; 2];
        self.command(0x42, command, &mut buffer, true)?;

        Ok(())
    }

    fn set_config_mode(&mut self, enable: bool) -> Result<(), Error> {
        if self.mode == Mode::Configuration && !enable {
            // returns all 0
            self.command(
                0x43,
                // The first byte tells the controller to disable the config mode.
                // The rest is padding, for some reason it NEEDS to be 0x5a and not 0x00.
                &[0x00, 0x5a, 0x5a, 0x5a, 0x5a, 0x5a],
                &mut [0; 6],
                false,
            )?;

            // get the new mode from the controller, because we can't know
            // whether we're in digital or analog mode
            self.basic_poll()
        } else if self.mode == Mode::Digital && enable {
            // returns button data (like poll), we ignore it
            self.command(0x43, &[0x01], &mut [0; 2], false)?;
            self.mode = Mode::Configuration;
            // that poll is unecessary, but it's a good way to validate that
            // everything worked correclty
            self.poll()
        } else if self.mode == Mode::Analog && enable {
            // returns button data (like poll), we ignore it
            self.command(0x43, &[0x01], &mut [0; 6], false)?;
            self.mode = Mode::Configuration;
            // that poll is unecessary, but it's a good way to validate that
            // everything worked correclty
            self.poll()
        } else {
            Ok(())
        }
    }

    fn set_analog_mode(&mut self, analog: bool, lock: bool) -> Result<(), Error> {
        if self.mode != Mode::Configuration {
            return Err(Error::WrongMode);
        }

        let lock_byte = if lock { 0x03 } else { 0x00 };
        self.command(0x44, &[analog as u8, lock_byte], &mut [0; 6], false)
    }

    /// Returns the controller type and whether the led is on of off
    fn get_controller_infos(&mut self) -> Result<(Type, bool), Error> {
        if self.mode != Mode::Configuration {
            return Err(Error::WrongMode);
        }

        let buffer = &mut [0; 6];
        self.command(0x45, &[0x5a, 0x5a, 0x5a, 0x5a, 0x5a, 0x5a], buffer, false)?;

        Ok((Type::try_from(buffer[0])?, buffer[2] != 0))
    }

    fn set_vibration_motors_enabled(&mut self, small: bool, big: bool) -> Result<(), Error> {
        if self.mode != Mode::Configuration {
            return Err(Error::WrongMode);
        }

        self.command(
            0x4d,
            &[
                if small { 0x00 } else { 0xff },
                if big { 0x01 } else { 0xff },
                0xff,
                0xff,
                0xff,
                0xff,
            ],
            &mut [0; 6],
            false,
        )
    }
}

/// Raw communications.
impl<CLK: PinOps, DAT: PinOps, CMD: PinOps, ATT: PinOps, ACK: PinOps>
    Controller<CLK, DAT, CMD, ATT, ACK>
{
    /// Send one command to the controller and get back the associated data.
    fn command<const COMMAND_SIZE: usize, const DATA_SIZE: usize>(
        &mut self,
        id: u8,
        command: &[u8; COMMAND_SIZE],
        data: &mut [u8; DATA_SIZE],
        unknown_size: bool,
    ) -> Result<(), Error> {
        const {
            assert!(DATA_SIZE >= COMMAND_SIZE);
        };

        self.pins.attention.set_low();
        delay_us(ATTN_DELAY);

        let result = try {
            // Header: 0x01 0xCC 0x00
            //         0xff 0xML 0x54
            // CC is command id, M is controller mode, L is number of words (2 bytes) that come
            // after the header
            let response = self.communicate(0x01, true)?;
            if response != 0xff {
                return Err(Error::InvalidHeaderValue {
                    expected: 0xff,
                    found: response,
                });
            }

            let header = self.communicate(id, true)?;
            self.mode = Mode::try_from((header & 0xf0) >> 4)?;
            let response_len = (header & 0x0f) as usize * 2;
            if !unknown_size && response_len != DATA_SIZE {
                return Err(Error::InvalidResponseLength {
                    expected: data.len(),
                    found: response_len,
                });
            }

            let response = self.communicate(0x00, true)?;
            if response != 0x5a {
                return Err(Error::InvalidHeaderValue {
                    expected: 0x5a,
                    found: response,
                });
            }

            let response_size = max(DATA_SIZE, response_len);
            let last_byte_index = response_size - 1;

            // Body
            for i in 0..COMMAND_SIZE {
                data[i] = self.communicate(command[i], i != last_byte_index)?;
            }
            for i in COMMAND_SIZE..DATA_SIZE {
                data[i] = self.communicate(0x00, i != last_byte_index)?;
            }
            for i in DATA_SIZE..response_size {
                self.communicate(0x00, i != last_byte_index)?;
            }
        };

        self.pins.attention.set_high();
        delay_ms(COMMAND_DELAY);

        // println!(
        //     "cmd: {command:?} dat: {data:?} additional: {}",
        //     response_size - DATA_SIZE
        // );

        result
    }

    /// Read/write 1 byte to the controller.
    fn communicate(&mut self, send: u8, needs_ack: bool) -> Result<u8, Error> {
        //            |BIT 0|BIT 1|BIT 2|BIT 3|BIT 4|BIT 5|BIT 6|BIT 7|
        // CLOCK -----___---___---___---___---___---___---___---___-----------
        //
        // DATA  -----000000111111222222333333444444555555666666777777--------
        //               *     *     *     *     *     *     *     *
        // CMND  -----000000111111222222333333444444555555666666777777--------
        //
        // ACK   ----------------------------------------------------------__-
        let mut receive: u8 = 0;

        // 1. Start state, all is high
        for i in 0..8u8 {
            // 2. Clock drop low, `i` command bit is written
            self.pins.clock.set_low();
            delay_us(HOLD_TIME);

            if send & (1 << i) != 0 {
                self.pins.command.set_high();
            } else {
                self.pins.command.set_low();
            }

            delay_us(CLK_PERIOD / 2 - HOLD_TIME);

            // 3. Clock returns high, `i` data bit is read
            self.pins.clock.set_high();
            delay_us(HOLD_TIME);

            if self.pins.data.is_high() {
                receive |= 1 << i;
            }

            delay_us(CLK_PERIOD / 2 - HOLD_TIME);
        }

        // TODO: should we set CMD to high, just in case ?
        // Note: I remember setting it after the ack check because it takes too long
        // so we could miss the ack if we do it here, but I'm not certain

        // 4. Wait until ack is received, return an error if the timeout is reached
        if needs_ack {
            self.timer.reset();
            while self.timer.micros() < ACK_TIMEOUT {
                if self.pins.ack.is_low() {
                    return Ok(receive);
                }
                // ack is minimum 2us, wait 1 to be sure to catch it
                delay_us(1);
            }
            return Err(Error::MissingAck);
        }

        Ok(receive)
    }
}

impl TryFrom<u8> for Mode {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0x04 => Self::Digital,
            0x07 => Self::Analog,
            0x0f => Self::Configuration,
            value => return Err(Error::InvalidMode(value)),
        })
    }
}
