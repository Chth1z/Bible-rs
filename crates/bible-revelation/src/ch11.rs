//! Revelation Chapter 11 — The Temple Measure, Two Witnesses, and Seventh Trumpet.
//!
//! The inner temple is measured while the outer court is left out for 42 months; the
//! Two Witnesses prophesy 1,260 days guarded from harm, lie slain 3.5 days, rise before
//! all beholders, and ascend before the Seventh Trumpet proclaims Christ's eternal kingdom.

pub const CHAPTER: u8 = 11;
pub const TITLE: &str = "The Two Witnesses and the Seventh Trumpet";
pub const PATTERN: &str =
    "Guarded Witness lifecycle (1,260 days -> 3.5 days -> Ascended) / Seventh Trumpet proclamation";

pub const PROPHECY_DAYS: u16 = 1_260;
pub const OUTER_COURT_MONTHS: u8 = 42;
/// 3.5 days represented with exact integer arithmetic as 7 half-days.
pub const SLAIN_HALF_DAYS: u8 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleMeasurement {
    pub temple_measured: bool,
    pub altar_measured: bool,
    pub worshippers_measured: bool,
    pub outer_court_excluded: bool,
    pub outer_court_months: u8,
}

impl TempleMeasurement {
    pub const fn measure_with_reed() -> Self {
        Self {
            temple_measured: true,
            altar_measured: true,
            worshippers_measured: true,
            outer_court_excluded: true,
            outer_court_months: OUTER_COURT_MONTHS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WitnessStage {
    Prophesying { days_elapsed: u16 },
    SlainInStreet { half_days_elapsed: u8 },
    ResurrectedBeforeAll,
    AscendedInCloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoWitnesses {
    pub olive_trees: u8,
    pub candlesticks: u8,
    pub stage: WitnessStage,
}

impl TwoWitnesses {
    pub const fn commissioned() -> Self {
        Self {
            olive_trees: 2,
            candlesticks: 2,
            stage: WitnessStage::Prophesying { days_elapsed: 0 },
        }
    }

    pub fn prophesy_full_term(&mut self) {
        self.stage = WitnessStage::Prophesying {
            days_elapsed: PROPHECY_DAYS,
        };
    }

    /// The beast cannot overcome the witnesses until all 1,260 days of testimony finish.
    pub fn face_beast(&mut self) -> Result<(), &'static str> {
        match self.stage {
            WitnessStage::Prophesying { days_elapsed } if days_elapsed >= PROPHECY_DAYS => {
                self.stage = WitnessStage::SlainInStreet {
                    half_days_elapsed: SLAIN_HALF_DAYS,
                };
                Ok(())
            }
            _ => Err("Fire proceedeth out of their mouth and devoureth their enemies"),
        }
    }

    pub fn breathe_spirit_of_life(&mut self) -> Result<(), &'static str> {
        if matches!(
            self.stage,
            WitnessStage::SlainInStreet {
                half_days_elapsed: SLAIN_HALF_DAYS
            }
        ) {
            self.stage = WitnessStage::ResurrectedBeforeAll;
            Ok(())
        } else {
            Err("Three and a half days have not yet elapsed")
        }
    }

    pub fn hear_come_up_hither(&mut self) -> Result<(), &'static str> {
        if self.stage == WitnessStage::ResurrectedBeforeAll {
            self.stage = WitnessStage::AscendedInCloud;
            Ok(())
        } else {
            Err("Witnesses must first stand upon their feet")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeventhTrumpet {
    pub proclamation: &'static str,
    pub ark_of_testament_seen: bool,
    pub eternal_reign: bool,
}

impl SeventhTrumpet {
    pub const fn sound() -> Self {
        Self {
            proclamation: "The kingdoms of this world are become the kingdoms of our Lord, and of his Christ; and he shall reign for ever and ever",
            ark_of_testament_seen: true,
            eternal_reign: true,
        }
    }
}

pub fn execute() -> bool {
    let measure = TempleMeasurement::measure_with_reed();
    let mut witnesses = TwoWitnesses::commissioned();
    let early_attack_repelled = witnesses.face_beast().is_err();
    witnesses.prophesy_full_term();
    let slain = witnesses.face_beast().is_ok();
    let resurrected = witnesses.breathe_spirit_of_life().is_ok();
    let ascended = witnesses.hear_come_up_hither().is_ok();
    let trumpet = SeventhTrumpet::sound();

    measure.temple_measured
        && measure.outer_court_excluded
        && measure.outer_court_months == 42
        && witnesses.olive_trees == 2
        && early_attack_repelled
        && slain
        && resurrected
        && ascended
        && witnesses.stage == WitnessStage::AscendedInCloud
        && trumpet
            .proclamation
            .starts_with("The kingdoms of this world are become the kingdoms of our Lord")
        && trumpet.ark_of_testament_seen
        && trumpet.eternal_reign
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn witnesses_complete_1260_days_and_seventh_trumpet_sounds() {
        assert!(execute());
        let mut w = TwoWitnesses::commissioned();
        assert!(w.face_beast().is_err());
        w.prophesy_full_term();
        assert_eq!(
            w.stage,
            WitnessStage::Prophesying {
                days_elapsed: 1_260
            }
        );
        assert!(w.face_beast().is_ok());
        assert!(w.breathe_spirit_of_life().is_ok());
        assert!(w.hear_come_up_hither().is_ok());
    }
}
