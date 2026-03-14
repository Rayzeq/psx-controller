# psx-controller

A Rust-based ecosystem for interfacing PlayStation controllers (PS1/PS2) with Linux systems using Arduino as a bridge.

## Overview

This project enables you to use PlayStation controllers (DualShock/DualShock 2) as standard Linux gamepads with full force feedback support. It consists of several components:

- **psx-lib**: Low-level embedded library for communicating with PlayStation controllers
- **psx-bridge**: Core protocol definitions shared between embedded and host components
- **psx-bridge-arduino**: Arduino firmware that interfaces with the controller hardware
- **psx-bridge-linux**: Linux daemon that creates a virtual gamepad and handles force feedback

## Project Structure

```
psx-controller/
├── psx-lib/           # Embedded library for PSX controller communication
├── psx-bridge/        # Shared protocol definitions (types, events, commands)
├── psx-bridge-arduino/# Arduino Uno firmware
└── psx-bridge-linux/  # Linux userspace daemon
```

## How It Works

1. **Arduino Firmware** (`psx-bridge-arduino`) communicates with the PlayStation controller using the PSX serial protocol, reading button states, joystick positions, and controlling rumble motors.

2. **Communication** between Arduino and Linux happens over USB serial at 57600 baud using a binary protocol defined in `psx-bridge`.

3. **Linux Daemon** (`psx-bridge-linux`) reads serial data, creates a virtual evdev gamepad, and translates PSX inputs to standard Linux gamepad events with full force feedback support.

## Hardware Requirements

- Arduino Uno (or compatible ATmega328P board)
- PlayStation controller (DualShock or DualShock 2)
- PSX controller breakout board or wiring to connect the 9-pin connector

### Wiring (Arduino Uno)

| PSX Pin | Arduino Pin | Description |
|---------|-------------|-------------|
| Data    | D12         | Serial data |
| Command | D11         | Command line |
| Attention | D10       | Attention/CSelect |
| Clock   | D13         | Clock signal |
| Ack     | D9          | Acknowledge |
| VCC     | 5V          | Power |
| GND     | GND         | Ground |

```
       PSX Connector (male view)
    -------------------------------
    | o  o  o | o  o  o | o  o  o |
    \_____________________________/
      1  2  3   4  5  6   7  8  9
      
Pinout:
1. Data     -> D12
2. Command  -> D11
3. N/C      -> (7.6V-9V for motor power, optional)
4. GND      -> GND
5. VCC      -> 5V
6. Attention-> D10
7. Clock    -> D13
8. N/C      -> (unused)
9. Ack      -> D9
```

## Quick Start

### 1. Build and Flash Arduino Firmware

```bash
cd psx-bridge-arduino

# Build the firmware
cargo build

# Flash to Arduino (requires ravedude)
cargo run
```

**Prerequisites:**
- `avr-gcc`, `avr-libc`, `avrdude`
- [`ravedude`](https://crates.io/crates/ravedude)

See the [avr-hal README](https://github.com/Rahix/avr-hal#readme) for detailed setup instructions.

### 2. Run Linux Daemon

```bash
cd psx-bridge-linux

# Run the daemon (requires sudo for evdev access)
cargo run
```

The daemon will:
- Auto-detect the Arduino on USB serial ports
- Create a virtual gamepad device
- Print the device path (e.g., `/dev/input/eventX`)

### 3. Test the Controller

Use tools like `jstest`, `gamepadtool`, or any game that supports gamepads.

## Features

- ✅ DualShock and DualShock 2 support
- ✅ Full button input (all 16 buttons)
- ✅ Analog stick input (both joysticks)
- ✅ Force feedback (rumble) support
- ✅ Hot-plug detection (controller connect/disconnect)
- ✅ Virtual evdev gamepad on Linux

## Architecture

### Protocol

The Arduino and Linux daemon communicate via a binary serial protocol:

**Events (Arduino → Linux):**
- Controller plug/unplug notifications
- Button press/release events
- Joystick movement events
- Error reporting

**Commands (Linux → Arduino):**
- Enable/disable small rumble motor
- Set big rumble motor power

### psx-lib

The embedded library handles:
- PSX serial protocol timing (40µs clock period)
- Controller initialization and mode negotiation
- Analog/digital mode switching
- Rumble motor control
- Polling for input data

## Development

### Building

All components use Rust with Cargo:

```bash
# Build all components
cargo build --manifest-path psx-bridge/Cargo.toml
cargo build --manifest-path psx-lib/Cargo.toml
cargo build --manifest-path psx-bridge-arduino/Cargo.toml
cargo build --manifest-path psx-bridge-linux/Cargo.toml
```

### Toolchain

The Arduino components require a specific Rust nightly toolchain (see `rust-toolchain.toml`).

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](psx-bridge-arduino/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](psx-bridge-arduino/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contributing

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Acknowledgments

- [avr-hal](https://github.com/Rahix/avr-hal) - Arduino HAL for Rust
- [evdev](https://github.com/emberian/evdev) - Linux evdev bindings
- PlayStation controller protocol documentation from various community sources
