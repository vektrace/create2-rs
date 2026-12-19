use crate::{Create, Error, Opcode, Result};
use std::io::{Read, Write};

impl<T: Write + Read> Create<T> {
    /// Specifies a song on the robot that can be played at a later time.
    ///
    /// Each song can contain up to sixteen notes.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If this command gets sent with a song bank which already contains a song, the old song will be overwritten.
    ///
    /// # Errors
    ///
    /// Returns an error if more than sixteen notes have been passed in.
    pub fn song(&mut self, bank: SongBank, notes: &[Note]) -> Result<()> {
        if notes.len() > 16 {
            return Err(Error::SongTooLong);
        }

        let mut buf = vec![
            Opcode::Song as u8,
            bank as u8,
            u8::try_from(notes.len()).map_err(|_| Error::SongTooLong)?,
        ];

        buf.extend(notes.iter().flat_map(|note| [note.number, note.duration.0]));

        self.send_raw(&buf)
    }

    /// Selects a song to play from the songs added to the robot via the [Song](Self::song) command.
    ///
    /// At least one song must be added to the robot in order for this command to work.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    pub fn play(&mut self, bank: SongBank) -> Result<()> {
        self.send_raw(&[Opcode::Play as u8, bank as u8])
    }
}

/// A supported musical note.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    number: u8,
    name: NoteName,
    frequency: f32,
    duration: NoteDuration,
}

impl Note {
    /// Creates a new [`Note`] from the MIDI number and the duration it should be played for.
    ///
    /// Returns [`None`] if the note is outside of the valid range of 31-107.
    #[must_use]
    pub fn new(midi_number: u8, duration: NoteDuration) -> Option<Self> {
        const NAMES: [NoteName; 12] = [
            NoteName::C,
            NoteName::CSharp,
            NoteName::D,
            NoteName::DSharp,
            NoteName::E,
            NoteName::F,
            NoteName::FSharp,
            NoteName::G,
            NoteName::GSharp,
            NoteName::A,
            NoteName::ASharp,
            NoteName::B,
        ];

        if (31..=107).contains(&midi_number) {
            Some(Self {
                number: midi_number,
                name: NAMES[midi_number as usize % 12],
                frequency: {
                    let frequency = 440.0 * 2.0_f64.powf((f64::from(midi_number) - 69.0) / 12.0);
                    ((frequency * 100.0).round() / 100.0) as f32
                },
                duration,
            })
        } else {
            None
        }
    }

    /// Creates a new rest [`Note`] (silent).
    #[must_use]
    pub fn rest(duration: NoteDuration) -> Self {
        Self {
            number: 0,
            name: NoteName::Rest,
            frequency: 0.0,
            duration,
        }
    }

    /// The midi number of this note.
    #[must_use]
    pub fn number(&self) -> u8 {
        self.number
    }

    /// The name/pitch of this note.
    #[must_use]
    pub fn name(&self) -> NoteName {
        self.name
    }

    /// The frequency of this note.
    #[must_use]
    pub fn frequency(&self) -> f32 {
        self.frequency
    }

    /// Get how long this note should be played for.
    #[must_use]
    pub fn duration(&self) -> NoteDuration {
        self.duration
    }
}

/// A musical note's duration in units of 1/64th of a second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteDuration(u8);

impl NoteDuration {
    /// Construct a new [`NoteDuration`] from ticks.
    #[must_use]
    pub fn from_ticks(ticks: u8) -> Self {
        Self(ticks)
    }

    /// Get the amount of ticks this note lasts.
    #[must_use]
    pub fn ticks(&self) -> u8 {
        self.0
    }

    /// Convert from ticks into a second.
    #[must_use]
    pub fn as_seconds(&self) -> f64 {
        f64::from(self.0) / 64.0
    }
}

/// The pitch of a musical note (C through B) including sharp variants and a rest note (silent).
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoteName {
    C,
    CSharp,
    D,
    DSharp,
    E,
    F,
    FSharp,
    G,
    GSharp,
    A,
    ASharp,
    B,
    /// A silent note
    Rest,
}

u8_enum!(
    /// A song in the robot's song bank.
    #[allow(missing_docs)]
    SongBank {
        Song1 = 0,
        Song2 = 1,
        Song3 = 2,
        Song4 = 3,
        Song5 = 4,
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_notes() {
        assert!(Note::new(31, NoteDuration::from_ticks(1)).is_some());
        assert!(Note::new(30, NoteDuration::from_ticks(1)).is_none());
        assert!(Note::new(108, NoteDuration::from_ticks(1)).is_none());
    }

    #[test]
    fn valid_note() {
        let note = Note::new(62, NoteDuration::from_ticks(1)).unwrap();
        assert_eq!(note.frequency, 293.66);
        assert_eq!(note.name, NoteName::D);
    }
}
