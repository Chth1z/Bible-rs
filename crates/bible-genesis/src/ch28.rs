//! # Genesis Chapter 28 — Jacob's Ladder at Bethel
//!
//! Resting at Luz with a stone for a pillow, Jacob beholds a stairway linking Earth and
//! Heaven with bidirectional angelic traffic. At dawn he transitions `Stone<Pillow>` into
//! an anointed `Stone<Pillar>`, renames the site `Bethel` ("House of God"), and binds
//! himself to a tenth-tithe vow.

use bible_core::{AbrahamicPromise, Covenant};
use core::marker::PhantomData;

pub const CHAPTER: u8 = 28;
pub const TITLE: &str = "Jacob's Ladder at Bethel";
pub const PATTERN: &str =
    "Typestate Stone<Pillow> -> Stone<Pillar>, bidirectional AngelTraffic & tenth-tithe vow";

#[derive(Debug, PartialEq, Eq)]
pub struct Pillow;
#[derive(Debug, PartialEq, Eq)]
pub struct Pillar;

/// A stone at Luz whose typestate shifts from resting pillow to anointed memorial pillar.
#[derive(Debug, PartialEq, Eq)]
pub struct Stone<Role> {
    pub site_name: &'static str,
    pub anointed_with_oil: bool,
    _role: PhantomData<Role>,
}

impl Stone<Pillow> {
    pub const fn lay_at_luz() -> Self {
        Self {
            site_name: "Luz",
            anointed_with_oil: false,
            _role: PhantomData,
        }
    }

    /// Genesis 28:18-19 — Set up the stone for a pillar, pour oil on it, and name it Bethel.
    pub const fn raise_and_anoint(self) -> Stone<Pillar> {
        Stone {
            site_name: "Bethel",
            anointed_with_oil: true,
            _role: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Realm {
    Earth,
    Heaven,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngelDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AngelTransit {
    pub direction: AngelDirection,
    pub origin: Realm,
    pub destination: Realm,
}

impl AngelTransit {
    pub const fn ascending() -> Self {
        Self {
            direction: AngelDirection::Ascending,
            origin: Realm::Earth,
            destination: Realm::Heaven,
        }
    }
    pub const fn descending() -> Self {
        Self {
            direction: AngelDirection::Descending,
            origin: Realm::Heaven,
            destination: Realm::Earth,
        }
    }
}

/// Genesis 28:12 — "And behold the angels of God ascending and descending on it."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JacobsLadder {
    pub transits: [AngelTransit; 4],
}

impl JacobsLadder {
    pub const fn dream_vision() -> Self {
        Self {
            transits: [
                AngelTransit::ascending(),
                AngelTransit::descending(),
                AngelTransit::ascending(),
                AngelTransit::descending(),
            ],
        }
    }

    pub fn is_bidirectional(&self) -> bool {
        let up = self
            .transits
            .iter()
            .any(|t| t.origin == Realm::Earth && t.destination == Realm::Heaven);
        let down = self
            .transits
            .iter()
            .any(|t| t.origin == Realm::Heaven && t.destination == Realm::Earth);
        up && down
    }
}

/// Genesis 28:22 — "Of all that thou shalt give me I will surely give the tenth unto thee."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitheVow {
    pub divisor: u64,
}

impl TitheVow {
    pub const fn tenth() -> Self {
        Self { divisor: 10 }
    }
    pub const fn compute_tithe(&self, provision: u64) -> u64 {
        provision / self.divisor
    }
}

pub const fn bethel_covenant() -> Covenant<AbrahamicPromise> {
    Covenant::establish("Genesis 28:13-15", "Anointed Pillar of Bethel")
}

pub fn execute() -> bool {
    let ladder = JacobsLadder::dream_vision();
    let pillar = Stone::lay_at_luz().raise_and_anoint();
    let covenant = bethel_covenant();
    ladder.is_bidirectional()
        && pillar.site_name == "Bethel"
        && pillar.anointed_with_oil
        && covenant.sign == "Anointed Pillar of Bethel"
        && TitheVow::tenth().compute_tithe(1_000) == 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bethel_pillar_ladder_and_tithe_vow() {
        assert_eq!(CHAPTER, 28);
        assert!(execute());
        let ladder = JacobsLadder::dream_vision();
        let up = ladder
            .transits
            .iter()
            .filter(|t| t.direction == AngelDirection::Ascending)
            .count();
        let down = ladder
            .transits
            .iter()
            .filter(|t| t.direction == AngelDirection::Descending)
            .count();
        assert_eq!((up, down), (2, 2));
        assert_eq!(TitheVow::tenth().compute_tithe(250), 25);
    }
}
