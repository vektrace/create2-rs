//! Sensor packet groups. Groups return multiple packets in a single request.

use super::{
    Angle, BumpsAndWheelDrops, Buttons, ChargingSourcesAvailable, DirtDetect, Distance, Error,
    LeftEncoderCounts, NumberOfStreamPackets, Result, RightEncoderCounts, SensorPacket,
    SensorResponse, Stasis, VirtualWall, Wall, WallSignal, WheelOvercurrents,
    battery::{BatteryCapacity, BatteryCharge, ChargingState, Current, Temperature, Voltage},
    cliff::{
        CliffFrontLeft, CliffFrontLeftSignal, CliffFrontRight, CliffFrontRightSignal, CliffLeft,
        CliffLeftSignal, CliffRight, CliffRightSignal,
    },
    infrared_character::{InfraredCharacterLeft, InfraredCharacterOmni, InfraredCharacterRight},
    light_bumper::{
        LightBumpCenterLeftSignal, LightBumpCenterRightSignal, LightBumpFrontLeftSignal,
        LightBumpFrontRightSignal, LightBumpLeftSignal, LightBumpRightSignal, LightBumper,
    },
    motor_current::{
        LeftMotorCurrent, MainBrushMotorCurrent, RightMotorCurrent, SideBrushMotorCurrent,
    },
    requested::{
        RequestedLeftVelocity, RequestedRadius, RequestedRightVelocity, RequestedVelocity,
    },
    song::{SongNumber, SongPlaying},
};
use crate::OperatingMode;

macro_rules! sensor_group {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident { $($(#[$field_attr:meta])* $vis:vis $field:ident: $ty:ty),+ $(,)? }
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            $(
                $(#[$field_attr])*
                $vis $field: $ty,
            )*
        }

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 0 $(+ <$ty>::DATA_BYTES)*;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                let offset = std::cell::Cell::new(0);

                Ok(Self {
                    $(
                        $field: {
                            let start = offset.get();
                            let end = start + <$ty>::DATA_BYTES;
                            offset.set(end);
                            <$ty>::decode(&data[start..end])?
                        },
                    )*
                })
            }
        }

        impl crate::sensor::private::Sealed for $name {}
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Unused<const N: usize>;

impl<const N: usize> Unused<N> {
    const DATA_BYTES: usize = N;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != N {
            return Err(Error::InvalidSensorData);
        }

        Ok(Unused)
    }
}

sensor_group!(
    /// Contains packets 7 - 26
    #[allow(missing_docs)]
    BasicSensors,
    BasicSensors {
        pub bumps_and_wheel_drops: BumpsAndWheelDrops,
        pub wall: Wall,
        pub cliff_left: CliffLeft,
        pub cliff_front_left: CliffFrontLeft,
        pub cliff_front_right: CliffFrontRight,
        pub cliff_right: CliffRight,
        pub virtual_wall: VirtualWall,
        pub wheel_overcurrents: WheelOvercurrents,
        pub dirt_detect: DirtDetect,
        unused_byte: Unused<1>,
        pub infrared_character_omni: InfraredCharacterOmni,
        pub buttons: Buttons,
        pub distance: Distance,
        pub angle: Angle,
        pub charging_state: ChargingState,
        pub voltage: Voltage,
        pub current: Current,
        pub temperature: Temperature,
        pub battery_charge: BatteryCharge,
        pub battery_capacity: BatteryCapacity,
    }
);

sensor_group!(
    /// Contains packets 7 - 16
    #[allow(missing_docs)]
    ObstacleDetection,
    ObstacleDetection {
        pub bumps_and_wheel_drops: BumpsAndWheelDrops,
        pub wall: Wall,
        pub cliff_left: CliffLeft,
        pub cliff_front_left: CliffFrontLeft,
        pub cliff_front_right: CliffFrontRight,
        pub cliff_right: CliffRight,
        pub virtual_wall: VirtualWall,
        pub wheel_overcurrents: WheelOvercurrents,
        pub dirt_detect: DirtDetect,
        unused_byte: Unused<1>,
    }
);

sensor_group!(
    /// Contains packets 17 - 20
    #[allow(missing_docs)]
    InfraredAndMotion,
    InfraredAndMotion {
        pub infrared_character_omni: InfraredCharacterOmni,
        pub buttons: Buttons,
        pub distance: Distance,
        pub angle: Angle,
    }
);

sensor_group!(
    /// Contains packets 21 - 26
    #[allow(missing_docs)]
    Battery,
    Battery {
        pub charging_state: ChargingState,
        pub voltage: Voltage,
        pub current: Current,
        pub temperature: Temperature,
        pub battery_charge: BatteryCharge,
        pub battery_capacity: BatteryCapacity,
    }
);

sensor_group!(
    /// Contains packets 27 - 34
    #[allow(missing_docs)]
    EnvironmentalSignals,
    EnvironmentalSignals {
        pub wall_signal: WallSignal,
        pub cliff_left_signal: CliffLeftSignal,
        pub cliff_front_left_signal: CliffFrontLeftSignal,
        pub cliff_front_right_signal: CliffFrontRightSignal,
        pub cliff_right_signal: CliffRightSignal,
        unused: Unused<3>,
        pub charging_sources_available: ChargingSourcesAvailable,
    }
);

sensor_group!(
    /// Contains packets 35 - 42
    #[allow(missing_docs)]
    RobotConfiguration,
    RobotConfiguration {
        pub mode: OperatingMode,
        pub song_number: SongNumber,
        pub song_playing: SongPlaying,
        pub number_of_stream_packets: NumberOfStreamPackets,
        pub requested_velocity: RequestedVelocity,
        pub requested_radius: RequestedRadius,
        pub requested_right_velocity: RequestedRightVelocity,
        pub requested_left_velocity: RequestedLeftVelocity,
    }
);

sensor_group!(
    /// Contains packets 7 - 42
    #[allow(missing_docs)]
    CoreSensors,
    CoreSensors {
        pub bumps_and_wheel_drops: BumpsAndWheelDrops,
        pub wall: Wall,
        pub cliff_left: CliffLeft,
        pub cliff_front_left: CliffFrontLeft,
        pub cliff_front_right: CliffFrontRight,
        pub cliff_right: CliffRight,
        pub virtual_wall: VirtualWall,
        pub wheel_overcurrents: WheelOvercurrents,
        pub dirt_detect: DirtDetect,
        unused_byte: Unused<1>,
        pub infrared_character_omni: InfraredCharacterOmni,
        pub buttons: Buttons,
        pub distance: Distance,
        pub angle: Angle,
        pub charging_state: ChargingState,
        pub voltage: Voltage,
        pub current: Current,
        pub temperature: Temperature,
        pub battery_charge: BatteryCharge,
        pub battery_capacity: BatteryCapacity,
        pub wall_signal: WallSignal,
        pub cliff_left_signal: CliffLeftSignal,
        pub cliff_front_left_signal: CliffFrontLeftSignal,
        pub cliff_front_right_signal: CliffFrontRightSignal,
        pub cliff_right_signal: CliffRightSignal,
        unused: Unused<3>,
        pub charging_sources_available: ChargingSourcesAvailable,
        pub mode: OperatingMode,
        pub song_number: SongNumber,
        pub song_playing: SongPlaying,
        pub number_of_stream_packets: NumberOfStreamPackets,
        pub requested_velocity: RequestedVelocity,
        pub requested_radius: RequestedRadius,
        pub requested_right_velocity: RequestedRightVelocity,
        pub requested_left_velocity: RequestedLeftVelocity,
    }
);

sensor_group!(
    /// Contains all packets
    #[allow(missing_docs)]
    AllSensors,
    AllSensors {
        pub bumps_and_wheel_drops: BumpsAndWheelDrops,
        pub wall: Wall,
        pub cliff_left: CliffLeft,
        pub cliff_front_left: CliffFrontLeft,
        pub cliff_front_right: CliffFrontRight,
        pub cliff_right: CliffRight,
        pub virtual_wall: VirtualWall,
        pub wheel_overcurrents: WheelOvercurrents,
        pub dirt_detect: DirtDetect,
        unused_byte: Unused<1>,
        pub infrared_character_omni: InfraredCharacterOmni,
        pub buttons: Buttons,
        pub distance: Distance,
        pub angle: Angle,
        pub charging_state: ChargingState,
        pub voltage: Voltage,
        pub current: Current,
        pub temperature: Temperature,
        pub battery_charge: BatteryCharge,
        pub battery_capacity:BatteryCapacity,
        pub wall_signal: WallSignal,
        pub cliff_left_signal: CliffLeftSignal,
        pub cliff_front_left_signal: CliffFrontLeftSignal,
        pub cliff_front_right_signal: CliffFrontRightSignal,
        pub cliff_right_signal: CliffRightSignal,
        unused: Unused<3>,
        pub charging_sources_available: ChargingSourcesAvailable,
        pub mode: OperatingMode,
        pub song_number: SongNumber,
        pub song_playing: SongPlaying,
        pub number_of_stream_packets: NumberOfStreamPackets,
        pub requested_velocity: RequestedVelocity,
        pub requested_radius: RequestedRadius,
        pub requested_right_velocity: RequestedRightVelocity,
        pub requested_left_velocity: RequestedLeftVelocity,
        pub left_encoder_counts: LeftEncoderCounts,
        pub right_encoder_counts: RightEncoderCounts,
        pub light_bumper: LightBumper,
        pub light_bump_left_signal: LightBumpLeftSignal,
        pub light_bump_front_left_signal: LightBumpFrontLeftSignal,
        pub light_bump_center_left_signal: LightBumpCenterLeftSignal,
        pub light_bump_center_right_signal: LightBumpCenterRightSignal,
        pub light_bump_front_right_signal: LightBumpFrontRightSignal,
        pub light_bump_right_signal: LightBumpRightSignal,
        pub infrared_character_left: InfraredCharacterLeft,
        pub infrared_character_right: InfraredCharacterRight,
        pub left_motor_current: LeftMotorCurrent,
        pub right_motor_current: RightMotorCurrent,
        pub main_brush_motor_current: MainBrushMotorCurrent,
        pub side_brush_motor_current: SideBrushMotorCurrent,
        pub stasis: Stasis,
    }
);

sensor_group!(
    /// Contains packets 43 - 58
    #[allow(missing_docs)]
    OdometryAndLightBumper,
    OdometryAndLightBumper {
        pub left_encoder_counts: LeftEncoderCounts,
        pub right_encoder_counts: RightEncoderCounts,
        pub light_bumper: LightBumper,
        pub light_bump_left_signal: LightBumpLeftSignal,
        pub light_bump_front_left_signal: LightBumpFrontLeftSignal,
        pub light_bump_center_left_signal: LightBumpCenterLeftSignal,
        pub light_bump_center_right_signal: LightBumpCenterRightSignal,
        pub light_bump_front_right_signal: LightBumpFrontRightSignal,
        pub light_bump_right_signal: LightBumpRightSignal,
        pub infrared_character_left: InfraredCharacterLeft,
        pub infrared_character_right: InfraredCharacterRight,
        pub left_motor_current: LeftMotorCurrent,
        pub right_motor_current: RightMotorCurrent,
        pub main_brush_motor_current: MainBrushMotorCurrent,
        pub side_brush_motor_current: SideBrushMotorCurrent,
        pub stasis: Stasis,
    }
);

sensor_group!(
    /// Contains packets 46 - 51
    #[allow(missing_docs)]
    LightBumperSignals,
    LightBumperSignals {
        pub left_signal: LightBumpLeftSignal,
        pub front_left_signal: LightBumpFrontLeftSignal,
        pub center_left_signal: LightBumpCenterLeftSignal,
        pub center_right_signal: LightBumpCenterRightSignal,
        pub front_right_signal: LightBumpFrontRightSignal,
        pub right_signal: LightBumpRightSignal,
    }
);

sensor_group!(
    /// Contains packets 54 - 58
    #[allow(missing_docs)]
    MotorDiagnostics,
    MotorDiagnostics {
        pub left_motor_current: LeftMotorCurrent,
        pub right_motor_current: RightMotorCurrent,
        pub main_brush_motor_current: MainBrushMotorCurrent,
        pub side_brush_motor_current: SideBrushMotorCurrent,
        pub stasis: Stasis,
    }
);
