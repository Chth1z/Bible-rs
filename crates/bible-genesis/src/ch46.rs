//! Genesis 46 — Vision at Beersheba, the Seventy Souls, and Reunion in Goshen.
//!
//! Uses `bible_core::Prophecy<AbrahamicPromise>`, compile-time household accounting
//! summing the four matriarch lines to 70 souls, and Jacob's reunion with Joseph in Goshen.

use bible_core::{AbrahamicPromise, Prophecy};

pub const CHAPTER: u8 = 46;
pub const TITLE: &str = "The Seventy Souls: Vision at Beersheba and Reunion in Goshen";
pub const PATTERN: &str = "Const Household Accounting, Covenant Assurance, and Reunion State";

/// Descendant tally attributed to each matriarch in Genesis 46:15, 18, 22, 25.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatriarchCensus {
    pub matriarch: &'static str,
    pub souls: u16,
}

/// The four lines of Jacob's house totaling all 70 souls of Israel (Genesis 46:15-27).
pub const HOUSE_OF_ISRAEL: [MatriarchCensus; 4] = [
    MatriarchCensus {
        matriarch: "Leah",
        souls: 33,
    },
    MatriarchCensus {
        matriarch: "Zilpah",
        souls: 16,
    },
    MatriarchCensus {
        matriarch: "Rachel",
        souls: 14,
    },
    MatriarchCensus {
        matriarch: "Bilhah",
        souls: 7,
    },
];

/// Compile-time sum of all souls of the house of Jacob which came into Egypt (Genesis 46:27).
pub const fn total_souls_of_israel() -> u16 {
    let mut sum = 0;
    let mut i = 0;
    while i < HOUSE_OF_ISRAEL.len() {
        sum += HOUSE_OF_ISRAEL[i].souls;
        i += 1;
    }
    sum
}

/// Night vision at Beersheba assuring Israel to go down into Egypt (Genesis 46:2-4).
#[derive(Debug, PartialEq, Eq)]
pub struct BeershebaVision {
    pub promise: Prophecy<AbrahamicPromise>,
    pub fear_not: bool,
    pub will_surely_bring_up_again: bool,
}

impl BeershebaVision {
    pub const fn receive() -> Self {
        Self {
            promise: Prophecy::issue(
                "Genesis 46:3",
                "Fear not to go down into Egypt; for I will there make of thee a great nation",
            ),
            fear_not: true,
            will_surely_bring_up_again: true,
        }
    }
}

/// Progression of Israel's journey from Beersheba to Joseph's embrace in Goshen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReunionState {
    AtBeersheba,
    TravelingToGoshen,
    EmbracedInGoshen,
}

/// Migration tally: 66 travelers with Jacob + Jacob (1) + Joseph and his 2 sons (3) = 70.
#[derive(Debug, PartialEq, Eq)]
pub struct IsraelMigration {
    pub travelers_with_jacob: u16,
    pub jacob_and_joseph_household: u16,
    pub state: ReunionState,
    pub meeting_place: &'static str,
}

impl IsraelMigration {
    pub const fn depart_after_vision(vision: &BeershebaVision) -> Self {
        let state = if vision.fear_not {
            ReunionState::TravelingToGoshen
        } else {
            ReunionState::AtBeersheba
        };
        Self {
            travelers_with_jacob: 66,
            jacob_and_joseph_household: 4,
            state,
            meeting_place: "Goshen",
        }
    }

    pub const fn total_souls(&self) -> u16 {
        self.travelers_with_jacob + self.jacob_and_joseph_household
    }

    /// Joseph makes ready his chariot and falls on Israel's neck weeping (Genesis 46:29).
    pub fn reunite_with_joseph(&mut self) -> bool {
        if self.state == ReunionState::TravelingToGoshen {
            self.state = ReunionState::EmbracedInGoshen;
            true
        } else {
            false
        }
    }
}

pub fn execute() -> bool {
    let vision = BeershebaVision::receive();
    let mut migration = IsraelMigration::depart_after_vision(&vision);
    let reunited = migration.reunite_with_joseph();

    vision.promise.issued_at == "Genesis 46:3"
        && vision.will_surely_bring_up_again
        && total_souls_of_israel() == 70
        && migration.total_souls() == 70
        && reunited
        && migration.state == ReunionState::EmbracedInGoshen
        && migration.meeting_place == "Goshen"
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn seventy_souls_accounting_and_goshen_reunion() {
        amen!(CHAPTER, 46);
        amen!(execute());
        amen!(total_souls_of_israel(), 70);
    }
}
