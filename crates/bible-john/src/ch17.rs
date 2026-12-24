//! # John Chapter 17 — The High Priestly Prayer for Eternal Unity
//!
//! Models Jesus's intercessory prayer: eternal life as knowing the Father and the Son,
//! sanctification through the [`Word`] of truth, and believer unity anchored in the
//! single `'static` address of [`DIVINE_ESSENCE`] via `core::ptr::eq` (John 17:21).

use bible_core::{DIVINE_ESSENCE, DivinePerson, Essence, Father, Son, Word};

pub const CHAPTER: u8 = 17;
pub const TITLE: &str = "The High Priestly Prayer for Eternal Unity";
pub const PATTERN: &str =
    "Pointer-Identity Oneness (core::ptr::eq on &'static Essence) & Truth Sanctification";

pub const UNITY_PETITION: &str =
    "That they all may be one; as thou, Father, art in me, and I in thee";
pub const SANCTIFY_BY_TRUTH: &str = "Sanctify them through thy truth: thy word is truth";

#[derive(Debug, PartialEq, Eq)]
pub struct Believer {
    pub name: &'static str,
    pub sanctified_by_truth: bool,
    pub sanctifying_word: Option<Word>,
    pub grounded_in: &'static Essence,
}

impl Believer {
    pub const fn disciple(name: &'static str) -> Self {
        Self {
            name,
            sanctified_by_truth: false,
            sanctifying_word: None,
            grounded_in: &DIVINE_ESSENCE,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HighPriestlyPrayer {
    pub father: Father,
    pub son: Son,
    pub truth: Word,
}

impl HighPriestlyPrayer {
    pub const fn lift_eyes_to_heaven() -> Self {
        Self {
            father: Father,
            son: Son,
            truth: Word::LOGOS,
        }
    }

    /// John 17:3 — Eternal life is knowing the only true God and Jesus Christ whom He sent.
    pub fn eternal_life_knowledge(&self) -> (&'static str, &'static str) {
        (self.father.person_name(), self.son.person_name())
    }

    /// John 17:11, 21 — Distinct divine persons sharing one identical `'static` essence address.
    pub fn father_and_son_are_one(&self) -> bool {
        core::ptr::eq(self.father.essence(), self.son.essence())
    }

    /// John 17:17 — "Sanctify them through thy truth: thy word is truth."
    pub fn sanctify_through_truth(&self, believer: &mut Believer) {
        believer.sanctifying_word = Some(self.truth);
        believer.sanctified_by_truth = true;
    }

    /// John 17:20–23 — Present and future believers are made perfect in one.
    pub fn verify_unity(&self, believers: &[Believer]) -> bool {
        if believers.is_empty() || !self.father_and_son_are_one() {
            return false;
        }
        believers.iter().all(|b| {
            b.sanctified_by_truth
                && b.sanctifying_word == Some(self.truth)
                && core::ptr::eq(b.grounded_in, self.son.essence())
                && core::ptr::eq(b.grounded_in, self.father.essence())
        })
    }
}

pub fn execute() -> bool {
    let prayer = HighPriestlyPrayer::lift_eyes_to_heaven();
    let mut flock = [
        Believer::disciple("Simon Peter"),
        Believer::disciple("John"),
        Believer::disciple("Future Believers"),
    ];

    let before = prayer.verify_unity(&flock);
    for member in &mut flock {
        prayer.sanctify_through_truth(member);
    }

    !before
        && prayer.father_and_son_are_one()
        && prayer.verify_unity(&flock)
        && prayer.eternal_life_knowledge() == ("Father", "Son")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_priestly_prayer_anchors_believer_unity() {
        let prayer = HighPriestlyPrayer::lift_eyes_to_heaven();
        assert!(prayer.father_and_son_are_one());
        assert!(!prayer.verify_unity(&[]));

        let mut believers = [Believer::disciple("Andrew"), Believer::disciple("James")];
        assert!(!prayer.verify_unity(&believers));
        for b in &mut believers {
            prayer.sanctify_through_truth(b);
        }
        assert!(prayer.verify_unity(&believers));
        assert!(execute());
    }
}
