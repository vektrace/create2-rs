//! Light bumper sensor packets.

use super::{Error, Result, SensorPacket, SensorResponse};

sensor!(
    /// The light bumper detections.
    #[allow(missing_docs)]
    LightBumper,
    LightBumper {
        right: 5,
        front_right: 4,
        center_right: 3,
        center_left: 2,
        front_left: 1,
        left: 0,
    }
);

sensor!(
    /// The strength of the light bump left signal.
    LightBumpLeftSignal,
    LightBumpLeftSignal,
    u16
);

sensor!(
    /// The strength of the light bump front left signal.
    LightBumpFrontLeftSignal,
    LightBumpFrontLeftSignal,
    u16
);

sensor!(
    /// The strength of the light bump center left signal.
    LightBumpCenterLeftSignal,
    LightBumpCenterLeftSignal,
    u16
);

sensor!(
    /// The strength of the light bump center right signal.
    LightBumpCenterRightSignal,
    LightBumpCenterRightSignal,
    u16
);

sensor!(
    /// The strength of the light bump front right signal.
    LightBumpFrontRightSignal,
    LightBumpFrontRightSignal,
    u16
);

sensor!(
    /// The strength of the light bump right signal.
    LightBumpRightSignal,
    LightBumpRightSignal,
    u16
);
