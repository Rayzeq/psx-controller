use anyhow::bail;
use psx_bridge::{Buttons, Command, EnumExt, Event, Joystick, JoystickId, Type};
use std::borrow::Cow;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub trait Read {
    async fn read(stream: &mut (impl AsyncRead + Unpin + Send)) -> anyhow::Result<Self>
    where
        Self: Sized;
}

pub trait Write<T> {
    async fn write(&mut self, value: T) -> anyhow::Result<()>;
}

impl Read for String {
    async fn read(stream: &mut (impl AsyncRead + Unpin + Send)) -> anyhow::Result<Self>
    where
        Self: Sized,
    {
        let length = usize::try_from(stream.read_u64_le().await?)?;
        let mut buffer = vec![0; length];
        stream.read_exact(&mut buffer).await?;
        Ok(Self::from_utf8(buffer)?)
    }
}

impl<'a> Read for Event<'a> {
    async fn read(stream: &mut (impl AsyncRead + Unpin + Send)) -> anyhow::Result<Self>
    where
        Self: Sized,
    {
        let discrim = stream.read_u8().await?;
        Ok(match discrim {
            0x01 => Event::Error {
                message: Cow::Owned(String::read(stream).await?),
                fatal: stream.read_u8().await? != 0,
            },
            0x02 => Event::ControllerPlugged(Type::try_from(stream.read_u8().await?)?),
            0x03 => Event::ControllerUnplugged,
            0x04 => Event::ButtonsPressed(Buttons::from_bits_retain(stream.read_u16_le().await?)),
            0x05 => Event::ButtonsReleased(Buttons::from_bits_retain(stream.read_u16_le().await?)),
            0x06 => Self::JoystickMoved(
                JoystickId::try_from(stream.read_u8().await?)?,
                Joystick {
                    x: stream.read_u8().await?,
                    y: stream.read_u8().await?,
                },
            ),
            value => bail!("Invalid message discriminant: {value}"),
        })
    }
}

impl<'a, T> Write<&'a Command> for T
where
    T: AsyncWrite + Unpin + Send,
{
    async fn write(&mut self, value: &'a Command) -> anyhow::Result<()> {
        self.write_u8(value.discriminant()).await?;
        match value {
            Command::SetSmallMotorEnabled(enabled) => self.write_u8(*enabled as u8).await?,
            Command::SetBigMotorPower(power) => self.write_u8(*power).await?,
        }

        Ok(())
    }
}

impl<T> Write<Command> for T
where
    T: for<'a> Write<&'a Command>,
{
    async fn write(&mut self, value: Command) -> anyhow::Result<()> {
        self.write(&value).await
    }
}
