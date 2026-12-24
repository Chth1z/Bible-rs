//! Revelation 20: The Millennium, Crushing the Ancient Serpent, and the Great White Throne.
//!
//! - Binds the dragon in the bottomless pit for `1_000` years (Rev 20:1–3).
//! - Exports `crush_ancient_serpent`, fulfilling Genesis 3:15's exact `Prophecy<SeedOfWoman>`
//!   into `Fulfilled<SeedOfWoman>` at `"Revelation 20:10"`.
//! - Models Great White Throne judgment against the Book of Life (Rev 20:11–15).

use bible_core::{Fulfilled, Prophecy, SeedOfWoman};

pub const CHAPTER: u8 = 20;
pub const TITLE: &str = "The Millennium, Crushing the Serpent, and the Great White Throne";
pub const PATTERN: &str =
    "Cross-testament Prophecy<SeedOfWoman> -> Fulfilled, 1,000-year Abyss lock, Book of Life";

pub const MILLENNIUM_YEARS: u16 = 1_000;

/// Linear handle to the ancient dragon bound for the thousand years (Rev 20:2–3).
#[derive(Debug, PartialEq, Eq)]
pub struct AncientSerpent {
    pub identity: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BoundInAbyss {
    pub serpent_identity: &'static str,
    pub years_sealed: u16,
    pub can_deceive_nations: bool,
}

pub struct BottomlessPit;

impl BottomlessPit {
    pub const fn bind_for_millennium(serpent: AncientSerpent) -> BoundInAbyss {
        let AncientSerpent { identity } = serpent;
        BoundInAbyss {
            serpent_identity: identity,
            years_sealed: MILLENNIUM_YEARS,
            can_deceive_nations: false,
        }
    }
}

/// Cross-testament fulfillment of Genesis 3:15 ("it shall bruise thy head") at Revelation 20:10.
pub fn crush_ancient_serpent(prophecy: Prophecy<SeedOfWoman>) -> Fulfilled<SeedOfWoman> {
    prophecy.fulfill("Revelation 20:10")
}

/// The Book of Life opened before the Great White Throne (Rev 20:12, 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookOfLife<'a> {
    names: &'a [&'static str],
}

impl<'a> BookOfLife<'a> {
    pub const fn open(names: &'a [&'static str]) -> Self {
        Self { names }
    }

    pub fn contains(&self, soul: &str) -> bool {
        self.names.contains(&soul)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalVerdict {
    WrittenInBookOfLife,
    SecondDeath,
}

pub struct GreatWhiteThrone;

impl GreatWhiteThrone {
    pub fn judge(soul: &str, book_of_life: &BookOfLife<'_>) -> FinalVerdict {
        if book_of_life.contains(soul) {
            FinalVerdict::WrittenInBookOfLife
        } else {
            FinalVerdict::SecondDeath
        }
    }
}

pub fn execute() -> bool {
    let bound = BottomlessPit::bind_for_millennium(AncientSerpent {
        identity: "That old serpent, which is the Devil, and Satan",
    });
    let prophecy = Prophecy::<SeedOfWoman>::issue("Genesis 3:15", "It shall bruise thy head");
    let fulfilled = crush_ancient_serpent(prophecy);

    let book = BookOfLife::open(&["Abel", "Abraham", "Mary", "John"]);
    let redeemed = GreatWhiteThrone::judge("John", &book);
    let excluded = GreatWhiteThrone::judge("Unrepentant", &book);

    bound.years_sealed == MILLENNIUM_YEARS
        && !bound.can_deceive_nations
        && bound.serpent_identity.contains("old serpent")
        && fulfilled.issued_at == "Genesis 3:15"
        && fulfilled.fulfilled_at == "Revelation 20:10"
        && redeemed == FinalVerdict::WrittenInBookOfLife
        && excluded == FinalVerdict::SecondDeath
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_3_15_fulfilled_and_book_of_life_checked() {
        let oracle = Prophecy::<SeedOfWoman>::issue(
            "Genesis 3:15",
            "The seed of the woman shall bruise the serpent's head",
        );
        let proof = crush_ancient_serpent(oracle);
        assert_eq!(proof.issued_at, "Genesis 3:15");
        assert_eq!(proof.fulfilled_at, "Revelation 20:10");

        let bound = BottomlessPit::bind_for_millennium(AncientSerpent { identity: "Dragon" });
        assert_eq!(bound.years_sealed, 1_000);
        assert!(!bound.can_deceive_nations);

        let book = BookOfLife::open(&["Paul", "Stephen"]);
        assert_eq!(
            GreatWhiteThrone::judge("Stephen", &book),
            FinalVerdict::WrittenInBookOfLife
        );
        assert_eq!(
            GreatWhiteThrone::judge("Beast", &book),
            FinalVerdict::SecondDeath
        );
        assert!(execute());
    }
}
