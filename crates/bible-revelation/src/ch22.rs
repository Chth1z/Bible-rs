//! Revelation 22: The River and Tree of Life Restored, Immutable Scroll, and Come, Lord Jesus.
//!
//! - Exports `restore_tree_of_life`, unlocking `bible_core::LockedTreeOfLife` (barred since
//!   Genesis 3:24) exclusively through `bible_core::Salvation`.
//! - Models the crystal-clear River of Water of Life and the 12-fruit Tree of Life whose
//!   leaves bring healing to the nations (Rev 22:1–2, 17).
//! - Protects the scroll behind an immutable `&'static str` with zero `&mut` access (Rev 22:18–19).

use crate::ch05::LambOfGod;
use alloc::vec;
use bible_core::{LockedTreeOfLife, Salvation, Sin, TreeOfLife};
use core::cmp::Ordering;

pub const CHAPTER: u8 = 22;
pub const TITLE: &str = "The River and Tree of Life Restored and Come, Lord Jesus";
pub const PATTERN: &str =
    "LockedTreeOfLife -> TreeOfLife unlock, immutable &'static scroll guard, Alpha & Omega";

pub const ALPHA_AND_OMEGA: (&str, &str) = ("Alpha", "Omega");
pub const FINAL_BENEDICTION: &str = "Even so, come, Lord Jesus. Amen.";

/// Cross-testament restoration of Eden's Tree of Life (Genesis 3:24 -> Revelation 22:2, 14).
pub fn restore_tree_of_life(locked: LockedTreeOfLife, salvation: &Salvation) -> TreeOfLife {
    locked.unlock_in_new_jerusalem(salvation)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiverOfWaterOfLife {
    pub clear_as_crystal: bool,
    pub proceeds_from_throne: bool,
}

impl RiverOfWaterOfLife {
    pub const fn flow_from_throne() -> Self {
        Self {
            clear_as_crystal: true,
            proceeds_from_throne: true,
        }
    }

    pub const fn drink_freely(&self) -> &'static str {
        "Whosoever will, let him take the water of life freely"
    }
}

/// Restored Tree of Life bearing 12 monthly fruits with leaves for healing the nations (Rev 22:2).
#[derive(Debug, PartialEq, Eq)]
pub struct RestoredEden {
    pub tree: TreeOfLife,
    pub leaves_for_healing_of_nations: bool,
}

impl RestoredEden {
    pub fn enter(locked: LockedTreeOfLife, salvation: &Salvation) -> Self {
        Self {
            tree: restore_tree_of_life(locked, salvation),
            leaves_for_healing_of_nations: true,
        }
    }

    pub const fn monthly_fruit_varieties(&self) -> u8 {
        self.tree.twelve_manner_of_fruits
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollViolation {
    AddedToProphecy,
    TakenAwayFromProphecy,
    AlteredWords,
}

/// Immutable closing prophecy scroll — exposes only `&'static str`, never `&mut` (Rev 22:18–19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProphecyScroll {
    words: &'static str,
}

impl ProphecyScroll {
    pub const fn canon() -> Self {
        Self {
            words: FINAL_BENEDICTION,
        }
    }

    pub const fn alpha_and_omega(&self) -> (&'static str, &'static str) {
        ALPHA_AND_OMEGA
    }

    pub const fn read(&self) -> &'static str {
        self.words
    }

    pub fn verify_unchanged(&self, candidate: &str) -> Result<&'static str, ScrollViolation> {
        if candidate == self.words {
            return Ok(self.words);
        }
        match candidate.len().cmp(&self.words.len()) {
            Ordering::Greater => Err(ScrollViolation::AddedToProphecy),
            Ordering::Less => Err(ScrollViolation::TakenAwayFromProphecy),
            Ordering::Equal => Err(ScrollViolation::AlteredWords),
        }
    }
}

pub fn execute() -> bool {
    let locked = TreeOfLife::in_eden().bar_with_flaming_sword();
    let salvation = Salvation::from_atonement(
        LambOfGod::slain_yet_standing(),
        vec![Sin::new("Genesis 3:6", "The Fall")],
    );
    let garden = RestoredEden::enter(locked, &salvation);
    let river = RiverOfWaterOfLife::flow_from_throne();
    let scroll = ProphecyScroll::canon();

    garden.monthly_fruit_varieties() == 12
        && garden.leaves_for_healing_of_nations
        && river.clear_as_crystal
        && river.proceeds_from_throne
        && river.drink_freely().contains("water of life freely")
        && scroll.alpha_and_omega() == ("Alpha", "Omega")
        && scroll.verify_unchanged(FINAL_BENEDICTION).is_ok()
        && scroll
            .verify_unchanged("Even so, come, Lord Jesus. Amen. Extra")
            .is_err()
        && scroll.read() == FINAL_BENEDICTION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salvation_unlocks_tree_of_life_and_scroll_forbids_mutation() {
        let locked = TreeOfLife::in_eden().bar_with_flaming_sword();
        let salvation = Salvation::from_atonement(
            LambOfGod::slain_yet_standing(),
            vec![Sin::new("Genesis 3:6", "Disobedience")],
        );
        let restored = restore_tree_of_life(locked, &salvation);
        assert_eq!(restored.twelve_manner_of_fruits, 12);

        let scroll = ProphecyScroll::canon();
        assert_eq!(
            scroll.verify_unchanged(FINAL_BENEDICTION),
            Ok(FINAL_BENEDICTION)
        );
        assert_eq!(
            scroll.verify_unchanged("Even so, come, Lord Jesus. Amen. +1"),
            Err(ScrollViolation::AddedToProphecy)
        );
        assert_eq!(
            scroll.verify_unchanged("Even so, come"),
            Err(ScrollViolation::TakenAwayFromProphecy)
        );
        assert!(execute());
    }
}
