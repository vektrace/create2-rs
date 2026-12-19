use crate::common::MockPort;
use create2::{
    Create, Error, Opcode, OperatingMode,
    sensor::{
        SensorPacket, SensorRequest,
        data::{
            Angle, BumpsAndWheelDrops, Buttons, ChargingSourcesAvailable, DirtDetect, Distance,
            LeftEncoderCounts, NumberOfStreamPackets, RightEncoderCounts, Stasis, VirtualWall,
            WallSignal, WheelOvercurrents,
            battery::{
                BatteryCapacity, BatteryCharge, ChargingState, Current, Temperature, Voltage,
            },
            cliff::{
                CliffFrontLeftSignal, CliffFrontRightSignal, CliffLeft, CliffLeftSignal,
                CliffRightSignal,
            },
            group::AllSensors,
            infrared_character::{
                InfraredCharacter, InfraredCharacterLeft, InfraredCharacterOmni,
                InfraredCharacterRight,
            },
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
        },
    },
};

#[test]
fn sensor_timeout() {
    let mut port = MockPort::default();
    port.from_robot = vec![10];
    let mut create = Create::new(port);

    assert!(create.get_sensor::<BumpsAndWheelDrops>().is_ok());
    assert!(create.get_sensor::<BumpsAndWheelDrops>().is_err());
}

#[test]
fn get_sensor() {
    let mut port = MockPort::default();
    port.from_robot = vec![
        10, 0, 1, 0, 0, 0, 1, 0, 173, 0, 137, 1, // 7 - 18
        253, 228, 0, 128, // 19 - 20
        0, 53, 52, 248, 198, 31, 9, 106, 15, 160, // 21 - 26
        1, 116, 11, 84, 1, 224, 1, 249, 2, 98, // 27 - 31
        0, 0, 0, 0, // 32 - 34
        3, 2, 1, 10, // 35 - 38
        0, 250, 19, 136, 1, 9, 0, 235, // 39 - 42
        7, 50, 6, 230, 3, // 43 - 45
        4, 176, 2, 128, 0, 0, 0, 0, 0, 0, 0, 0, // 46 - 51
        143, 244, // 52 - 53
        1, 154, 1, 129, 4, 196, 0, 175, 1, // 54 - 58
    ];
    let mut create = Create::new(port);

    let sensor_data: AllSensors = create.get_sensor().unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::Sensors as u8, SensorPacket::AllSensors as u8]
    );
    assert_eq!(
        sensor_data.bumps_and_wheel_drops,
        BumpsAndWheelDrops {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
    assert_eq!(sensor_data.cliff_left, CliffLeft(true));
    assert_eq!(sensor_data.virtual_wall, VirtualWall(true));
    assert_eq!(
        sensor_data.wheel_overcurrents,
        WheelOvercurrents {
            left_wheel: false,
            right_wheel: false,
            main_brush: false,
            side_brush: false
        }
    );
    assert!(
        !sensor_data.wall.0
            && !sensor_data.cliff_front_left.0
            && !sensor_data.cliff_front_right.0
            && !sensor_data.cliff_right.0
    );
    assert_eq!(sensor_data.dirt_detect, DirtDetect(173));
    assert_eq!(
        sensor_data.infrared_character_omni,
        InfraredCharacterOmni(InfraredCharacter::Stop0)
    );
    assert_eq!(
        sensor_data.infrared_character_left,
        InfraredCharacterLeft(InfraredCharacter::SeekDock)
    );
    assert_eq!(
        sensor_data.infrared_character_right,
        InfraredCharacterRight(InfraredCharacter::GreenBuoy)
    );
    assert_eq!(
        sensor_data.buttons,
        Buttons {
            clock: false,
            schedule: false,
            day: false,
            hour: false,
            minute: false,
            dock: false,
            spot: false,
            clean: true
        }
    );
    assert_eq!(sensor_data.distance, Distance(-540));
    assert_eq!(sensor_data.angle, Angle(128));
    assert_eq!(sensor_data.charging_state, ChargingState::NotCharging);
    assert_eq!(
        sensor_data.charging_sources_available,
        ChargingSourcesAvailable {
            home_base: false,
            internal_charger: false
        }
    );
    assert_eq!(sensor_data.voltage, Voltage(13620));
    assert_eq!(sensor_data.current, Current(-1850));
    assert_eq!(sensor_data.temperature, Temperature(31));
    assert_eq!(sensor_data.battery_charge, BatteryCharge(2410));
    assert_eq!(sensor_data.battery_capacity, BatteryCapacity(4000));
    assert_eq!(sensor_data.wall_signal, WallSignal(372));
    assert_eq!(sensor_data.cliff_left_signal, CliffLeftSignal(2900));
    assert_eq!(
        sensor_data.cliff_front_left_signal,
        CliffFrontLeftSignal(480)
    );
    assert_eq!(
        sensor_data.cliff_front_right_signal,
        CliffFrontRightSignal(505)
    );
    assert_eq!(sensor_data.cliff_right_signal, CliffRightSignal(610));
    assert_eq!(sensor_data.mode, OperatingMode::Full);
    assert_eq!(sensor_data.song_number, SongNumber(2));
    assert_eq!(sensor_data.song_playing, SongPlaying(true));
    assert_eq!(
        sensor_data.number_of_stream_packets,
        NumberOfStreamPackets(10)
    );
    assert_eq!(sensor_data.requested_velocity, RequestedVelocity(250));
    assert_eq!(sensor_data.requested_radius, RequestedRadius(5000));
    assert_eq!(
        sensor_data.requested_right_velocity,
        RequestedRightVelocity(265)
    );
    assert_eq!(
        sensor_data.requested_left_velocity,
        RequestedLeftVelocity(235)
    );
    assert_eq!(sensor_data.left_encoder_counts, LeftEncoderCounts(1842));
    assert_eq!(sensor_data.right_encoder_counts, RightEncoderCounts(1766));
    assert_eq!(
        sensor_data.light_bumper,
        LightBumper {
            right: false,
            front_right: false,
            center_right: false,
            center_left: false,
            front_left: true,
            left: true
        }
    );
    assert_eq!(
        sensor_data.light_bump_left_signal,
        LightBumpLeftSignal(1200)
    );
    assert_eq!(
        sensor_data.light_bump_front_left_signal,
        LightBumpFrontLeftSignal(640)
    );
    assert!(
        sensor_data.light_bump_center_left_signal == LightBumpCenterLeftSignal(0)
            && sensor_data.light_bump_center_right_signal == LightBumpCenterRightSignal(0)
            && sensor_data.light_bump_front_right_signal == LightBumpFrontRightSignal(0)
            && sensor_data.light_bump_right_signal == LightBumpRightSignal(0)
    );
    assert_eq!(sensor_data.left_motor_current, LeftMotorCurrent(410));
    assert_eq!(sensor_data.right_motor_current, RightMotorCurrent(385));
    assert_eq!(
        sensor_data.main_brush_motor_current,
        MainBrushMotorCurrent(1220)
    );
    assert_eq!(
        sensor_data.side_brush_motor_current,
        SideBrushMotorCurrent(175)
    );
    assert_eq!(sensor_data.stasis, Stasis(true));
}

#[test]
fn get_sensors() {
    let mut port = MockPort::default();
    port.from_robot = vec![10, 1];
    let mut create = Create::new(port);

    let data = create
        .get_sensors(&[
            SensorRequest::of::<BumpsAndWheelDrops>(),
            SensorRequest::of::<VirtualWall>(),
        ])
        .unwrap();

    let bumper_data: BumpsAndWheelDrops = data[0].try_into().unwrap();
    let virtual_wall_data: VirtualWall = data[1].try_into().unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::QueryList as u8, 2, 7, 13]);
    assert_eq!(
        bumper_data,
        BumpsAndWheelDrops {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
    assert_eq!(virtual_wall_data, VirtualWall(true));
}

#[test]
fn stream() {
    let mut frame = vec![19u8, 4, 7, 10, 13, 1];
    let checksum = frame
        .iter()
        .fold(0u8, |s, b| s.wrapping_add(*b))
        .wrapping_neg();
    frame.push(checksum);
    let mut create = Create::new(MockPort::default());
    let feeder = create.port().feeder();

    let mut stream = create
        .stream(&[
            SensorRequest::of::<BumpsAndWheelDrops>(),
            SensorRequest::of::<VirtualWall>(),
        ])
        .unwrap();

    feeder.send(&frame);

    let data = stream.next().unwrap().unwrap();

    let bumper_data = data
        .iter()
        .find(|d| d.packet() == SensorPacket::BumpsAndWheelDrops)
        .unwrap();
    let bumper_data: BumpsAndWheelDrops = (*bumper_data).try_into().unwrap();

    let virtual_wall_data = data
        .iter()
        .find(|d| d.packet() == SensorPacket::VirtualWall)
        .unwrap();

    let virtual_wall_data: VirtualWall = (*virtual_wall_data).try_into().unwrap();

    assert!(if let Some(Err(err)) = stream.next()
        && let Error::Io(io_err) = err
    {
        matches!(io_err.kind(), std::io::ErrorKind::WouldBlock)
    } else {
        false
    });

    drop(stream);

    assert_eq!(
        create.port().to_robot,
        &[
            Opcode::PauseResumeStream as u8,
            0,
            Opcode::Stream as u8,
            2,
            7,
            13,
            Opcode::PauseResumeStream as u8,
            0
        ]
    );
    assert_eq!(
        bumper_data,
        BumpsAndWheelDrops {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
    assert_eq!(virtual_wall_data, VirtualWall(true));
}

#[test]
fn pause_stream() {
    let mut create = Create::new(MockPort::default());

    create.pause_stream(true).unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::PauseResumeStream as u8, 0]
    );
}

#[test]
fn get_sensor_recovers() {
    let mut port = MockPort::default();
    port.from_robot = vec![9, 2];
    let mut create = Create::new(port);

    assert!(create.get_sensor::<OperatingMode>().is_err());
    assert_eq!(
        create.port().to_robot,
        &[
            Opcode::Sensors as u8,
            SensorPacket::OIMode as u8,
            Opcode::PauseResumeStream as u8,
            0,
            Opcode::Sensors as u8,
            SensorPacket::OIMode as u8,
        ]
    );

    // port is clean, next call works normally
    create.port_mut().from_robot.push(2);
    // rate limit
    std::thread::sleep(std::time::Duration::from_millis(16));
    assert_eq!(
        create.get_sensor::<OperatingMode>().unwrap(),
        OperatingMode::Safe
    );
}

#[test]
fn stream_resyncs() {
    let frame = |bumps: u8| {
        let mut f = vec![19u8, 4, 7, bumps, 13, 0];
        let checksum = f.iter().fold(0u8, |s, b| s.wrapping_add(*b)).wrapping_neg();
        f.push(checksum);
        f
    };

    let mut corrupt = frame(10);
    *corrupt.last_mut().unwrap() ^= 0xFF;

    let mut create = Create::new(MockPort::default());
    let feeder = create.port().feeder();

    {
        let mut stream = create
            .stream(&[
                SensorRequest::of::<BumpsAndWheelDrops>(),
                SensorRequest::of::<VirtualWall>(),
            ])
            .unwrap();

        // no header, skipped
        feeder.send(&[0, 7, 10]);
        feeder.send(&corrupt);
        feeder.send(&frame(10));

        assert!(matches!(
            stream.next(),
            Some(Err(Error::StreamChecksumMismatch { .. }))
        ));

        let data = stream.next().unwrap().unwrap();
        let bumps: BumpsAndWheelDrops = data[0].try_into().unwrap();
        assert!(bumps.wheel_drop_left && bumps.bump_left);

        // idle
        assert!(matches!(stream.next(), Some(Err(Error::Io(_)))));

        // heals with later frame
        feeder.send(&frame(4));
        let data = stream.next().unwrap().unwrap();
        let bumps: BumpsAndWheelDrops = data[0].try_into().unwrap();
        assert!(bumps.wheel_drop_right && !bumps.bump_left);
    }
}

#[test]
fn stream_stops_on_unexpected_packet() {
    // valid frame with packet id which was never requested
    let mut frame = vec![19u8, 4, 15, 0, 13, 1];
    let checksum = frame
        .iter()
        .fold(0u8, |s, b| s.wrapping_add(*b))
        .wrapping_neg();
    frame.push(checksum);

    let mut create = Create::new(MockPort::default());
    let feeder = create.port().feeder();

    {
        let mut stream = create
            .stream(&[
                SensorRequest::of::<BumpsAndWheelDrops>(),
                SensorRequest::of::<VirtualWall>(),
            ])
            .unwrap();

        feeder.send(&frame);

        assert!(matches!(
            stream.next(),
            Some(Err(Error::UnexpectedStreamPacket { .. }))
        ));
        assert!(stream.next().is_none());
    }
}
