use crate::{Create, Day, Error, Opcode, Result};
use std::io::{Read, Write};

impl<T: Write + Read> Create<T> {
    /// Controls the LEDs of the robot.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// Dock/Home and Spot use green LEDs, Check Robot uses an orange LED and Debris uses a blue LED.
    ///
    /// Power uses a bicolor (red/green) LED, where 0 = green and 255 = red. Intermediate values are
    /// intermediate colors (orange, yellow, etc). The intensity can also be controlled: 0 = off,
    /// 255 = full, intermediate values are intermediate intensities.
    pub fn leds(
        &mut self,
        check_robot: bool,
        dock: bool,
        spot: bool,
        debris: bool,
        power_color: u8,
        power_intensity: u8,
    ) -> Result<()> {
        let led_bits = (u8::from(check_robot) << 3)
            | (u8::from(dock) << 2)
            | (u8::from(spot) << 1)
            | u8::from(debris);

        self.send_raw(&[Opcode::LEDs as u8, led_bits, power_color, power_intensity])
    }

    /// Controls the state of the scheduling LEDs of the robot.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// All use red LEDs.
    pub fn scheduling_leds(
        &mut self,
        weekday_led: &[Day],
        schedule: bool,
        clock: bool,
        am: bool,
        pm: bool,
        colon: bool,
    ) -> Result<()> {
        let weekday_bits = weekday_led.iter().map(|d| d.bit()).sum();
        let scheduling_bits = (u8::from(schedule) << 4)
            | (u8::from(clock) << 3)
            | (u8::from(am) << 2)
            | (u8::from(pm) << 1)
            | u8::from(colon);

        self.send_raw(&[Opcode::SchedulingLEDs as u8, weekday_bits, scheduling_bits])
    }

    /// Controls the four 7 segment displays on the robot.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// All use red LEDs.
    /// Digits are ordered from left to right.
    pub fn digit_leds_raw(&mut self, leds: &[SevenSegmentDisplay; 4]) -> Result<()> {
        let mut buf = [0u8; 5];
        buf[0] = Opcode::DigitLEDsRaw as u8;

        for (index, digit) in leds.iter().enumerate() {
            buf[index + 1] = digit.bit();
        }

        self.send_raw(&buf)
    }

    /// Controls the four 7 segment displays on the robot using ASCII characters.
    ///
    /// Because a 7 segment display is not sufficient to display alphabetic characters properly, all
    /// characters are an approximation and not all ASCII codes are implemented.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// All use red LEDs.
    /// Digits are ordered from left to right.
    ///
    /// # Errors
    ///
    /// Returns an error if any of the characters are not in the range of U+0020 (Space) to U+007E (~).
    // TODO: Once [`ascii::Char`](https://github.com/rust-lang/rust/issues/110998) lands, use that instead
    pub fn digit_leds_ascii(&mut self, leds: &[char; 4]) -> Result<()> {
        for c in leds {
            if (*c as u32) < 0x20 || (*c as u32) > 0x7E {
                return Err(Error::CharOutOfRange);
            }
        }

        let mut buf = [0u8; 5];
        buf[0] = Opcode::DigitLEDsASCII as u8;

        for (index, c) in leds.iter().enumerate() {
            buf[index + 1] = *c as u8;
        }

        self.send_raw(&buf)
    }
}

/// One digit on a seven segment display.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SevenSegmentDisplay {
    pub top: bool,
    pub top_left: bool,
    pub top_right: bool,
    pub middle: bool,
    pub bottom_left: bool,
    pub bottom_right: bool,
    pub bottom: bool,
}

impl SevenSegmentDisplay {
    /// Construct a new [`SevenSegmentDisplay`] value.
    #[must_use]
    pub const fn new(
        top: bool,
        top_left: bool,
        top_right: bool,
        middle: bool,
        bottom_left: bool,
        bottom_right: bool,
        bottom: bool,
    ) -> Self {
        Self {
            top,
            top_left,
            top_right,
            middle,
            bottom_left,
            bottom_right,
            bottom,
        }
    }

    /// Convert a digit into its representation on a seven segment display.
    ///
    /// Returns [`None`] if the number has more than one digit.
    #[must_use]
    pub const fn from_digit(digit: u8) -> Option<Self> {
        match digit {
            0 => Some(Self::new(true, true, true, false, true, true, false)),
            1 => Some(Self::new(false, false, true, false, false, true, false)),
            2 => Some(Self::new(true, false, true, true, true, false, true)),
            3 => Some(Self::new(true, false, true, true, false, true, true)),
            4 => Some(Self::new(false, true, true, true, false, true, false)),
            5 => Some(Self::new(true, true, false, true, false, true, true)),
            6 => Some(Self::new(true, true, false, true, true, true, true)),
            7 => Some(Self::new(true, false, true, false, false, true, false)),
            8 => Some(Self::new(true, true, true, true, true, true, true)),
            9 => Some(Self::new(true, true, true, true, false, true, true)),
            _ => None,
        }
    }

    /// Construct a new empty [`SevenSegmentDisplay`] value.
    #[must_use]
    pub const fn blank() -> Self {
        Self::new(false, false, false, false, false, false, false)
    }

    pub(crate) const fn bit(self) -> u8 {
        ((self.middle as u8) << 6)
            | ((self.top_left as u8) << 5)
            | ((self.bottom_left as u8) << 4)
            | ((self.bottom as u8) << 3)
            | ((self.bottom_right as u8) << 2)
            | ((self.top_right as u8) << 1)
            | (self.top as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_digit() {
        assert!(SevenSegmentDisplay::from_digit(4).is_some());
        assert!(SevenSegmentDisplay::from_digit(15).is_none());
    }
}
