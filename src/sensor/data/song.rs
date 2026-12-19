//! Song player state sensor packets.

use super::{Error, Result, SensorPacket, SensorResponse};

sensor!(
    /// The currently selected song.
    SongNumber,
    SongNumber,
    u8
);

sensor!(
    /// Whether a song is currently playing.
    SongPlaying,
    SongPlaying
);
