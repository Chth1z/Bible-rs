//! # John Chapter 3 — Nicodemus at Night, John 3:16 & "He Must Increase"
//!
//! Models spiritual rebirth via the `BornOfFlesh -> BornOfSpirit` typestate, the gift of
//! `EternalLife` in John 3:16 (`Option<EternalLife>` via faith), and John the Baptist's
//! joyful humility: "He must increase, but I must decrease."

use core::marker::PhantomData;

pub const CHAPTER: u8 = 3;
pub const TITLE: &str = "Nicodemus, God So Loved the World & He Must Increase";
pub const PATTERN: &str =
    "Typestate BornOfFlesh -> BornOfSpirit, John 3:16 Option<EternalLife> & Humility Monotonicity";

/// John 3:3–6 — "That which is born of the flesh is flesh; and that which is born of the Spirit is spirit."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BornOfFlesh;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BornOfSpirit;

#[derive(Debug, PartialEq, Eq)]
pub struct Seeker<State> {
    pub name: &'static str,
    _state: PhantomData<State>,
}

impl Seeker<BornOfFlesh> {
    pub const fn visit_by_night(name: &'static str) -> Self {
        Self {
            name,
            _state: PhantomData,
        }
    }
    pub const fn can_see_kingdom(&self) -> bool {
        false
    }

    /// John 3:5 — Rebirth consumes the old fleshly state and yields a new `BornOfSpirit` type.
    pub const fn born_again_of_spirit(self) -> Seeker<BornOfSpirit> {
        Seeker {
            name: self.name,
            _state: PhantomData,
        }
    }
}

impl Seeker<BornOfSpirit> {
    pub const fn can_see_kingdom(&self) -> bool {
        true
    }
    pub const fn can_enter_kingdom(&self) -> bool {
        true
    }
}

/// John 3:16–18 — Eternal life granted through faith in the only begotten Son.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EternalLife {
    pub recipient: &'static str,
    pub condemned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GodSoLoved {
    pub gave_only_begotten_son: bool,
}

impl GodSoLoved {
    pub const THE_WORLD: Self = Self {
        gave_only_begotten_son: true,
    };

    pub const fn whosoever_believeth(
        &self,
        name: &'static str,
        believes_in_son: bool,
    ) -> Option<EternalLife> {
        if self.gave_only_begotten_son && believes_in_son {
            Some(EternalLife {
                recipient: name,
                condemned: false,
            })
        } else {
            None
        }
    }
}

/// John 3:30 — "He must increase, but I must decrease."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaptistHumility {
    pub christ_increase: u32,
    pub john_decrease: u32,
}

impl BaptistHumility {
    pub const fn at_aenon() -> Self {
        Self {
            christ_increase: 1,
            john_decrease: 10,
        }
    }

    pub fn advance(&mut self) {
        self.christ_increase = self.christ_increase.saturating_add(1);
        self.john_decrease = self.john_decrease.saturating_sub(1);
    }

    pub const fn exalts_bridegroom(&self) -> bool {
        self.christ_increase > self.john_decrease
    }
}

pub fn execute() -> bool {
    let nicodemus = Seeker::visit_by_night("Nicodemus");
    let blind_before = !nicodemus.can_see_kingdom();
    let reborn = nicodemus.born_again_of_spirit();
    let reborn_ok = blind_before && reborn.can_see_kingdom() && reborn.can_enter_kingdom();

    let saved = GodSoLoved::THE_WORLD.whosoever_believeth(reborn.name, true);
    let unbelieving = GodSoLoved::THE_WORLD.whosoever_believeth("Skeptic", false);
    let gospel_ok = saved.is_some_and(|life| !life.condemned) && unbelieving.is_none();

    let mut humility = BaptistHumility::at_aenon();
    for _ in 0..10 {
        humility.advance();
    }

    reborn_ok && gospel_ok && humility.exalts_bridegroom() && humility.john_decrease == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebirth_john_3_16_and_humility_hold() {
        assert!(execute());
        assert_eq!(
            GodSoLoved::THE_WORLD.whosoever_believeth("Believer", true),
            Some(EternalLife {
                recipient: "Believer",
                condemned: false
            })
        );
        let mut h = BaptistHumility::at_aenon();
        h.advance();
        assert_eq!((h.christ_increase, h.john_decrease), (2, 9));
    }
}
