//! Decoded sensor data types.

macro_rules! sensor {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub bool);

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                Ok($name((data[0] & 1) != 0))
            }
        }

        impl crate::sensor::private::Sealed for $name {}
    };

    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident, $ty:ty
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub $ty);

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = std::mem::size_of::<$ty>();

            fn decode(data: &[u8]) -> Result<Self> {
                Ok($name(<$ty>::from_be_bytes(data.try_into().map_err(|_| Error::InvalidSensorData)?)))
            }
        }

        impl crate::sensor::private::Sealed for $name {}
    };

    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident { $($(#[$field_attr:meta])* $field:ident: $bit_index:literal),+ $(,)? }
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            $(
                $(#[$field_attr])*
                pub $field: bool,
            )*
        }

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                let byte = data[0];

                Ok($name {
                    $(
                        $field: (byte & (1 << $bit_index)) != 0,
                    )*
                })
            }
        }

        impl crate::sensor::private::Sealed for $name {}
    };

    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident { $($(#[$variant_attr:meta])* $variant:ident = $discriminant:literal),+ $(,)? }
    ) => {
        u8_enum!(
            $(#[$attr])*
            $name {
                $(
                    $(#[$variant_attr])*
                    $variant = $discriminant,
                )*
            }
        );

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                Self::try_from(data[0]).map_err(|_| Error::InvalidSensorData)
            }
        }

        impl crate::sensor::private::Sealed for $name {}
    };
}

macro_rules! sensor_data {
    {
        $($name:ident),+ $(,)?
    } => {
        /// A decoded response for any sensor packet.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum SensorData {
            $(
                #[doc = concat!("See [`", stringify!($name), "`].")]
                $name($name),
            )*
        }

        impl SensorData {
            /// Get the corresponding sensor packet.
            pub fn packet(&self) -> SensorPacket {
                match self {
                    $(SensorData::$name(_) => <$name>::PACKET,)*
                }
            }
        }

        $(
            impl From<$name> for SensorData {
                fn from(value: $name) -> Self {
                    Self::$name(value)
                }
            }

            impl TryFrom<SensorData> for $name {
                type Error = SensorData;

                fn try_from(value: SensorData) -> std::result::Result<Self, Self::Error> {
                    match value {
                        SensorData::$name(value) => Ok(value),
                        other => Err(other),
                    }
                }
            }
        )*
    };
}

pub mod battery;
pub mod cliff;
pub mod group;
pub mod infrared_character;
pub mod light_bumper;
pub mod motor_current;
pub mod requested;
pub mod song;

use battery::*;
use cliff::*;
use group::*;
use infrared_character::*;
use light_bumper::*;
use motor_current::*;
use requested::*;
use song::*;

use super::{Error, SensorPacket, SensorResponse};
use crate::{OperatingMode, Result};

sensor!(
    /// The state of the bumper and wheel drop sensors.
    #[allow(missing_docs)]
    BumpsAndWheelDrops,
    BumpsAndWheelDrops {
        wheel_drop_left: 3,
        wheel_drop_right: 2,
        bump_left: 1,
        bump_right: 0,
    }
);

sensor!(
    /// The state of the wall sensor.
    Wall,
    Wall
);

sensor!(
    /// The state of the virtual wall detector.
    VirtualWall,
    VirtualWall
);

sensor!(
    /// The state of the four wheel overcurrent sensors.
    ///
    /// There is no overcurrent sensor for the vacuum.
    #[allow(missing_docs)]
    WheelOvercurrents,
    WheelOvercurrents {
        left_wheel: 4,
        right_wheel: 3,
        main_brush: 2,
        side_brush: 0,
    }
);

sensor!(
    /// The level of the dirt detect sensor.
    DirtDetect,
    DirtDetect,
    u8
);

sensor!(
    /// The state of the buttons.
    ///
    /// Buttons which don't exist on some models will always return false on those models.
    #[allow(missing_docs)]
    Buttons,
    Buttons {
        clock: 7,
        schedule: 6,
        day: 5,
        hour: 4,
        minute: 3,
        dock: 2,
        spot: 1,
        clean: 0,
    }
);

sensor!(
    /// The distance the robot has travelled in millimeters since it was last requested.
    ///
    /// This is the same as the sum of distance travelled by both wheels divided by two.
    ///
    /// The value is capped at its minimum or maximum if it is not polled frequently enough.
    Distance,
    Distance,
    i16
);

sensor!(
    /// The angle in degrees the robot has turned since it was last requested.
    ///
    /// Counter-clockwise angles are positive, clockwise angles are negative.
    ///
    /// The value is capped at its minimum or maximum if it is not polled frequently enough.
    Angle,
    Angle,
    i16
);

sensor!(
    /// The strength of the wall signal.
    WallSignal,
    WallSignal,
    u16
);

sensor!(
    /// The robot's connection to the Home Base and Internal Charger.
    #[allow(missing_docs)]
    ChargingSourcesAvailable,
    ChargingSourcesAvailable {
        home_base: 1,
        internal_charger: 0,
    }
);

impl SensorResponse for OperatingMode {
    const PACKET: SensorPacket = SensorPacket::OIMode;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        match data[0] {
            0 => Ok(OperatingMode::Off),
            1 => Ok(OperatingMode::Passive),
            2 => Ok(OperatingMode::Safe),
            3 => Ok(OperatingMode::Full),
            _ => Err(Error::InvalidSensorData),
        }
    }
}

impl super::private::Sealed for OperatingMode {}

sensor!(
    /// The number of data stream packets.
    NumberOfStreamPackets,
    NumberOfStreamPackets,
    u8
);

sensor!(
    /// The cumulative number of raw left encoder counts.
    LeftEncoderCounts,
    LeftEncoderCounts,
    u16
);

sensor!(
    /// The cumulative number of raw right encoder counts.
    RightEncoderCounts,
    RightEncoderCounts,
    u16
);

sensor!(
    /// Whether the robot is making forward progress or not.
    ///
    /// Only true if the robot is driving forward, false when the robot is turning, driving backward
    /// or not driving at all.
    Stasis,
    Stasis
);

sensor_data! {
    BumpsAndWheelDrops,
    Wall,
    CliffLeft,
    CliffFrontLeft,
    CliffFrontRight,
    CliffRight,
    VirtualWall,
    WheelOvercurrents,
    DirtDetect,
    InfraredCharacterOmni,
    Buttons,
    Distance,
    Angle,
    ChargingState,
    Voltage,
    Current,
    Temperature,
    BatteryCharge,
    BatteryCapacity,
    WallSignal,
    CliffLeftSignal,
    CliffFrontLeftSignal,
    CliffFrontRightSignal,
    CliffRightSignal,
    ChargingSourcesAvailable,
    OperatingMode,
    SongNumber,
    SongPlaying,
    NumberOfStreamPackets,
    RequestedVelocity,
    RequestedRadius,
    RequestedRightVelocity,
    RequestedLeftVelocity,
    LeftEncoderCounts,
    RightEncoderCounts,
    LightBumper,
    LightBumpLeftSignal,
    LightBumpFrontLeftSignal,
    LightBumpCenterLeftSignal,
    LightBumpCenterRightSignal,
    LightBumpFrontRightSignal,
    LightBumpRightSignal,
    InfraredCharacterLeft,
    InfraredCharacterRight,
    LeftMotorCurrent,
    RightMotorCurrent,
    MainBrushMotorCurrent,
    SideBrushMotorCurrent,
    Stasis,
    BasicSensors,
    ObstacleDetection,
    InfraredAndMotion,
    Battery,
    EnvironmentalSignals,
    RobotConfiguration,
    CoreSensors,
    AllSensors,
    OdometryAndLightBumper,
    LightBumperSignals,
    MotorDiagnostics,
}
