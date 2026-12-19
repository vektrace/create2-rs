//! Reading the robot's sensor data on request or streamed.

pub mod data;

use crate::{Create, Error, Opcode, Result};
use data::SensorData;
use std::{
    io::{Read, Write},
    time,
};

const SENSOR_INTERVAL: time::Duration = time::Duration::from_millis(15);

impl<T: Write + Read> Create<T> {
    fn check_sensor_rate_limit(&self) -> Result<()> {
        if let Some(last) = self.last_sensor_request {
            let elapsed = last.elapsed();

            if elapsed < SENSOR_INTERVAL {
                return Err(Error::SensorRateLimit {
                    remaining: SENSOR_INTERVAL.saturating_sub(elapsed),
                });
            }
        }

        Ok(())
    }

    fn drain(&mut self) {
        drain_port(self.port_mut());
    }

    fn poll<R>(
        &mut self,
        request: &[u8],
        data_bytes: usize,
        decode: impl Fn(&[u8]) -> Result<R>,
    ) -> Result<R> {
        self.check_sensor_rate_limit()?;
        match self.attempt(request, data_bytes, &decode) {
            Ok(value) => Ok(value),
            Err(e) => {
                if self.recover() {
                    self.attempt(request, data_bytes, &decode)
                } else {
                    Err(e)
                }
            }
        }
    }

    fn attempt<R>(
        &mut self,
        request: &[u8],
        data_bytes: usize,
        decode: impl Fn(&[u8]) -> Result<R>,
    ) -> Result<R> {
        self.send_raw(request)?;
        self.last_sensor_request = Some(time::Instant::now());

        let mut response = vec![0; data_bytes];
        self.read(&mut response)?;

        decode(&response)
    }

    fn recover(&mut self) -> bool {
        if self
            .send_raw(&[Opcode::PauseResumeStream as u8, 0])
            .is_err()
        {
            return false;
        }

        if let Some(last) = self.last_sensor_request {
            let elapsed = last.elapsed();
            if elapsed < SENSOR_INTERVAL {
                std::thread::sleep(SENSOR_INTERVAL - elapsed);
            }
        }

        self.drain();
        true
    }

    /// Requests the OI to send a packet of sensor data.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    pub fn get_sensor<U: SensorResponse>(&mut self) -> Result<U> {
        self.poll(
            &[Opcode::Sensors as u8, U::PACKET as u8],
            U::DATA_BYTES,
            U::decode,
        )
    }

    /// Requests the OI to send a list of sensor data.
    ///
    /// Sensor data is returned in the same order as requested.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use create2::{Create, Result};
    /// # use create2::sensor::{
    /// #     SensorRequest,
    /// #     data::{SensorData, battery::{Current, Voltage}},
    /// # };
    /// # use std::io::Cursor;
    /// # fn main() -> Result<()> {
    /// # let mut create = Create::new(Cursor::new(Vec::new()));
    /// let data = create.get_sensors(&[
    ///     SensorRequest::of::<Voltage>(),
    ///     SensorRequest::of::<Current>(),
    /// ])?;
    ///
    /// for sensor in data {
    ///     match sensor {
    ///         SensorData::Voltage(voltage) => println!("{} mV", voltage.0),
    ///         SensorData::Current(current) => println!("{} mA", current.0),
    ///         other => println!("unrequested: {other:?}"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_sensors(&mut self, sensors: &[SensorRequest]) -> Result<Vec<SensorData>> {
        let mut request = vec![
            Opcode::QueryList as u8,
            u8::try_from(sensors.len()).map_err(|_| Error::TooManySensorsRequested {
                count: sensors.len(),
            })?,
        ];

        for sensor in sensors {
            request.push(sensor.packet as u8);
        }

        let total_bytes: usize = sensors.iter().map(|s| s.data_bytes).sum();

        self.poll(&request, total_bytes, move |data| {
            let mut results = Vec::with_capacity(sensors.len());
            let mut offset = 0;

            for sensor in sensors {
                let end = offset + sensor.data_bytes;

                results.push((sensor.decode)(&data[offset..end])?);

                offset = end;
            }

            Ok(results)
        })
    }

    /// Starts a stream of data packets.
    ///
    /// The list of packets requested is sent every 15ms.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    pub fn stream(&mut self, sensors: &[SensorRequest]) -> Result<SensorStream<'_, T>> {
        // stop any stream still running then drain the frames
        self.pause_stream(true)?;

        self.drain();

        let mut request = vec![
            Opcode::Stream as u8,
            u8::try_from(sensors.len()).map_err(|_| Error::TooManySensorsRequested {
                count: sensors.len(),
            })?,
        ];

        for sensor in sensors {
            request.push(sensor.packet as u8);
        }

        self.send_raw(&request)?;

        Ok(SensorStream::new(self.port_mut(), sensors.to_vec()))
    }

    /// Stops or restarts the stream without clearing the list of requested packets.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If pause is true, the stream gets stopped without clearing the list of requested packets. If
    /// pause is false, the stream starts using the list of packets last requested.
    pub fn pause_stream(&mut self, pause: bool) -> Result<()> {
        self.send_raw(&[Opcode::PauseResumeStream as u8, u8::from(!pause)])
    }
}

fn drain_port<T: Read>(port: &mut T) {
    let mut buf = [0u8; 256];
    loop {
        match port.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => continue,
        }
    }
}

u8_enum!(
    /// iRobot Create 2 Sensor Packages according to the [Create 2 Open Interface Spec](https://cdn-shop.adafruit.com/datasheets/create_2_Open_Interface_Spec.pdf).
    #[allow(missing_docs)]
    SensorPacket {
        /// Contains packets: 7 - 26
        BasicSensors = 0,
        /// Contains packets: 7 - 16
        ObstacleDetection = 1,
        /// Contains packets: 17 - 20
        InfraredAndMotion = 2,
        /// Contains packets: 21 - 26
        Battery = 3,
        /// Contains packets: 27 - 34
        EnvironmentalSignals = 4,
        /// Contains packets: 35 - 42
        RobotConfiguration = 5,
        /// Contains packets: 7 - 42
        CoreSensors = 6,
        /// Contains all packets
        AllSensors = 100,
        /// Contains packets: 43 - 58
        OdometryAndLightBumper = 101,
        /// Contains packets: 46 - 51
        LightBumperSignals = 106,
        /// Contains packets: 54 - 58
        MotorDiagnostics = 107,
        BumpsAndWheelDrops = 7,
        Wall = 8,
        CliffLeft = 9,
        CliffFrontLeft = 10,
        CliffFrontRight = 11,
        CliffRight = 12,
        VirtualWall = 13,
        WheelOvercurrents = 14,
        DirtDetect = 15,
        // UnusedByte = 16
        InfraredCharacterOmni = 17,
        InfraredCharacterLeft = 52,
        InfraredCharacterRight = 53,
        Buttons = 18,
        Distance = 19,
        Angle = 20,
        ChargingState = 21,
        Voltage = 22,
        Current = 23,
        Temperature = 24,
        BatteryCharge = 25,
        BatteryCapacity = 26,
        WallSignal = 27,
        CliffLeftSignal = 28,
        CliffFrontLeftSignal = 29,
        CliffFrontRightSignal = 30,
        CliffRightSignal = 31,
        // Unused = 32 & 33
        ChargingSourcesAvailable = 34,
        OIMode = 35,
        SongNumber = 36,
        SongPlaying = 37,
        NumberOfStreamPackets = 38,
        RequestedVelocity = 39,
        RequestedRadius = 40,
        RequestedRightVelocity = 41,
        RequestedLeftVelocity = 42,
        LeftEncoderCounts = 43,
        RightEncoderCounts = 44,
        LightBumper = 45,
        LightBumpLeftSignal = 46,
        LightBumpFrontLeftSignal = 47,
        LightBumpCenterLeftSignal = 48,
        LightBumpCenterRightSignal = 49,
        LightBumpFrontRightSignal = 50,
        LightBumpRightSignal = 51,
        LeftMotorCurrent = 54,
        RightMotorCurrent = 55,
        MainBrushMotorCurrent = 56,
        SideBrushMotorCurrent = 57,
        Stasis = 58,
    }
);

/// A request for a specific sensor packet.
#[derive(Debug, Clone)]
pub struct SensorRequest {
    packet: SensorPacket,
    data_bytes: usize,
    decode: fn(&[u8]) -> Result<SensorData>,
}

impl SensorRequest {
    /// Creates a new sensor request for the specified [`SensorResponse`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use create2::sensor::{SensorRequest, data::BumpsAndWheelDrops};
    /// let request = SensorRequest::of::<BumpsAndWheelDrops>();
    /// ```
    #[must_use]
    pub fn of<T: SensorResponse>() -> Self {
        Self {
            packet: T::PACKET,
            data_bytes: T::DATA_BYTES,
            decode: |data| Ok(T::decode(data)?.into()),
        }
    }

    /// The sensor packet this request refers to.
    #[must_use]
    pub fn packet(&self) -> SensorPacket {
        self.packet
    }
}

pub(crate) mod private {
    pub trait Sealed {}
}

/// The response to a sensor packet.
///
/// All types in [`data`] implement this.
///
/// The trait is sealed and cannot be implemented for types outside of `create2-rs`.
pub trait SensorResponse: private::Sealed + Into<SensorData> + Sized {
    /// The sensor packet this type is the response for.
    const PACKET: SensorPacket;
    /// The amount of data bytes the robot sends for [`PACKET`](Self::PACKET).
    ///
    /// This is used to size sensor requests and split stream frames so it must match
    /// exactly what the robot actually sends for the packet.
    const DATA_BYTES: usize;

    /// Decodes the response for [`PACKET`](Self::PACKET) from exactly [`DATA_BYTES`](Self::DATA_BYTES) bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidSensorData`] if the bytes cannot be decoded to a valid value.
    fn decode(data: &[u8]) -> Result<Self>;
}

/// A stream of sensor data.
///
/// Should block while waiting for sensor data, however, it might return
/// a [`ErrorKind::WouldBlock`](std::io::ErrorKind::WouldBlock) error.
pub struct SensorStream<'a, T: Write + Read> {
    port: &'a mut T,
    sensors: Vec<SensorRequest>,
    data_bytes: usize,
    done: bool,
    frame: Vec<u8>,
}

impl<T: Write + Read> Drop for SensorStream<'_, T> {
    fn drop(&mut self) {
        if self
            .port
            .write_all(&[Opcode::PauseResumeStream as u8, 0])
            .and_then(|()| self.port.flush())
            .is_ok()
        {
            drain_port(self.port);
        }
    }
}

impl<'a, T: Write + Read> SensorStream<'a, T> {
    pub(crate) fn new(port: &'a mut T, sensors: Vec<SensorRequest>) -> Self {
        let data_bytes = sensors.iter().map(|s| s.data_bytes).sum();

        Self {
            port,
            sensors,
            data_bytes,
            done: false,
            frame: Vec::new(),
        }
    }
}

impl<T: Write + Read> SensorStream<'_, T> {
    /// Stops or restarts the stream without clearing the list of requested packets.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If pause is true, the stream gets stopped without clearing the list of requested packets. If
    /// pause is false, the stream starts using the list of packets last requested.
    pub fn pause(&mut self, pause: bool) -> Result<()> {
        Ok(self
            .port
            .write_all(&[Opcode::PauseResumeStream as u8, u8::from(!pause)])
            .and_then(|()| self.port.flush())?)
    }
}

impl<T: Write + Read> Iterator for SensorStream<'_, T> {
    type Item = Result<Vec<SensorData>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        // align with header
        loop {
            let mut b = [0u8; 1];
            if let Err(e) = self.port.read_exact(&mut b) {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.done = true;
                }
                return Some(Err(Error::Io(e)));
            }

            match b[0] {
                19 => break,
                _ => continue,
            }
        }

        // get length byte
        let n = {
            let mut b = [0u8; 1];
            if let Err(e) = self.port.read_exact(&mut b) {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.done = true;
                }
                return Some(Err(Error::Io(e)));
            }

            b[0]
        };

        // read data into frame
        self.frame.clear();
        self.frame.resize(n as usize + 1, 0);
        if let Err(e) = self.port.read_exact(&mut self.frame) {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                self.done = true;
            }
            return Some(Err(Error::Io(e)));
        }
        // split checksum and data
        let (&checksum, data) = self.frame.split_last().expect("frame is never empty");

        // validate checksum
        let sum = [19u8, n]
            .into_iter()
            .chain(data.iter().copied())
            .fold(0u8, |a, b| a.wrapping_add(b));
        if sum.wrapping_add(checksum) != 0 {
            return Some(Err(Error::StreamChecksumMismatch {
                expected: sum,
                got: checksum,
            }));
        }

        // check length
        let expected = self.data_bytes + self.sensors.len();
        if n as usize != expected {
            self.done = true;
            return Some(Err(Error::InvalidStreamLength {
                expected,
                got: n as usize,
            }));
        }

        let mut results = Vec::with_capacity(self.sensors.len());
        let mut offset = 0;

        for sensor in &self.sensors {
            let id: SensorPacket = match data[offset].try_into() {
                Ok(id) => id,
                Err(()) => {
                    self.done = true;
                    return Some(Err(Error::InvalidStreamPacket(data[offset])));
                }
            };
            offset += 1;
            if id != sensor.packet {
                self.done = true;
                return Some(Err(Error::UnexpectedStreamPacket {
                    expected: sensor.packet,
                    got: id,
                }));
            }

            let end = offset + sensor.data_bytes;
            match (sensor.decode)(&data[offset..end]) {
                Ok(v) => results.push(v),
                Err(e) => {
                    self.done = true;
                    return Some(Err(e));
                }
            }
            offset = end;
        }

        Some(Ok(results))
    }
}

impl<T: Write + Read> std::iter::FusedIterator for SensorStream<'_, T> {}
