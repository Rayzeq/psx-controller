use anyhow::bail;
use async_stream::stream;
use evdev::{
    uinput::{VirtualDeviceBuilder, VirtualEventStream},
    AbsInfo, AbsoluteAxisCode, AbsoluteAxisEvent, AttributeSet, BusType, EventSummary,
    FFEffectCode, FFEffectData, FFEffectKind, FFStatusCode, InputEvent, InputId, KeyCode, KeyEvent,
    UInputCode, UinputAbsSetup,
};
use futures::{Stream, StreamExt};
use link::{Read, Write};
use psx_bridge::{Buttons, Command, Event as SerialEvent, JoystickId};
use std::time::Duration;
use tokio::{
    io::{self, ReadHalf},
    pin, select,
    time::sleep,
};
use tokio_serial::{SerialPortBuilderExt, SerialPortType, SerialStream};

mod link;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let stick_infos = AbsInfo::new(127, 0, 256, 0, 0, 0);
    let mut device = VirtualDeviceBuilder::new()?
        .input_id(InputId::new(BusType::BUS_USB, 0x1234, 0x5678, 1))
        .name("psx-controller")
        .with_keys(&AttributeSet::from_iter([
            KeyCode::BTN_DPAD_UP,
            KeyCode::BTN_DPAD_RIGHT,
            KeyCode::BTN_DPAD_DOWN,
            KeyCode::BTN_DPAD_LEFT,
            KeyCode::BTN_NORTH,
            KeyCode::BTN_EAST,
            KeyCode::BTN_SOUTH,
            KeyCode::BTN_WEST,
            KeyCode::BTN_START,
            KeyCode::BTN_SELECT,
            KeyCode::BTN_TL,
            KeyCode::BTN_TL2,
            KeyCode::BTN_TR,
            KeyCode::BTN_TR2,
            KeyCode::BTN_THUMBL,
            KeyCode::BTN_THUMBR,
        ]))?
        .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_X, stick_infos))?
        .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_Y, stick_infos))?
        .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_RX, stick_infos))?
        .with_absolute_axis(&UinputAbsSetup::new(AbsoluteAxisCode::ABS_RY, stick_infos))?
        .with_ff(&AttributeSet::from_iter([FFEffectCode::FF_RUMBLE]))?
        // allow 2 effects at most
        // see: https://github.com/torvalds/linux/blob/master/include/uapi/linux/uinput.h#L86
        .with_ff_effects_max(2)
        .build()?;

    for path in device.enumerate_dev_nodes_blocking()? {
        let path = path?;
        println!("Available as {}", path.display());
    }
    let mut device = device.into_event_stream()?;

    loop {
        let available_ports = tokio_serial::available_ports()?;
        println!(
            "All candidates: {}",
            available_ports
                .iter()
                .map(|p| format!("{} ({:?})", p.port_name, p.port_type))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let available_ports: Vec<_> = available_ports
            .into_iter()
            .filter(|p| matches!(p.port_type, SerialPortType::UsbPort(_)))
            .collect();
        println!(
            "Candidates: {}",
            available_ports
                .iter()
                .map(|p| format!("{} ({:?})", p.port_name, p.port_type))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let [port_info, ..] = &*available_ports else {
            println!("No serial port found. Retrying in 5 seconds...");
            sleep(Duration::from_secs(5)).await;
            continue;
        };
        println!("Controller connected on {}", port_info.port_name);
        let port = tokio_serial::new(&port_info.port_name, 57600).open_native_async()?;
        // this returns when the arduino is disconnected, or when it panics
        handle_controller(port, &mut device).await?;
    }
}

#[derive(Debug)]
enum Event {
    Serial(anyhow::Result<SerialEvent<'static>>),
    UInput(InputEvent),
}

async fn handle_controller(
    serial: SerialStream,
    uinput_stream: &mut VirtualEventStream,
) -> anyhow::Result<()> {
    const FF_EFFECT_STOPPED: i32 = FFStatusCode::FF_STATUS_STOPPED.0 as i32;
    const FF_EFFECT_PLAYING: i32 = FFStatusCode::FF_STATUS_PLAYING.0 as i32;

    let (serial_reader, mut serial_writer) = tokio::io::split(serial);

    // SerialEvent::read is not cancel-safe, which is why we make it into a stream
    // (the stream is used by reference, which means that the underlying futures are never cancelled)
    let serial_stream = serial_event_stream(serial_reader);
    pin!(serial_stream);

    let mut ff_effects = [None; 2];

    loop {
        let event = select! {
            event = serial_stream.next() => Event::Serial(event.unwrap()),
            event = uinput_stream.next() => Event::UInput(event.unwrap()?)
        };

        match event {
            Event::Serial(event) => {
                let event = match event {
                    Ok(x) => x,
                    Err(e) => {
                        if e.downcast_ref::<io::Error>()
                            .map_or(false, |e| e.kind() == io::ErrorKind::UnexpectedEof)
                        {
                            // arduino was unplugged
                            return Ok(());
                        } else {
                            return Err(e);
                        }
                    }
                };

                match event {
                    SerialEvent::Error { message, fatal } => {
                        if fatal {
                            bail!("Arduino panicked:\n{message}");
                        } else {
                            println!("Error from Arduino:\n{message}");
                        }
                    }
                    SerialEvent::ControllerPlugged(r#type) => {
                        println!("Controller plugged: {type:?}");
                    }
                    SerialEvent::ControllerUnplugged => {
                        println!("Controller unplugged");
                    }
                    SerialEvent::ButtonsPressed(buttons) => {
                        let events: Vec<_> = buttons
                            .into_iter()
                            .map(|button| *KeyEvent::new(button_to_keycode(button), 1))
                            .collect();
                        uinput_stream.device_mut().emit(&events).unwrap();
                    }
                    SerialEvent::ButtonsReleased(buttons) => {
                        let events: Vec<_> = buttons
                            .into_iter()
                            .map(|button| *KeyEvent::new(button_to_keycode(button), 0))
                            .collect();
                        uinput_stream.device_mut().emit(&events).unwrap();
                    }
                    SerialEvent::JoystickMoved(id, position) => {
                        let (x, y) = joystick_to_axiscodes(id);
                        uinput_stream
                            .device_mut()
                            .emit(&[
                                *AbsoluteAxisEvent::new(x, position.x as i32),
                                *AbsoluteAxisEvent::new(y, position.y as i32),
                            ])
                            .unwrap();
                    }
                }
            }
            Event::UInput(event) => match event.destructure() {
                EventSummary::UInput(event, UInputCode::UI_FF_UPLOAD, ..) => {
                    let mut event = uinput_stream.device_mut().process_ff_upload(event)?;

                    let id = if ff_effects[0].is_none() {
                        0u8
                    } else if ff_effects[1].is_none() {
                        1
                    } else {
                        2
                    };

                    if id == 2 || !matches!(event.effect().kind, FFEffectKind::Rumble { .. }) {
                        // we only accept 2 effects at the same time
                        event.set_retval(-1);
                    } else {
                        event.set_effect_id(id as i16);
                        event.set_retval(0);
                        ff_effects[id as usize] = Some(event.effect());
                    }
                }
                EventSummary::UInput(event, UInputCode::UI_FF_ERASE, ..) => {
                    let event = uinput_stream.device_mut().process_ff_erase(event)?;
                    ff_effects[event.effect_id() as usize] = None;
                }
                EventSummary::ForceFeedback(.., effect_id, FF_EFFECT_PLAYING) => {
                    if effect_id.0 >= 2 {
                        continue;
                    }
                    match ff_effects[effect_id.0 as usize] {
                        Some(FFEffectData {
                            direction,
                            trigger,
                            replay,
                            kind:
                                FFEffectKind::Rumble {
                                    strong_magnitude,
                                    weak_magnitude,
                                },
                        }) => {
                            if weak_magnitude != 0 {
                                serial_writer
                                    .write(Command::SetSmallMotorEnabled(true))
                                    .await
                                    .unwrap();
                            }
                            // for some reason, not putting a delay here will reset the arduino
                            sleep(Duration::from_millis(100)).await;
                            if strong_magnitude != 0 {
                                serial_writer
                                    .write(Command::SetBigMotorPower(
                                        (strong_magnitude / 257) as u8,
                                    ))
                                    .await
                                    .unwrap();
                            }
                        }
                        Some(_) => unreachable!(),
                        None => (),
                    }
                }
                EventSummary::ForceFeedback(.., effect_id, FF_EFFECT_STOPPED) => {
                    if effect_id.0 >= 2 {
                        continue;
                    }
                    match ff_effects[effect_id.0 as usize] {
                        Some(FFEffectData {
                            direction,
                            trigger,
                            replay,
                            kind:
                                FFEffectKind::Rumble {
                                    strong_magnitude,
                                    weak_magnitude,
                                },
                        }) => {
                            if weak_magnitude != 0 {
                                serial_writer
                                    .write(Command::SetSmallMotorEnabled(false))
                                    .await
                                    .unwrap();
                            }
                            // see above
                            sleep(Duration::from_millis(100)).await;
                            if strong_magnitude != 0 {
                                serial_writer
                                    .write(Command::SetBigMotorPower(0))
                                    .await
                                    .unwrap();
                            }
                        }
                        Some(_) => unreachable!(),
                        None => (),
                    }
                }
                _ => unreachable!(),
            },
        }
    }
}

fn serial_event_stream(
    mut serial: ReadHalf<SerialStream>,
) -> impl Stream<Item = anyhow::Result<SerialEvent<'static>>> {
    stream! {
        loop {
            yield SerialEvent::read(&mut serial).await;
        }
    }
}

fn button_to_keycode(button: Buttons) -> KeyCode {
    match button {
        Buttons::UP => KeyCode::BTN_DPAD_UP,
        Buttons::RIGHT => KeyCode::BTN_DPAD_RIGHT,
        Buttons::DOWN => KeyCode::BTN_DPAD_DOWN,
        Buttons::LEFT => KeyCode::BTN_DPAD_LEFT,
        // Note: triangle and square are swapped on gamepadtool, but not on https://gamepadtest.com/
        Buttons::TRIANGLE => KeyCode::BTN_NORTH,
        Buttons::CIRCLE => KeyCode::BTN_EAST,
        Buttons::CROSS => KeyCode::BTN_SOUTH,
        Buttons::SQUARE => KeyCode::BTN_WEST,
        Buttons::START => KeyCode::BTN_START,
        Buttons::SELECT => KeyCode::BTN_SELECT,
        Buttons::L1 => KeyCode::BTN_TL,
        Buttons::L2 => KeyCode::BTN_TL2,
        Buttons::R1 => KeyCode::BTN_TR,
        Buttons::R2 => KeyCode::BTN_TR2,
        Buttons::L3 => KeyCode::BTN_THUMBL,
        Buttons::R3 => KeyCode::BTN_THUMBR,
        _ => unreachable!(),
    }
}

const fn joystick_to_axiscodes(joystick: JoystickId) -> (AbsoluteAxisCode, AbsoluteAxisCode) {
    match joystick {
        JoystickId::Left => (AbsoluteAxisCode::ABS_X, AbsoluteAxisCode::ABS_Y),
        JoystickId::Right => (AbsoluteAxisCode::ABS_RX, AbsoluteAxisCode::ABS_RY),
    }
}
