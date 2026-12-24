//! # Genesis Chapter 35 — Return to Bethel and the Twelve Sons of Israel
//!
//! Returning to Bethel, Jacob purges all strange gods and pagan earrings from his
//! household via `Vec::retain`, burying them beneath the oak at Shechem. God reaffirms
//! the Abrahamic covenant, Rachel bears Benjamin (renamed from *Ben-oni*) completing the
//! fixed `[Tribe; 12]` roster of Israel, and Isaac is buried by Esau and Jacob at age 180.

use alloc::vec;
use alloc::vec::Vec;
use bible_core::{AbrahamicPromise, Covenant};

pub const CHAPTER: u8 = 35;
pub const TITLE: &str = "Return to Bethel and the Twelve Sons of Israel";
pub const PATTERN: &str = "Vec::retain household idol purge & complete [Tribe; 12] fixed array";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseholdItem {
    ForeignIdol(&'static str),
    PaganEarring,
    CleanGarment,
    AltarStone,
}

impl HouseholdItem {
    pub const fn is_pure(&self) -> bool {
        matches!(self, Self::CleanGarment | Self::AltarStone)
    }
}

/// Genesis 35:2-4 — Purge every foreign idol and earring; returns count buried under the oak.
pub fn purge_foreign_idols(possessions: &mut Vec<HouseholdItem>) -> usize {
    let before = possessions.len();
    possessions.retain(HouseholdItem::is_pure);
    before - possessions.len()
}

/// Genesis 35:18 — Rachel names him "Ben-oni" (son of sorrow); Jacob calls him "Benjamin".
pub fn rename_at_ephrath(maternal_name: &str) -> &'static str {
    if maternal_name == "Ben-oni" {
        "Benjamin"
    } else {
        "Unknown"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tribe {
    pub birth_order: u8,
    pub name: &'static str,
    pub mother: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatriarchBurial {
    pub patriarch: &'static str,
    pub age_years: u16,
    pub buried_by: [&'static str; 2],
}

/// Complete roster of the twelve sons of Israel (Genesis 35:22-26).
pub fn twelve_sons_of_israel() -> [Tribe; 12] {
    [
        Tribe {
            birth_order: 1,
            name: "Reuben",
            mother: "Leah",
        },
        Tribe {
            birth_order: 2,
            name: "Simeon",
            mother: "Leah",
        },
        Tribe {
            birth_order: 3,
            name: "Levi",
            mother: "Leah",
        },
        Tribe {
            birth_order: 4,
            name: "Judah",
            mother: "Leah",
        },
        Tribe {
            birth_order: 5,
            name: "Dan",
            mother: "Bilhah",
        },
        Tribe {
            birth_order: 6,
            name: "Naphtali",
            mother: "Bilhah",
        },
        Tribe {
            birth_order: 7,
            name: "Gad",
            mother: "Zilpah",
        },
        Tribe {
            birth_order: 8,
            name: "Asher",
            mother: "Zilpah",
        },
        Tribe {
            birth_order: 9,
            name: "Issachar",
            mother: "Leah",
        },
        Tribe {
            birth_order: 10,
            name: "Zebulun",
            mother: "Leah",
        },
        Tribe {
            birth_order: 11,
            name: "Joseph",
            mother: "Rachel",
        },
        Tribe {
            birth_order: 12,
            name: rename_at_ephrath("Ben-oni"),
            mother: "Rachel",
        },
    ]
}

pub const fn bethel_covenant_reaffirmed() -> Covenant<AbrahamicPromise> {
    Covenant::establish("Genesis 35:10-12", "El-Bethel: Thy name shall be Israel")
}

pub const fn isaac_burial() -> PatriarchBurial {
    PatriarchBurial {
        patriarch: "Isaac",
        age_years: 180,
        buried_by: ["Esau", "Jacob"],
    }
}

pub fn execute() -> bool {
    let mut baggage = vec![
        HouseholdItem::ForeignIdol("Laban's Teraphim"),
        HouseholdItem::PaganEarring,
        HouseholdItem::CleanGarment,
        HouseholdItem::ForeignIdol("Shechem Idol"),
        HouseholdItem::AltarStone,
    ];
    let purged = purge_foreign_idols(&mut baggage);
    let tribes = twelve_sons_of_israel();
    let covenant = bethel_covenant_reaffirmed();
    let burial = isaac_burial();

    purged == 3
        && baggage.len() == 2
        && baggage.iter().all(HouseholdItem::is_pure)
        && tribes[11].name == "Benjamin"
        && tribes[11].birth_order == 12
        && covenant.reference == "Genesis 35:10-12"
        && burial.age_years == 180
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idol_purge_and_twelve_complete_tribes() {
        assert_eq!(CHAPTER, 35);
        assert!(execute());
        let tribes = twelve_sons_of_israel();
        let sum_orders: u8 = tribes.iter().map(|t| t.birth_order).sum();
        assert_eq!(sum_orders, 78);
        assert_eq!((tribes[0].name, tribes[11].name), ("Reuben", "Benjamin"));
        assert_eq!(isaac_burial().buried_by, ["Esau", "Jacob"]);
    }
}
