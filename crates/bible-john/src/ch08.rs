//! # John Chapter 8 — Cast the First Stone, Light of the World & "Before Abraham Was, I AM"
//!
//! Models conscience-auditing accusers departing eldest to youngest, I AM #2 ("I am the light
//! of the world"), and Christ's `'static` eternal pre-existence outliving Abraham's `'a` lifetime.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use bible_core::{DIVINE_ESSENCE, Essence, Human};
use core::cmp::Reverse;

pub const CHAPTER: u8 = 8;
pub const TITLE: &str = "The First Stone, Light of the World & Before Abraham Was, I AM";
pub const PATTERN: &str =
    "Sin-Audit Eldest-to-Youngest Drop, I AM #2 Light & 'static Pre-Existence";

pub const I_AM_LIGHT_OF_THE_WORLD: &str = "I am the light of the world: he that followeth me shall not walk in darkness, but shall have the light of life.";

/// John 8:7–9 — Accusers are audited for sin and withdraw from the eldest unto the last.
#[derive(Debug)]
pub struct Accuser {
    pub person: Human,
    pub age: u8,
}

impl Accuser {
    pub fn with_record(name: &'static str, age: u8, sin: Option<&'static str>) -> Self {
        let mut person = Human::from_dust(name);
        if let Some(transgression) = sin {
            person.commit_sin("John 8:9", transgression);
        }
        Self { person, age }
    }

    pub fn may_cast_first_stone(&self) -> bool {
        !self.person.is_sinful()
    }
}

pub fn audit_accusers_eldest_first(
    mut accusers: Vec<Accuser>,
) -> (Vec<&'static str>, Vec<Accuser>) {
    accusers.sort_by_key(|accuser| Reverse(accuser.age));
    let mut departed = Vec::new();
    let mut remaining = Vec::new();
    for accuser in accusers {
        if accuser.may_cast_first_stone() {
            remaining.push(accuser);
        } else {
            departed.push(accuser.person.name);
        }
    }
    (departed, remaining)
}

pub const fn verdict_for_woman(remaining_accusers: usize) -> &'static str {
    if remaining_accusers == 0 {
        "Neither do I condemn thee: go, and sin no more."
    } else {
        "Let him that is without sin cast the first stone."
    }
}

/// John 8:12 — I AM #2: Following the Light guarantees walking in the light of life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkPath {
    Darkness,
    LightOfLife,
}

pub const fn follow_light(follows_christ: bool) -> WalkPath {
    if follows_christ {
        WalkPath::LightOfLife
    } else {
        WalkPath::Darkness
    }
}

/// John 8:58 — "Before Abraham was, I AM": Abraham carries temporal `'a`; Christ is `'static`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemporalContrast<'a> {
    pub abraham: &'a str,
    pub eternal_i_am: &'static Essence,
}

impl<'a> TemporalContrast<'a> {
    pub const fn testify(abraham: &'a str) -> Self {
        Self {
            abraham,
            eternal_i_am: &DIVINE_ESSENCE,
        }
    }
}

pub fn execute() -> bool {
    let accusers = vec![
        Accuser::with_record("Young Scribe", 31, Some("Hypocrisy")),
        Accuser::with_record("Eldest Pharisee", 72, Some("Pride")),
        Accuser::with_record("Middle Elder", 54, Some("Covetousness")),
    ];
    let (departed, remaining) = audit_accusers_eldest_first(accusers);
    let stone_ok = departed == ["Eldest Pharisee", "Middle Elder", "Young Scribe"]
        && remaining.is_empty()
        && verdict_for_woman(remaining.len()) == "Neither do I condemn thee: go, and sin no more.";

    let (named_abraham, eternal_outlives_abraham): (bool, &'static Essence) = {
        let local_abraham = String::from("Abraham");
        let contrast = TemporalContrast::testify(local_abraham.as_str());
        (contrast.abraham == "Abraham", contrast.eternal_i_am)
    };

    stone_ok
        && named_abraham
        && follow_light(true) == WalkPath::LightOfLife
        && core::ptr::eq(eternal_outlives_abraham, &DIVINE_ESSENCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accusers_light_and_preexistence_hold() {
        assert!(execute());
        assert_eq!(follow_light(false), WalkPath::Darkness);
        assert!(I_AM_LIGHT_OF_THE_WORLD.contains("light of the world"));
        let (departed, remaining) =
            audit_accusers_eldest_first(vec![Accuser::with_record("Sinless", 40, None)]);
        assert!(departed.is_empty());
        assert_eq!(remaining.len(), 1);
    }
}
