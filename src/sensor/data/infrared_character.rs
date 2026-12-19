//! Infrared character sensor packets.

use super::{Error, Result, SensorPacket, SensorResponse};

u8_enum!(
    /// Roomba 600 Auto-on Virtual Wall Beam set.
    #[allow(missing_docs)]
    BeamSet {
        Fence = 0b00,
        ForceField = 0b01,
        GreenBuoy = 0b10,
        RedBuoy = 0b11,
    }
);

/// Roomba 600 Auto-on Virtual Wall ID.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VirtualWallId {
    Assigned(u8),
    Unbound,
}

/// Roomba 600 Auto-on Virtual Wall Infrared Character.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutoOnVirtualWall {
    pub id: VirtualWallId,
    pub beam_set: BeamSet,
}

/// Infrared Characters sent by iRobot devices.
///
/// Note that reserved characters are excluded.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum InfraredCharacter {
    None = 0,
    /// Sent by IR Remote Control
    Left = 129,
    Forward = 130,
    Right = 131,
    Spot = 132,
    Max = 133,
    Small = 134,
    Medium = 135,
    /// Large/Clean
    Large = 136,
    /// Stop
    Stop0 = 137,
    Power = 138,
    ArcLeft = 139,
    ArcRight = 140,
    /// Stop
    Stop1 = 141,
    /// Sent by Scheduling Remote
    Download = 142,
    SeekDock = 143,
    /// Sent by Roomba Discovery Drive-on Charger
    RedBuoy = 248,
    GreenBuoy = 244,
    ForceField = 242,
    RedBuoyGreenBuoy = 252,
    RedBuoyForceField = 250,
    GreenBuoyForceField = 246,
    RedBuoyGreenBuoyForceField = 254,
    /// Sent by Roomba 600 Drive-on Charger
    Roomba600ForceField = 161,
    Roomba600GreenBuoy = 164,
    Roomba600GreenBuoyForceField = 165,
    Roomba600RedBuoy = 168,
    Roomba600RedBuoyForceField = 169,
    Roomba600RedBuoyGreenBuoy = 172,
    Roomba600RedBuoyGreenBuoyForceField = 173,
    /// Sent by Roomba 600 Virtual Wall
    VirtualWall = 162,
    /// Sent by Roomba 600 Auto-on Virtual Wall
    AutoOnVirtualWall(AutoOnVirtualWall),
}

impl TryFrom<u8> for InfraredCharacter {
    type Error = ();
    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        if let Some(auto_on_virtual_wall) = (|| {
            if value & 0b1000_1000 != 0 {
                return None;
            }

            let id = (value >> 2) & 0b1111;
            let beam = value & 0b0011;

            let id = match id {
                1..=10 => VirtualWallId::Assigned(id),
                11 => VirtualWallId::Unbound,
                _ => return None,
            };

            Some(AutoOnVirtualWall {
                id,
                beam_set: BeamSet::try_from(beam).ok()?,
            })
        })() {
            return Ok(Self::AutoOnVirtualWall(auto_on_virtual_wall));
        }

        match value {
            0 => Ok(Self::None),
            129 => Ok(Self::Left),
            130 => Ok(Self::Forward),
            131 => Ok(Self::Right),
            132 => Ok(Self::Spot),
            133 => Ok(Self::Max),
            134 => Ok(Self::Small),
            135 => Ok(Self::Medium),
            136 => Ok(Self::Large),
            137 => Ok(Self::Stop0),
            138 => Ok(Self::Power),
            139 => Ok(Self::ArcLeft),
            140 => Ok(Self::ArcRight),
            141 => Ok(Self::Stop1),
            142 => Ok(Self::Download),
            143 => Ok(Self::SeekDock),
            248 => Ok(Self::RedBuoy),
            244 => Ok(Self::GreenBuoy),
            242 => Ok(Self::ForceField),
            252 => Ok(Self::RedBuoyGreenBuoy),
            250 => Ok(Self::RedBuoyForceField),
            246 => Ok(Self::GreenBuoyForceField),
            254 => Ok(Self::RedBuoyGreenBuoyForceField),
            161 => Ok(Self::Roomba600ForceField),
            164 => Ok(Self::Roomba600GreenBuoy),
            165 => Ok(Self::Roomba600GreenBuoyForceField),
            168 => Ok(Self::Roomba600RedBuoy),
            169 => Ok(Self::Roomba600RedBuoyForceField),
            172 => Ok(Self::Roomba600RedBuoyGreenBuoy),
            173 => Ok(Self::Roomba600RedBuoyGreenBuoyForceField),
            162 => Ok(Self::VirtualWall),
            _ => Err(()),
        }
    }
}

/// The IR character currently being received by the robot's omnidirectional receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfraredCharacterOmni(pub InfraredCharacter);

impl SensorResponse for InfraredCharacterOmni {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterOmni;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Self(
            InfraredCharacter::try_from(data[0]).map_err(|()| Error::InvalidSensorData)?,
        ))
    }
}

impl crate::sensor::private::Sealed for InfraredCharacterOmni {}

/// The IR character currently being received by the robot's left receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfraredCharacterLeft(pub InfraredCharacter);

impl SensorResponse for InfraredCharacterLeft {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Self(
            InfraredCharacter::try_from(data[0]).map_err(|()| Error::InvalidSensorData)?,
        ))
    }
}

impl crate::sensor::private::Sealed for InfraredCharacterLeft {}

/// The IR character currently being received by the robot's right receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfraredCharacterRight(pub InfraredCharacter);

impl SensorResponse for InfraredCharacterRight {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Self(
            InfraredCharacter::try_from(data[0]).map_err(|()| Error::InvalidSensorData)?,
        ))
    }
}

impl crate::sensor::private::Sealed for InfraredCharacterRight {}
