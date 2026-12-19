//! Cliff sensor packets.

use super::{Error, Result, SensorPacket, SensorResponse};

sensor!(
    /// The state of the cliff sensor on the left side of the robot.
    CliffLeft,
    CliffLeft
);

sensor!(
    /// The state of the cliff sensor on the front left of the robot.
    CliffFrontLeft,
    CliffFrontLeft
);

sensor!(
    /// The state of the cliff sensor on the front right of the robot.
    CliffFrontRight,
    CliffFrontRight
);

sensor!(
    /// The state of the cliff sensor on the right side of the robot.
    CliffRight,
    CliffRight
);

sensor!(
    /// The strength of the cliff left signal.
    CliffLeftSignal,
    CliffLeftSignal,
    u16
);

sensor!(
    /// The strength of the cliff front left signal.
    CliffFrontLeftSignal,
    CliffFrontLeftSignal,
    u16
);

sensor!(
    /// The strength of the cliff front right signal.
    CliffFrontRightSignal,
    CliffFrontRightSignal,
    u16
);

sensor!(
    /// The strength of the cliff right signal.
    CliffRightSignal,
    CliffRightSignal,
    u16
);
