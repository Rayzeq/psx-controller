# psx-lib

Embedded Rust library for interfacing with PlayStation controllers.

## Overview

`psx-lib` is a `no_std` embedded Rust library that provides low-level communication with PlayStation controllers (DualShock and DualShock 2). It implements the PSX serial protocol and handles all aspects of controller communication.

This library is designed for resource-constrained microcontrollers (specifically AVR/Arduino Uno) and provides:

- Controller detection and initialization
- Button state polling
- Analog joystick reading
- Force feedback (rumble) control
- Automatic mode negotiation (digital/analog)

## Features

- ✅ DualShock and DualShock 2 support
- ✅ Digital and analog mode switching
- ✅ Button state reading (16 buttons)
- ✅ Dual analog joystick reading
- ✅ Force feedback motor control
- ✅ Hot-plug detection
- ✅ `no_std` compatible (embedded systems)
- ✅ AVR-optimized timing

## Hardware Support

Currently tested on:
- Arduino Uno (ATmega328P)

The library uses [`arduino-hal`](https://github.com/Rahix/avr-hal) for hardware abstraction but could be adapted for other embedded platforms.

## Usage

```rust
use psx_lib::{Controller, Buttons, Joystick};
use arduino_hal::{pins, Peripherals, delay_ms};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = Peripherals::take().unwrap();
    let pins = pins!(dp);

    // Create controller with required pins
    let mut controller = Controller::new(
        pins.d12.into_pull_up_input(),  // Data
        pins.d11.into_output_high(),   // Command
        (), (), (),                     // Unused pins
        pins.d10.into_output_high(),   // Attention
        pins.d13.into_output_high(),   // Clock
        (),                             // Unused pin
        pins.d9.into_pull_up_input(),  // Ack
        dp.TC0,                         // Timer
    );

    // Wait for hardware to stabilize
    delay_ms(100);

    loop {
        // Try to connect to controller
        if let Some(Ok((controller_type, led_on))) = controller.connect() {
            // Controller connected!
            // controller_type: DualShock or DualShock2
            // led_on: whether the controller LED is on
            
            // Poll for new data
            match controller.poll() {
                Ok(()) => {
                    // Read button states
                    let buttons: Buttons = controller.buttons();
                    
                    // Read joystick positions (0-256)
                    let left: Joystick = controller.left_joystick();
                    let right: Joystick = controller.right_joystick();
                }
                Err(_) => {
                    // Controller disconnected
                }
            }
        }
        
        delay_ms(16); // Minimum delay between commands
    }
}
```

## API Overview

### `Controller`

Main struct for controller communication.

#### Construction
```rust
pub fn new(
    data: Pin<Input<PullUp>, DAT>,
    command: Pin<Output, CMD>,
    // ... other pins
    timer: TC0,
) -> Self
```

#### Connection
```rust
// Try to connect to the controller
pub fn connect(&mut self) -> Option<Result<(Type, bool), Error>>
```

#### Input Reading
```rust
// Poll controller for new data
pub fn poll(&mut self) -> Result<(), Error>

// Get current button state
pub fn buttons(&self) -> Buttons

// Get left joystick position
pub fn left_joystick(&self) -> Joystick

// Get right joystick position
pub fn right_joystick(&self) -> Joystick
```

#### Force Feedback
```rust
// Enable/disable small rumble motor
pub fn set_small_motor_on(&mut self, enable: bool)

// Set big rumble motor power (0-255)
pub fn set_big_motor_power(&mut self, power: u8)
```

### `Buttons`

Bitflags enum for button states:
- `SELECT`, `START`
- `UP`, `DOWN`, `LEFT`, `RIGHT`
- `TRIANGLE`, `CIRCLE`, `CROSS`, `SQUARE`
- `L1`, `L2`, `L3`, `R1`, `R2`, `R3`

### `Joystick`

```rust
pub struct Joystick {
    pub x: u8,  // 0-256 (left to right)
    pub y: u8,  // 0-256 (top to bottom)
}
```

### `Type`

Controller type enumeration:
- `DualShock` (PS1)
- `DualShock2` (PS2)

### `Error`

Error types for communication failures:
- `MissingAck` - Controller not responding
- `InvalidMode` - Unknown controller mode
- `InvalidHeaderValue` - Protocol header mismatch
- `InvalidResponseLength` - Unexpected response size
- `UnknownType` - Unknown controller type
- `UnknownJoystick` - Unknown joystick ID
- `WrongMode` - Operation not allowed in current mode

## Protocol Details

The PSX controller uses a synchronous serial protocol:

- **Clock frequency**: 25 kHz (40 µs period)
- **Data format**: LSB first, 8-bit bytes
- **Communication**: Half-duplex (data sent/received on clock edges)

### Pin Functions

| Pin | Direction | Description |
|-----|-----------|-------------|
| Data | Bidirectional | Controller → Host data |
| Command | Host → Controller | Host → Controller data |
| Clock | Host → Controller | Clock signal |
| Attention | Host → Controller | Chip select (active low) |
| Ack | Controller → Host | Acknowledge (active low) |

## Building

### Prerequisites

- Rust nightly toolchain (see `rust-toolchain.toml`)
- AVR toolchain (`avr-gcc`, `avr-libc`)

### Build

```bash
cargo build
```

### Examples

See the `examples/` directory for usage examples.

## Dependencies

- [`embedded-hal`](https://docs.rs/embedded-hal) - Hardware abstraction layer
- [`arduino-hal`](https://github.com/Rahix/avr-hal) - Arduino-specific HAL
- [`psx-bridge`](../psx-bridge) - Shared protocol types

## Limitations

- Currently AVR-specific (uses `arduino-hal`)
- Requires hardware floating-point support disabled (for size optimization)
- Timing-critical (uses direct port manipulation)

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
