//! Sensor packets for the most recently requested drive-related values.

use super::{Error, Result, SensorPacket, SensorResponse};

sensor!(
    /// The velocity most recently requested.
    RequestedVelocity,
    RequestedVelocity,
    i16
);

sensor!(
    /// The radius most recently requested.
    RequestedRadius,
    RequestedRadius,
    i16
);

sensor!(
    /// The right wheel velocity most recently requested.
    RequestedRightVelocity,
    RequestedRightVelocity,
    i16
);

sensor!(
    /// The left wheel velocity most recently requested.
    RequestedLeftVelocity,
    RequestedLeftVelocity,
    i16
);
