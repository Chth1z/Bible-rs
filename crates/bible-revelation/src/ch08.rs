//! Revelation Chapter 8 — The Seventh Seal, Golden Censer, and First Four Trumpets.
//!
//! Opening the seventh seal brings about half an hour of silence in heaven, the golden
//! censer elevates the prayers of all saints with incense, and the first four trumpets
//! strike exact one-third portions (`Fraction::OneThird`) of earth, sea, waters, and sky.

use alloc::vec::Vec;
use core::time::Duration;

pub const CHAPTER: u8 = 8;
pub const TITLE: &str = "The Seventh Seal, Golden Censer, and First Four Trumpets";
pub const PATTERN: &str =
    "Half-hour silence Duration / GoldenCenser prayer ascent / Fraction::OneThird strikes";

/// Revelation 8:1 — "There was silence in heaven about the space of half an hour."
pub const SILENCE_IN_HEAVEN: Duration = Duration::from_secs(30 * 60);

/// Exact proportional judgment fractions used across the Apocalypse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fraction {
    OneThird,
    TwoThirds,
    Whole,
}

impl Fraction {
    pub const fn ratio(self) -> (u8, u8) {
        match self {
            Self::OneThird => (1, 3),
            Self::TwoThirds => (2, 3),
            Self::Whole => (1, 1),
        }
    }

    pub const fn apply(self, total: u64) -> u64 {
        match self {
            Self::OneThird => total / 3,
            Self::TwoThirds => (total * 2) / 3,
            Self::Whole => total,
        }
    }
}

/// The golden censer bearing incense with the prayers of all saints (Rev 8:3–5).
#[derive(Debug)]
pub struct GoldenCenser {
    prayers: Vec<&'static str>,
    pub incense_mingled: bool,
    pub altar_fire_cast_to_earth: bool,
}

impl GoldenCenser {
    pub fn at_golden_altar() -> Self {
        Self {
            prayers: Vec::new(),
            incense_mingled: false,
            altar_fire_cast_to_earth: false,
        }
    }

    pub fn add_saint_prayer(&mut self, prayer: &'static str) {
        self.prayers.push(prayer);
    }

    pub fn ascend_and_cast_fire(&mut self) -> usize {
        self.incense_mingled = true;
        self.altar_fire_cast_to_earth = true;
        self.prayers.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrumpetJudgment {
    pub trumpet: u8,
    pub domain: &'static str,
    pub plague: &'static str,
    pub fraction: Fraction,
}

pub const fn first_four_trumpets() -> [TrumpetJudgment; 4] {
    [
        TrumpetJudgment {
            trumpet: 1,
            domain: "Trees and green grass",
            plague: "Hail and fire mingled with blood",
            fraction: Fraction::OneThird,
        },
        TrumpetJudgment {
            trumpet: 2,
            domain: "Sea, sea creatures, and ships",
            plague: "Great mountain burning with fire cast into the sea",
            fraction: Fraction::OneThird,
        },
        TrumpetJudgment {
            trumpet: 3,
            domain: "Rivers and fountains of waters",
            plague: "Great star named Wormwood turning waters bitter",
            fraction: Fraction::OneThird,
        },
        TrumpetJudgment {
            trumpet: 4,
            domain: "Sun, moon, and stars",
            plague: "Celestial lights smitten so a third of day and night are darkened",
            fraction: Fraction::OneThird,
        },
    ]
}

pub fn execute() -> bool {
    let mut censer = GoldenCenser::at_golden_altar();
    censer.add_saint_prayer("Thy kingdom come");
    censer.add_saint_prayer("How long, O Lord, holy and true?");
    let prayers_offered = censer.ascend_and_cast_fire();

    let trumpets = first_four_trumpets();
    let all_one_third = trumpets
        .iter()
        .all(|t| t.fraction == Fraction::OneThird && t.fraction.ratio() == (1, 3));

    SILENCE_IN_HEAVEN.as_secs() == 1_800
        && prayers_offered == 2
        && censer.incense_mingled
        && censer.altar_fire_cast_to_earth
        && all_one_third
        && Fraction::OneThird.apply(900) == 300
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seventh_seal_silence_censer_and_one_third_trumpets() {
        assert!(execute());
        let trumpets = first_four_trumpets();
        assert!(trumpets[2].plague.contains("Wormwood"));
        assert_eq!(Fraction::TwoThirds.apply(900), 600);
        assert_eq!(Fraction::Whole.ratio(), (1, 1));
    }
}
