#![no_std]
#![no_main]
#![feature(panic_info_message)]

use arduino_hal::{default_serial, delay_ms, pins, Peripherals};
use psx_lib::{Buttons, Controller, Error};

mod panic;
mod serial;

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
    serial::init(serial);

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
    loop {
        if connected {
            match controller.poll() {
                Ok(()) => {
                    println!(
                        "{:?} {:?} {:?}",
                        controller.buttons(),
                        controller.left_joystick(),
                        controller.right_joystick()
                    );
                    if controller.buttons().contains(Buttons::CROSS) {
                        controller.set_small_motor_on(true);
                    } else {
                        controller.set_small_motor_on(false);
                    }
                    if controller.buttons().contains(Buttons::CIRCLE) {
                        controller.set_big_motor_power(255);
                    } else {
                        controller.set_big_motor_power(0);
                    }
                }
                Err(Error::MissingAck) => {
                    println!("Disconnected");
                    connected = false;
                }
                Err(e) => println!("Error while talking to controller: {e:?}"),
            }
        } else {
            match controller.connect() {
                None => (),
                Some(Err(e)) => println!("Error while connecting to controller: {e:?}"),
                Some(Ok((r#type, led_on))) => {
                    connected = true;
                    println!("Connected!");
                    println!(
                        "Controller of type {:?}, led is {}",
                        r#type,
                        if led_on { "on" } else { "off" }
                    );
                }
            }
            // wait between connection requests, because why not
            delay_ms(100);
        }
    }
}
