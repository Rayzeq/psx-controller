#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]
#![feature(panic_info_message)]

use arduino_hal::{default_serial, delay_ms, pins, Peripherals};
use psx_bridge::{Command, Event};
use psx_lib::{Buttons, Controller, Error, Joystick};

mod format;
mod link;
mod panic;

use link::{Read, Write};

// -------------------------------
// | o  o  o | o  o  o | o  o  o |
// \_____________________________/
//
// Pins: 12, 11, 3.3V, GND, 5V, 10, 13, N/C, 9

#[arduino_hal::entry]
fn main() -> ! {
    let dp = Peripherals::take().unwrap();
    let pins = pins!(dp);

    let serial = default_serial!(dp, pins, 57600);
    let (mut rx, mut tx) = serial.split();

    let mut controller = Controller::new(
        pins.d12.into_pull_up_input(),
        pins.d11.into_output_high(),
        (),
        (),
        (),
        pins.d10.into_output_high(),
        pins.d13.into_output_high(),
        (),
        pins.d9.into_pull_up_input(),
        dp.TC0,
    );
    // wait for everything to be ready (otherwise there is a "phantom connection"
    // that works for some reason)
    delay_ms(100);

    let mut connected = false;
    let mut old_buttons = Buttons::empty();
    let mut old_left_joystick = Joystick::default();
    let mut old_right_joystick = Joystick::default();
    loop {
        if let Some(command) = Command::read(&mut rx) {
            match command {
                Command::SetSmallMotorEnabled(enabled) => {
                    controller.set_small_motor_on(enabled);
                }
                Command::SetBigMotorPower(power) => {
                    controller.set_big_motor_power(power);
                }
            }
        }

        if connected {
            match controller.poll() {
                Ok(()) => {
                    let buttons = controller.buttons();

                    let released = old_buttons - buttons;
                    if !released.is_empty() {
                        tx.write(Event::ButtonsReleased(released));
                    }
                    let pressed = buttons - old_buttons;
                    if !pressed.is_empty() {
                        tx.write(Event::ButtonsPressed(pressed));
                    }

                    old_buttons = buttons;

                    let left_joystick = controller.left_joystick();
                    if left_joystick != old_left_joystick {
                        tx.write(Event::JoystickMoved(
                            psx_bridge::JoystickId::Left,
                            left_joystick,
                        ));
                        old_left_joystick = left_joystick;
                    }

                    let right_joystick = controller.right_joystick();
                    if right_joystick != old_right_joystick {
                        tx.write(Event::JoystickMoved(
                            psx_bridge::JoystickId::Right,
                            right_joystick,
                        ));
                        old_right_joystick = right_joystick;
                    }
                }
                Err(Error::MissingAck) => {
                    tx.write(Event::ControllerUnplugged);
                    connected = false;
                }
                Err(e) => {
                    tx.write(Event::Error {
                        message: format!("Error while talking to controller: {e:?}"),
                        fatal: false,
                    });
                }
            }
        } else {
            match controller.connect() {
                None => (),
                Some(Ok((r#type, _))) => {
                    connected = true;
                    tx.write(Event::ControllerPlugged(r#type));
                }
                Some(Err(e)) => {
                    tx.write(Event::Error {
                        message: format!("Error while connecting to controller: {e:?}"),
                        fatal: false,
                    });
                }
            }
            // wait between connection requests, because why not
            delay_ms(100);
        }
    }
}
