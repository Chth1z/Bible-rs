//! Genesis 49 — Jacob's Prophetic Blessings over the Twelve Tribes of Israel.
//!
//! Uses a fixed-size `[Tribe; 12]` array, exhaustive pattern matching for every son's
//! deathbed oracle, and `bible_core::Prophecy<DavidicThrone>` for Judah's scepter until Shiloh.

use bible_core::{DavidicThrone, Prophecy};

pub const CHAPTER: u8 = 49;
pub const TITLE: &str = "The Twelve Tribes: The Sceptre Shall Not Depart from Judah";
pub const PATTERN: &str = "Fixed-Size [Tribe; 12], Exhaustive Oracle Match, and Shiloh Prophecy";

/// All twelve sons in the exact order Jacob blessed them in Genesis 49:3-27.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tribe {
    Reuben,
    Simeon,
    Levi,
    Judah,
    Zebulun,
    Issachar,
    Dan,
    Gad,
    Asher,
    Naphtali,
    Joseph,
    Benjamin,
}

/// Complete fixed-size roster of the twelve tribes of Israel.
pub const TWELVE_TRIBES: [Tribe; 12] = [
    Tribe::Reuben,
    Tribe::Simeon,
    Tribe::Levi,
    Tribe::Judah,
    Tribe::Zebulun,
    Tribe::Issachar,
    Tribe::Dan,
    Tribe::Gad,
    Tribe::Asher,
    Tribe::Naphtali,
    Tribe::Joseph,
    Tribe::Benjamin,
];

/// Prophetic oracle spoken by Jacob over a single tribe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribalBlessing {
    pub tribe: Tribe,
    pub oracle: &'static str,
    pub bears_sceptre: bool,
}

/// Pronounce Jacob's exhaustive deathbed blessing over a tribe (Genesis 49:3-27).
pub const fn pronounce_blessing(tribe: Tribe) -> TribalBlessing {
    let (oracle, bears_sceptre) = match tribe {
        Tribe::Reuben => ("Unstable as water, thou shalt not excel", false),
        Tribe::Simeon => ("Instruments of cruelty are in their habitations", false),
        Tribe::Levi => ("Divided in Jacob and scattered in Israel", false),
        Tribe::Judah => (
            "The sceptre shall not depart from Judah until Shiloh come",
            true,
        ),
        Tribe::Zebulun => ("A haven of ships at the haven of the sea", false),
        Tribe::Issachar => ("A strong ass couching down between two burdens", false),
        Tribe::Dan => ("A serpent by the way, judging his people", false),
        Tribe::Gad => (
            "A troop shall overcome him, but he shall overcome at the last",
            false,
        ),
        Tribe::Asher => (
            "Out of Asher his bread shall be fat, yielding royal dainties",
            false,
        ),
        Tribe::Naphtali => ("A hind let loose giving goodly words", false),
        Tribe::Joseph => (
            "A fruitful bough by a well whose branches run over the wall",
            false,
        ),
        Tribe::Benjamin => ("Shall ravin as a wolf and divide the spoil at night", false),
    };
    TribalBlessing {
        tribe,
        oracle,
        bears_sceptre,
    }
}

/// Pronounce all twelve blessings as a fixed-size array.
pub fn bless_all_twelve() -> [TribalBlessing; 12] {
    core::array::from_fn(|i| pronounce_blessing(TWELVE_TRIBES[i]))
}

/// The royal Messianic prophecy of Genesis 49:10 pointing to Shiloh and David's throne.
pub const fn shiloh_prophecy() -> Prophecy<DavidicThrone> {
    Prophecy::issue(
        "Genesis 49:10",
        "The sceptre shall not depart from Judah, nor a lawgiver from between his feet, until Shiloh come",
    )
}

pub fn execute() -> bool {
    let blessings = bless_all_twelve();
    let sceptre_bearers = blessings.iter().filter(|b| b.bears_sceptre).count();
    let judah = blessings.iter().find(|b| b.bears_sceptre);
    let prophecy = shiloh_prophecy();

    blessings[0].tribe == Tribe::Reuben
        && blessings[11].tribe == Tribe::Benjamin
        && sceptre_bearers == 1
        && matches!(judah, Some(b) if b.tribe == Tribe::Judah)
        && prophecy.issued_at == "Genesis 49:10"
        && prophecy.oracle.contains("Shiloh")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn twelve_tribes_blessed_and_judah_uniquely_holds_sceptre() {
        amen!(CHAPTER, 49);
        amen!(execute());
        let blessings = bless_all_twelve();
        amen!(blessings[3].tribe, Tribe::Judah);
        amen!(blessings[3].bears_sceptre);
        amen!(!blessings[10].bears_sceptre);
    }
}
