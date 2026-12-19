use crate::{Create, Opcode, Result};
use std::io::{Read, Write};

impl<T: Write + Read> Create<T> {
    /// Pushes the robot's buttons.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// The buttons will automatically release after 1/6th of a second.
    pub fn buttons(&mut self, buttons: &[Button]) -> Result<()> {
        let buttons = buttons.iter().map(|b| b.bit()).sum();

        self.send_raw(&[Opcode::Buttons as u8, buttons])
    }
}

u8_enum!(
    /// A button on the robot.
    #[allow(missing_docs)]
    Button {
        Clean = 0,
        Spot = 1,
        Dock = 2,
        Minute = 3,
        Hour = 4,
        Day = 5,
        Schedule = 6,
        Clock = 7,
    }
);

impl Button {
    pub(crate) const fn bit(self) -> u8 {
        1 << (self as u8)
    }
}
