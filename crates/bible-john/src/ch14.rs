//! # John Chapter 14 — Many Mansions, the Way/Truth/Life & the Paraclete
//!
//! Models prepared mansions in the Father's house, the sixth `I AM` declaration
//! ([`WayTruthLife`]) as the exclusive capability granting [`AccessToFather`], and the
//! promised [`Paraclete`] (Holy Spirit) who abides forever and brings Christ's peace.

use alloc::vec::Vec;
use bible_core::{DIVINE_ESSENCE, DivinePerson, Father, HolySpirit, Son, Word};

pub const CHAPTER: u8 = 14;
pub const TITLE: &str = "Many Mansions, I AM the Way, and the Promised Paraclete";
pub const PATTERN: &str =
    "Exclusive Capability Token (WayTruthLife -> AccessToFather) & Abiding Paraclete";

/// I AM #6 — John 14:6.
pub const I_AM_SIXTH: &str = "I am the way, the truth, and the life";

#[derive(Debug, PartialEq, Eq)]
pub struct Mansion {
    pub prepared_for: &'static str,
}

#[derive(Debug)]
pub struct FathersHouse {
    pub father: Father,
    mansions: Vec<Mansion>,
}

impl FathersHouse {
    pub const fn open() -> Self {
        Self {
            father: Father,
            mansions: Vec::new(),
        }
    }

    pub fn mansion_count(&self) -> usize {
        self.mansions.len()
    }

    pub fn has_place_for(&self, believer: &str) -> bool {
        self.mansions.iter().any(|m| m.prepared_for == believer)
    }
}

/// Proof of reconciliation to the Father, constructible solely via [`WayTruthLife`].
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct AccessToFather {
    pub mediator: &'static str,
    pub essence_name: &'static str,
    pub mansions_prepared: usize,
}

/// John 14:6 — "No man cometh unto the Father, but by me."
#[derive(Debug, Clone, Copy)]
pub struct WayTruthLife {
    pub son: Son,
}

impl WayTruthLife {
    pub const fn christ() -> Self {
        Self { son: Son }
    }

    /// John 14:2–3 — "I go to prepare a place for you."
    pub fn prepare_mansion(&self, house: &mut FathersHouse, believer: &'static str) {
        house.mansions.push(Mansion {
            prepared_for: believer,
        });
    }

    /// John 14:6, 9–10 — Grants access to the Father through the Son of the same essence.
    pub fn come_to_father(&self, house: &FathersHouse) -> AccessToFather {
        debug_assert!(core::ptr::eq(self.son.essence(), house.father.essence()));
        AccessToFather {
            mediator: self.son.person_name(),
            essence_name: house.father.essence().name,
            mansions_prepared: house.mansion_count(),
        }
    }
}

/// John 14:16–17, 26 — The Comforter (Paraclete), the Spirit of Truth abiding forever.
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct Paraclete {
    pub person: &'static str,
    pub abides_forever: bool,
    pub teaching_word: Word,
}

impl Paraclete {
    pub fn promised_by_father(spirit: &HolySpirit, word: Word) -> Self {
        Self {
            person: spirit.person_name(),
            abides_forever: true,
            teaching_word: word,
        }
    }

    pub const fn legacy_of_peace(&self) -> &'static str {
        "Peace I leave with you, my peace I give unto you"
    }
}

pub fn execute() -> bool {
    let mut house = FathersHouse::open();
    let way = WayTruthLife::christ();
    for disciple in ["Thomas", "Philip", "Peter", "John"] {
        way.prepare_mansion(&mut house, disciple);
    }
    let access = way.come_to_father(&house);
    let paraclete = Paraclete::promised_by_father(&HolySpirit, Word::LOGOS);

    house.has_place_for("Thomas")
        && access.mediator == "Son"
        && access.essence_name == DIVINE_ESSENCE.name
        && access.mansions_prepared == 4
        && paraclete.person == "Holy Spirit"
        && paraclete.abides_forever
        && paraclete.teaching_word == Word::LOGOS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mansions_access_and_paraclete_invariants() {
        let mut house = FathersHouse::open();
        let way = WayTruthLife::christ();
        way.prepare_mansion(&mut house, "Mary");
        assert_eq!(house.mansion_count(), 1);

        let access = way.come_to_father(&house);
        assert_eq!(access.essence_name, DIVINE_ESSENCE.name);

        let comforter = Paraclete::promised_by_father(&HolySpirit, Word::LOGOS);
        assert!(comforter.abides_forever);
        assert_eq!(
            comforter.legacy_of_peace(),
            "Peace I leave with you, my peace I give unto you"
        );
        assert!(execute());
    }
}
