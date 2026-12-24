//! # Genesis Chapter 36 — Generations of Esau (Edom) and Early Edomite Kings
//!
//! Esau (Edom) separates from Jacob because their combined substance exceeds the land,
//! settling in Mount Seir. Genesis 36:31–39 records a structured lineage table of eight
//! non-hereditary kings who reigned in Edom *"before there reigned any king over the
//! children of Israel."*

use core::cmp::Ordering;

pub const CHAPTER: u8 = 36;
pub const TITLE: &str = "Generations of Esau and the Kings of Edom";
pub const PATTERN: &str =
    "Structured const [EdomKing; 8] lineage table with Ord chronology & pre-Israel invariant";

pub const ESAU_HOMELAND: &str = "Mount Seir";
pub const ESAU_FIVE_SONS: [&str; 5] = ["Eliphaz", "Reuel", "Jeush", "Jaalam", "Korah"];

/// A monarch of Edom from the canonical registry in Genesis 36:32–39.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdomKing {
    pub reign_order: u8,
    pub name: &'static str,
    pub father_or_land: &'static str,
    pub capital: &'static str,
}

impl Ord for EdomKing {
    fn cmp(&self, other: &Self) -> Ordering {
        self.reign_order
            .cmp(&other.reign_order)
            .then_with(|| self.name.cmp(other.name))
            .then_with(|| self.father_or_land.cmp(other.father_or_land))
            .then_with(|| self.capital.cmp(other.capital))
    }
}

impl PartialOrd for EdomKing {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The eight kings who reigned in Edom before any king reigned over Israel (Gen 36:31–39).
pub const EDOM_KINGS: [EdomKing; 8] = [
    EdomKing {
        reign_order: 1,
        name: "Bela",
        father_or_land: "Beor",
        capital: "Dinhabah",
    },
    EdomKing {
        reign_order: 2,
        name: "Jobab",
        father_or_land: "Zerah",
        capital: "Bozrah",
    },
    EdomKing {
        reign_order: 3,
        name: "Husham",
        father_or_land: "Temani",
        capital: "Teman",
    },
    EdomKing {
        reign_order: 4,
        name: "Hadad",
        father_or_land: "Bedad",
        capital: "Avith",
    },
    EdomKing {
        reign_order: 5,
        name: "Samlah",
        father_or_land: "Masrekah",
        capital: "Masrekah",
    },
    EdomKing {
        reign_order: 6,
        name: "Saul",
        father_or_land: "Rehoboth",
        capital: "Rehoboth",
    },
    EdomKing {
        reign_order: 7,
        name: "Baal-hanan",
        father_or_land: "Achbor",
        capital: "Edom",
    },
    EdomKing {
        reign_order: 8,
        name: "Hadar",
        father_or_land: "Pau",
        capital: "Pau",
    },
];

/// Monarchy timeline snapshot comparing Edom's early kings with Israel's pre-monarchic era.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonarchyEra {
    pub edom_kings: usize,
    pub israel_kings: usize,
}

impl MonarchyEra {
    pub const fn edom_precedes_israel(&self) -> bool {
        self.edom_kings > 0 && self.israel_kings == 0
    }
}

/// Verify the kings are listed in strictly ascending reign order via `Ord`.
pub fn is_chronological(kings: &[EdomKing]) -> bool {
    kings.windows(2).all(|pair| pair[0] < pair[1])
}

/// In Genesis 36:32–39, no king of Edom is succeeded by his own son (non-dynastic rule).
pub fn is_non_hereditary(kings: &[EdomKing]) -> bool {
    kings
        .windows(2)
        .all(|pair| pair[0].name != pair[1].father_or_land)
}

pub fn execute() -> bool {
    let era = MonarchyEra {
        edom_kings: EDOM_KINGS.len(),
        israel_kings: 0,
    };
    era.edom_precedes_israel()
        && is_chronological(&EDOM_KINGS)
        && is_non_hereditary(&EDOM_KINGS)
        && EDOM_KINGS[0].name == "Bela"
        && EDOM_KINGS[7].name == "Hadar"
        && ESAU_FIVE_SONS[0] == "Eliphaz"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edom_kings_predate_israel_monarchy_in_strict_order() {
        assert_eq!(CHAPTER, 36);
        assert!(execute());
        assert_eq!(EDOM_KINGS.len(), 8);
        assert_eq!(ESAU_HOMELAND, "Mount Seir");
        assert!(EDOM_KINGS[0] < EDOM_KINGS[3]);
        assert!(is_non_hereditary(&EDOM_KINGS));
    }
}
