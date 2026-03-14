# psx-bridge-arduino

Arduino Uno firmware for bridging PlayStation controllers to Linux via USB serial.

## Overview

This crate provides the embedded firmware that runs on an Arduino Uno. It interfaces with PlayStation controllers (DualShock/DualShock 2) using the PSX serial protocol and communicates with a Linux host over USB serial.

The firmware:
- Initializes and polls the PlayStation controller
- Detects controller connection/disconnection
- Sends button and joystick events to the host
- Receives and applies force feedback commands

## Hardware Requirements

- Arduino Uno (or compatible ATmega328P board)
- PlayStation controller (DualShock or DualShock 2)
- Wiring for PSX controller connection

### Pin Connections

| PSX Pin | Arduino Pin | Description |
|---------|-------------|-------------|
| Data    | D12         | Serial data input |
| Command | D11         | Command output |
| Attention | D10       | Attention/CSelect output |
| Clock   | D13         | Clock output |
| Ack     | D9          | Acknowledge input |
| VCC     | 5V          | Power |
| GND     | GND         | Ground |

## Installation

### Prerequisites

Install the AVR toolchain as described in the [avr-hal README](https://github.com/Rahix/avr-hal#readme):

- `avr-gcc`
- `avr-libc`
- `avrdude`
- [`ravedude`](https://crates.io/crates/ravedude)

### Build

```bash
cargo build
```

### Flash

```bash
cargo run
```

This will compile the firmware and flash it to a connected Arduino Uno. `ravedude` will also open a serial console session for debugging output.

If `ravedude` fails to detect your board, see its [documentation](https://crates.io/crates/ravedude).

## Usage

Once flashed, the Arduino will:

1. Wait for a PlayStation controller to be connected
2. Automatically detect and initialize the controller
3. Send events over serial at 57600 baud:
   - Controller plug/unplug notifications
   - Button press/release events
   - Joystick position changes
4. Receive force feedback commands from the host

### Serial Protocol

The firmware communicates using a binary protocol defined in the `psx-bridge` crate. See the main README for protocol details.

## Development

### Debugging

The firmware outputs debug information over the serial console. When flashing with `cargo run`, `ravedude` automatically opens a console session.

### Dependencies

- [`psx-lib`](../psx-lib) - Low-level PSX controller communication
- [`psx-bridge`](../psx-bridge) - Shared protocol definitions
- [`arduino-hal`](https://github.com/Rahix/avr-hal) - Arduino hardware abstraction
- [`embedded-hal`](https://docs.rs/embedded-hal) - Embedded HAL traits

### Build Profiles

The project is configured for minimal binary size:

- **Development**: Optimized for size (`opt-level = "s"`), with debug info
- **Release**: Maximum size optimization with single codegen unit

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
