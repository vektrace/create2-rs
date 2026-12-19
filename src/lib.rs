#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

macro_rules! u8_enum {
    (
        $(#[$attr:meta])*
        $name:ident { $($(#[$variant_attr:meta])* $variant:ident = $discriminant:literal),+ $(,)? }
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum $name {
            $(
                $(#[$variant_attr])*
                $variant = $discriminant,
            )*
        }

        impl TryFrom<u8> for $name {
            type Error = ();

            fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
                match value {
                    $(
                        $discriminant => Ok(Self::$variant),
                    )*
                    _ => Err(()),
                }
            }
        }
    };
}

mod button;
mod clean;
mod dock;
mod drive;
mod error;
mod led;
mod mode;
mod motor;
mod opcode;
mod schedule;
pub mod sensor;
mod serial;
mod song;

pub use button::Button;
pub use drive::Radius;
pub use error::{Error, Result};
pub use led::SevenSegmentDisplay;
pub use mode::OperatingMode;
pub use motor::{MainBrushDirection, SideBrushDirection};
pub use opcode::Opcode;
pub use schedule::{Day, Schedule, ScheduleIter, Time, WeeklyTime};
pub use serial::BaudRate;
pub use song::{Note, NoteDuration, NoteName, SongBank};
use std::{
    io::{Read, Write},
    time,
};

/// iRobot Create 2 interface.
///
/// Commands can be sent in any operating mode. A command may be ignored by the robot if the current
/// operating mode does not support it. See the respective command documentation for details on
/// which operating modes are supported by each command.
pub struct Create<T: Write + Read> {
    port: T,
    last_sensor_request: Option<time::Instant>,
}

impl<T: Write + Read> Create<T> {
    /// Wraps a port as a Create 2 interface.
    pub fn new(port: T) -> Self {
        Self {
            port,
            last_sensor_request: None,
        }
    }

    /// Returns a reference to the port commands are sent through.
    pub fn port(&self) -> &T {
        &self.port
    }

    /// Returns a mutable reference to the port commands are sent through.
    pub fn port_mut(&mut self) -> &mut T {
        &mut self.port
    }

    /// Sends raw data bytes to the port.
    pub fn send_raw(&mut self, data: &[u8]) -> Result<()> {
        Ok(self.port.write_all(data).and_then(|()| self.port.flush())?)
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<()> {
        Ok(self.port.read_exact(buf)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn send() {
        let mut create = Create::new(Cursor::new(Vec::new()));

        create.send_raw(&[1]).expect("Sending should not fail");

        assert_eq!(create.port().get_ref(), &[1]);
    }
}
