//! Genesis 44 — The Silver Cup and Judah's Substitutionary Surety.
//!
//! Plants Joseph's silver cup in Benjamin's sack and models Judah's climactic
//! intercession via `core::mem::replace`, taking Benjamin's place as bondman.

use core::mem;

pub const CHAPTER: u8 = 44;
pub const TITLE: &str = "The Silver Cup: Judah Steps In via core::mem::replace";
pub const PATTERN: &str = "Substitutionary Surety Swap (core::mem::replace) and Intercession";

/// Joseph's silver cup planted in the youngest brother's sack (Genesis 44:2).
#[derive(Debug, PartialEq, Eq)]
pub struct SilverCup;

/// One brother's sack searched from eldest to youngest (Genesis 44:12).
#[derive(Debug)]
pub struct GrainSack {
    pub owner: &'static str,
    pub hidden_cup: Option<SilverCup>,
}

impl GrainSack {
    pub const fn ordinary(owner: &'static str) -> Self {
        Self {
            owner,
            hidden_cup: None,
        }
    }

    pub const fn with_planted_cup(owner: &'static str, cup: SilverCup) -> Self {
        Self {
            owner,
            hidden_cup: Some(cup),
        }
    }
}

/// Search sacks in birth order from eldest to youngest, returning the holder of the cup.
pub fn locate_silver_cup(sacks: &[GrainSack]) -> Option<&'static str> {
    sacks
        .iter()
        .find(|sack| sack.hidden_cup.is_some())
        .map(|sack| sack.owner)
}

/// Who stands condemned as bondman in Egypt (Genesis 44:17, 33).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bondman {
    Benjamin,
    Judah,
}

/// Active bondage decree over the holder of the silver cup.
#[derive(Debug, PartialEq, Eq)]
pub struct BondageDecree {
    pub captive: Bondman,
}

impl BondageDecree {
    pub const fn pronounce(captive: Bondman) -> Self {
        Self { captive }
    }

    /// "Let thy servant abide instead of the lad a bondman to my lord;
    /// and let the lad go up with his brethren" (Genesis 44:33).
    pub fn judah_substitute_for_benjamin(&mut self) -> Bondman {
        mem::replace(&mut self.captive, Bondman::Judah)
    }
}

pub fn execute() -> bool {
    let sacks = [
        GrainSack::ordinary("Reuben"),
        GrainSack::ordinary("Simeon"),
        GrainSack::ordinary("Levi"),
        GrainSack::ordinary("Judah"),
        GrainSack::with_planted_cup("Benjamin", SilverCup),
    ];

    let found_owner = locate_silver_cup(&sacks);
    let mut decree = BondageDecree::pronounce(Bondman::Benjamin);
    let freed_brother = decree.judah_substitute_for_benjamin();

    found_owner == Some("Benjamin")
        && freed_brother == Bondman::Benjamin
        && decree.captive == Bondman::Judah
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn cup_found_in_benjamins_sack_and_judah_replaces_him() {
        amen!(CHAPTER, 44);
        amen!(execute());

        let mut decree = BondageDecree::pronounce(Bondman::Benjamin);
        let released = decree.judah_substitute_for_benjamin();
        amen!(released, Bondman::Benjamin);
        amen!(decree.captive, Bondman::Judah);
    }
}
