//! # John Chapter 2 — Sign #1: Wedding at Cana & Cleansing the Temple
//!
//! Models the first sign (`impl From<Water> for Wine`, upgrading `Ordinary -> BestReservedForLast`),
//! driving merchants from the Father's house, and the three-day Temple typestate of His body.

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

pub const CHAPTER: u8 = 2;
pub const TITLE: &str = "Wedding at Cana & Cleansing the Temple";
pub const PATTERN: &str =
    "Sign #1 From<Water> -> Wine (Ordinary -> BestReservedForLast) & 3-Day BodyTemple Typestate";

/// John 2:6–10 — Six stone waterpots filled to the brim become the finest wine reserved for last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VintageQuality {
    Ordinary,
    BestReservedForLast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Water {
    pub jars: u8,
}

impl Water {
    pub const fn filled_to_brim(jars: u8) -> Self {
        Self { jars }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wine {
    pub jars: u8,
    pub quality: VintageQuality,
}

impl Wine {
    pub const fn ordinary(jars: u8) -> Self {
        Self {
            jars,
            quality: VintageQuality::Ordinary,
        }
    }
}

impl From<Water> for Wine {
    fn from(water: Water) -> Self {
        Self {
            jars: water.jars,
            quality: VintageQuality::BestReservedForLast,
        }
    }
}

/// John 2:10 — Unlike earthly feasts, Cana upgrades from `Ordinary` to `BestReservedForLast`.
pub const fn is_cana_upgrade(first_served: VintageQuality, last_served: VintageQuality) -> bool {
    matches!(
        (first_served, last_served),
        (
            VintageQuality::Ordinary,
            VintageQuality::BestReservedForLast
        )
    )
}

/// John 2:13–17 — Cleansing the Temple courts of commerce, leaving only prayer and worship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourtActivity {
    PrayerAndWorship,
    MoneyChanging,
    SellingOxenAndSheep,
    SellingDoves,
}

pub fn cleanse_temple(court: &mut Vec<CourtActivity>) -> usize {
    let before = court.len();
    court.retain(|activity| *activity == CourtActivity::PrayerAndWorship);
    before - court.len()
}

/// John 2:19–21 — "Destroy this temple, and in three days I will raise it up."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Destroyed;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raised;

#[derive(Debug, PartialEq, Eq)]
pub struct BodyTemple<State> {
    pub days_elapsed: u8,
    _state: PhantomData<State>,
}

impl BodyTemple<Standing> {
    pub const fn incarnate() -> Self {
        Self {
            days_elapsed: 0,
            _state: PhantomData,
        }
    }
    pub const fn destroy(self) -> BodyTemple<Destroyed> {
        BodyTemple {
            days_elapsed: 0,
            _state: PhantomData,
        }
    }
}

impl BodyTemple<Destroyed> {
    pub const fn raise_in_three_days(self) -> BodyTemple<Raised> {
        BodyTemple {
            days_elapsed: 3,
            _state: PhantomData,
        }
    }
}

impl BodyTemple<Raised> {
    pub const fn is_raised_on_third_day(&self) -> bool {
        self.days_elapsed == 3
    }
}

pub fn execute() -> bool {
    let first = Wine::ordinary(2);
    let miracle_wine = Wine::from(Water::filled_to_brim(6));
    let cana_ok = miracle_wine.jars == 6 && is_cana_upgrade(first.quality, miracle_wine.quality);

    let mut court = vec![
        CourtActivity::PrayerAndWorship,
        CourtActivity::MoneyChanging,
        CourtActivity::SellingOxenAndSheep,
        CourtActivity::SellingDoves,
    ];
    let removed = cleanse_temple(&mut court);
    let temple_clean = removed == 3 && court == [CourtActivity::PrayerAndWorship];

    let raised = BodyTemple::incarnate().destroy().raise_in_three_days();
    cana_ok && temple_clean && raised.is_raised_on_third_day()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cana_miracle_and_temple_typestate_hold() {
        assert!(execute());
        let wine: Wine = Water::filled_to_brim(6).into();
        assert_eq!(wine.quality, VintageQuality::BestReservedForLast);
        assert!(!is_cana_upgrade(
            VintageQuality::BestReservedForLast,
            VintageQuality::Ordinary
        ));
        assert_eq!(
            BodyTemple::incarnate()
                .destroy()
                .raise_in_three_days()
                .days_elapsed,
            3
        );
    }
}
