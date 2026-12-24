//! # John Chapter 16 — Spirit of Truth, Sorrow Turned to Joy & Overcoming the World
//!
//! Models the threefold conviction of the [`SpiritOfTruth`], consuming transformation of
//! [`Sorrow`] into [`IrrevocableJoy`] that no one can take away, and Christ overcoming
//! [`WorldTribulation`] into [`OvercomeVictory`] (John 16:33).

use bible_core::{DivinePerson, HolySpirit, Word};

pub const CHAPTER: u8 = 16;
pub const TITLE: &str = "The Spirit of Truth, Sorrow Turned to Joy, and Overcoming the World";
pub const PATTERN: &str =
    "Consuming Emotion Transform (Sorrow -> IrrevocableJoy) & Overcome Tribulation";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conviction {
    Sin,
    Righteousness,
    Judgment,
}

/// John 16:8, 13 — The Spirit of Truth convicting the world and guiding into all truth.
#[derive(Debug, Clone, Copy)]
pub struct SpiritOfTruth {
    pub spirit: HolySpirit,
}

impl SpiritOfTruth {
    pub const fn sent() -> Self {
        Self { spirit: HolySpirit }
    }

    pub const fn world_convictions(&self) -> [Conviction; 3] {
        [
            Conviction::Sin,
            Conviction::Righteousness,
            Conviction::Judgment,
        ]
    }

    pub fn guide_into_truth(&self, word: Word) -> (&'static str, &'static str) {
        (self.spirit.person_name(), word.0)
    }
}

/// John 16:20–21 — Grief consumed by move when the Lord is seen again.
#[derive(Debug, PartialEq, Eq)]
pub struct Sorrow {
    pub travail_hours: u8,
}

/// John 16:22 — Joy born from transformed sorrow; immutable against every theft attempt.
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct IrrevocableJoy {
    pub born_from_hours: u8,
    pub promise: &'static str,
    can_be_taken_away: bool,
}

impl Sorrow {
    pub const fn in_travail(hours: u8) -> Self {
        Self {
            travail_hours: hours,
        }
    }

    /// Consumes `Sorrow` by value: sorrow itself is turned into irrevocable joy.
    pub const fn turn_into_joy(self) -> IrrevocableJoy {
        IrrevocableJoy {
            born_from_hours: self.travail_hours,
            promise: "Your sorrow shall be turned into joy",
            can_be_taken_away: false,
        }
    }
}

impl IrrevocableJoy {
    pub const fn try_take_away(&self) -> Result<(), &'static str> {
        if self.can_be_taken_away {
            Ok(())
        } else {
            Err("Your joy no man taketh from you (John 16:22)")
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WorldTribulation {
    pub afflictions: u32,
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct OvercomeVictory {
    pub peace_in_christ: bool,
    pub tribulations_overcome: u32,
    pub cheer: &'static str,
}

/// John 16:33 — "In the world ye shall have tribulation: but be of good cheer; I have overcome the world."
pub const fn overcome_world(tribulation: WorldTribulation) -> OvercomeVictory {
    OvercomeVictory {
        peace_in_christ: true,
        tribulations_overcome: tribulation.afflictions,
        cheer: "Be of good cheer; I have overcome the world",
    }
}

pub fn execute() -> bool {
    let spirit = SpiritOfTruth::sent();
    let convictions = spirit.world_convictions();
    let (guide, truth) = spirit.guide_into_truth(Word::LOGOS);
    let joy = Sorrow::in_travail(3).turn_into_joy();
    let victory = overcome_world(WorldTribulation { afflictions: 7 });

    convictions
        == [
            Conviction::Sin,
            Conviction::Righteousness,
            Conviction::Judgment,
        ]
        && guide == "Holy Spirit"
        && truth == Word::LOGOS.0
        && joy.born_from_hours == 3
        && joy.try_take_away().is_err()
        && victory.peace_in_christ
        && victory.tribulations_overcome == 7
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spirit_joy_and_victory_invariants() {
        let spirit = SpiritOfTruth::sent();
        assert_eq!(spirit.world_convictions().len(), 3);
        let joy = Sorrow::in_travail(4).turn_into_joy();
        assert_eq!(joy.born_from_hours, 4);
        assert!(joy.try_take_away().is_err());

        let victory = overcome_world(WorldTribulation { afflictions: 10 });
        assert!(victory.peace_in_christ);
        assert_eq!(victory.cheer, "Be of good cheer; I have overcome the world");
        assert!(execute());
    }
}
