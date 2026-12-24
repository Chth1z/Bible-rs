//! # Book 37: Haggai — Temple-First Priority, Latter Glory, and the Davidic Signet
//!
//! Models all four precisely dated prophetic oracles from the second year of King Darius (520 BC):
//! - Ch 1 (Month 6, Day 1): Temple-first priority validator ([`validate_temple_priority`] and
//!   `TryFrom<JudahPriorities>`) rejecting paneled houses while the Temple lies waste with
//!   `Err(BagWithHoles)`, followed by the stirred spirit of Zerubbabel, Joshua, and the remnant.
//! - Ch 2:1-9 (Month 7, Day 21): [`SecondTemple`] construction typestate ("Be strong and work")
//!   and custom [`Ord`] on [`TempleHouse`] proving the latter glory surpasses Solomon's former house.
//! - Ch 2:10-19 (Month 9, Day 24): Priestly Torah ruling on asymmetric ritual contagion
//!   ([`propagate_contact`]) and the blessing pivot ("From this day will I bless you").
//! - Ch 2:20-23 (Month 9, Day 24): Cosmic shaking and sealing Zerubbabel as the LORD's
//!   [`SignetRing`] linked to [`bible_core::DavidicThrone`].

use bible_core::{BookWitness, Covenant, DavidicThrone};
use core::cmp::Ordering;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 37;
pub const NAME: &str = "Haggai";
pub const CHAPTERS: u16 = 2;
pub const PATTERN: &str = "Temple-first BagWithHoles validator / Be-strong typestate / Latter > Former custom Ord / Asymmetric ritual contagion / Davidic signet";

pub const CONSIDER_YOUR_WAYS: &str = "Consider your ways";
pub const BE_STRONG_AND_WORK: &str =
    "Be strong, all ye people of the land, saith the LORD, and work: for I am with you";
pub const LATTER_GLORY_PROMISE: &str = "The glory of this latter house shall be greater than of the former, saith the LORD of hosts: and in this place will I give peace";

/// All four exact calendar dates in the second year of King Darius (520 BC).
pub const FOUR_ORACLE_DATES: [&str; 4] = [
    "Year 2 of Darius, Month 6, Day 1 (Haggai 1:1)",
    "Year 2 of Darius, Month 7, Day 21 (Haggai 2:1)",
    "Year 2 of Darius, Month 9, Day 24 — Priestly Ruling (Haggai 2:10)",
    "Year 2 of Darius, Month 9, Day 24 — Zerubbabel Signet (Haggai 2:20)",
];

// --- Oracle 1 (Ch 1): Temple-First Priority Validator & Stirred Spirit ---

/// Haggai 1:6 — Economic futility when citizens dwell in paneled houses while the Temple lies waste:
/// "He that earneth wages earneth wages to put it into a bag with holes."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BagWithHoles;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JudahPriorities {
    pub paneled_houses: bool,
    pub temple_rebuilt: bool,
    pub wood_brought_from_mountain: bool,
}

impl JudahPriorities {
    /// Haggai 1:4 — Dwelling in paneled houses while the LORD's house lies waste.
    pub const fn neglects_temple_for_luxury(&self) -> bool {
        self.paneled_houses && !self.temple_rebuilt
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HonoredHouse {
    pub lord_takes_pleasure: bool,
    pub lord_is_glorified: bool,
    pub harvest_blessed: bool,
}

/// Haggai 1:4-9 — Living in paneled houses while the LORD's house lies waste fails with
/// `Err(BagWithHoles)`. Building the house first restores divine pleasure and harvest.
pub const fn validate_temple_priority(
    paneled_houses: bool,
    temple_rebuilt: bool,
) -> Result<HonoredHouse, BagWithHoles> {
    if !temple_rebuilt {
        let _ = paneled_houses;
        Err(BagWithHoles)
    } else {
        Ok(HonoredHouse {
            lord_takes_pleasure: true,
            lord_is_glorified: true,
            harvest_blessed: true,
        })
    }
}

impl TryFrom<JudahPriorities> for HonoredHouse {
    type Error = BagWithHoles;

    fn try_from(priorities: JudahPriorities) -> Result<Self, Self::Error> {
        if !priorities.temple_rebuilt || !priorities.wood_brought_from_mountain {
            Err(BagWithHoles)
        } else {
            Ok(Self {
                lord_takes_pleasure: true,
                lord_is_glorified: true,
                harvest_blessed: true,
            })
        }
    }
}

/// Haggai 1:12-15 — Twenty-three days after the first oracle, the LORD stirs up the spirit
/// of governor, high priest, and remnant to obey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StirredRemnant {
    pub governor: &'static str,
    pub high_priest: &'static str,
    pub day_work_began: &'static str,
    pub feared_before_the_lord: bool,
}

pub const fn stir_spirit_of_remnant() -> StirredRemnant {
    StirredRemnant {
        governor: "Zerubbabel son of Shealtiel",
        high_priest: "Joshua son of Josedech",
        day_work_began: "Year 2 of Darius, Month 6, Day 24",
        feared_before_the_lord: true,
    }
}

// --- Oracle 2 (Ch 2:1-9): "Be Strong and Work" Typestate & Latter Glory > Former Glory ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LyingWaste;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveRebuild;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilledWithGlory;

/// Haggai 2:4-9 — Typestate advancing the Second Temple from ruins through courageous labor
/// to Messianic glory and peace.
#[derive(Debug, PartialEq, Eq)]
pub struct SecondTemple<State> {
    pub charge: &'static str,
    pub spirit_remains_among_you: bool,
    pub peace_given: bool,
    _state: PhantomData<State>,
}

impl SecondTemple<LyingWaste> {
    pub const fn in_ruins() -> Self {
        Self {
            charge: CONSIDER_YOUR_WAYS,
            spirit_remains_among_you: true,
            peace_given: false,
            _state: PhantomData,
        }
    }

    /// Haggai 2:4-5 — "Be strong... and work: for I am with you."
    pub const fn be_strong_and_work(self) -> SecondTemple<ActiveRebuild> {
        SecondTemple {
            charge: BE_STRONG_AND_WORK,
            spirit_remains_among_you: self.spirit_remains_among_you,
            peace_given: false,
            _state: PhantomData,
        }
    }
}

impl SecondTemple<ActiveRebuild> {
    /// Haggai 2:6-9 — The LORD shakes heavens and earth, the Desire of all nations comes,
    /// and this place is filled with glory and peace.
    pub const fn fill_with_latter_glory(self) -> SecondTemple<FilledWithGlory> {
        SecondTemple {
            charge: LATTER_GLORY_PROMISE,
            spirit_remains_among_you: self.spirit_remains_among_you,
            peace_given: true,
            _state: PhantomData,
        }
    }
}

impl SecondTemple<FilledWithGlory> {
    pub const fn has_peace_and_presence(&self) -> bool {
        self.peace_given && self.spirit_remains_among_you
    }
}

/// Haggai 2:3, 8-9 — Custom `Ord` ordering temples by Messianic presence and peace first,
/// and physical silver/gold second: thus `LATTER_HOUSE > FORMER_HOUSE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleHouse {
    pub era: &'static str,
    pub silver_and_gold_talents: u32,
    pub desire_of_all_nations_present: bool,
}

impl Ord for TempleHouse {
    fn cmp(&self, other: &Self) -> Ordering {
        self.desire_of_all_nations_present
            .cmp(&other.desire_of_all_nations_present)
            .then_with(|| {
                self.silver_and_gold_talents
                    .cmp(&other.silver_and_gold_talents)
            })
            .then_with(|| self.era.cmp(other.era))
    }
}

impl PartialOrd for TempleHouse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub const FORMER_HOUSE: TempleHouse = TempleHouse {
    era: "Solomon's First Temple",
    silver_and_gold_talents: 100_000,
    desire_of_all_nations_present: false,
};

pub const LATTER_HOUSE: TempleHouse = TempleHouse {
    era: "Zerubbabel's Restored Temple",
    silver_and_gold_talents: 500,
    desire_of_all_nations_present: true,
};

// --- Oracle 3 (Ch 2:10-19): Asymmetric Ritual Contagion & Blessing Pivot ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RitualState {
    HolyFlesh,
    CommonFood,
    UncleanByCorpse,
}

/// Haggai 2:12-13 — Priestly Torah ruling on asymmetric contagion:
/// contact with `UncleanByCorpse` defiles the target, whereas contact with
/// `HolyFlesh` never sanctifies `CommonFood`.
pub const fn propagate_contact(source: RitualState, target: RitualState) -> RitualState {
    match (source, target) {
        (RitualState::UncleanByCorpse, _) | (_, RitualState::UncleanByCorpse) => {
            RitualState::UncleanByCorpse
        }
        (_, status) => status,
    }
}

/// Haggai 2:18-19 — From the day the foundation of the LORD's temple is laid, blessing begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlessingPivot {
    pub foundation_laid: bool,
    pub seed_still_in_barn: bool,
    pub from_this_day_blessed: bool,
}

pub const fn pivot_to_blessing(foundation_laid: bool) -> BlessingPivot {
    BlessingPivot {
        foundation_laid,
        seed_still_in_barn: true,
        from_this_day_blessed: foundation_laid,
    }
}

// --- Oracle 4 (Ch 2:20-23): Shaking Kingdoms & Zerubbabel as Davidic Signet Ring ---

/// Haggai 2:23 — Reverses the plucked signet judgment of Jeremiah 22:24 and reaffirms
/// the messianic [`DavidicThrone`] through Zerubbabel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignetRing {
    pub servant: &'static str,
    pub kingdoms_overthrown: bool,
    pub covenant: Covenant<DavidicThrone>,
}

pub const fn make_zerubbabel_signet() -> SignetRing {
    SignetRing {
        servant: "Zerubbabel",
        kingdoms_overthrown: true,
        covenant: Covenant::establish("Haggai 2:23", "Chosen Signet Ring"),
    }
}

/// Executes and verifies the full 2-chapter Haggai witness.
pub fn execute() -> BookWitness {
    let misplaced = JudahPriorities {
        paneled_houses: true,
        temple_rebuilt: false,
        wood_brought_from_mountain: false,
    };
    let faithful = JudahPriorities {
        paneled_houses: false,
        temple_rebuilt: true,
        wood_brought_from_mountain: true,
    };
    let remnant = stir_spirit_of_remnant();
    let temple = SecondTemple::in_ruins()
        .be_strong_and_work()
        .fill_with_latter_glory();
    let pivot = pivot_to_blessing(true);
    let signet = make_zerubbabel_signet();

    let passed = FOUR_ORACLE_DATES.len() == 4
        && misplaced.neglects_temple_for_luxury()
        && validate_temple_priority(true, false) == Err(BagWithHoles)
        && validate_temple_priority(true, true)
            .is_ok_and(|h| h.lord_takes_pleasure && h.lord_is_glorified && h.harvest_blessed)
        && HonoredHouse::try_from(misplaced) == Err(BagWithHoles)
        && HonoredHouse::try_from(faithful).is_ok()
        && remnant.feared_before_the_lord
        && temple.has_peace_and_presence()
        && temple.charge == LATTER_GLORY_PROMISE
        && LATTER_HOUSE > FORMER_HOUSE
        && LATTER_HOUSE.silver_and_gold_talents < FORMER_HOUSE.silver_and_gold_talents
        && propagate_contact(RitualState::HolyFlesh, RitualState::CommonFood)
            == RitualState::CommonFood
        && propagate_contact(RitualState::UncleanByCorpse, RitualState::CommonFood)
            == RitualState::UncleanByCorpse
        && propagate_contact(RitualState::UncleanByCorpse, RitualState::HolyFlesh)
            == RitualState::UncleanByCorpse
        && pivot.from_this_day_blessed
        && !pivot_to_blessing(false).from_this_day_blessed
        && signet.servant == "Zerubbabel"
        && signet.kingdoms_overthrown
        && signet.covenant.reference == "Haggai 2:23";

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn haggai_witness_and_temple_priority() {
        let w = execute();
        amen!(w.id, 37);
        amen!(w.name, "Haggai");
        amen!(w.chapters_modeled, 2);
        amen!(w.passed);

        amen!(validate_temple_priority(true, false), Err(BagWithHoles));
        amen!(validate_temple_priority(false, false), Err(BagWithHoles));
        let ok = validate_temple_priority(true, true).expect("rebuilt temple restores blessing");
        amen!(ok.lord_takes_pleasure);
        amen!(ok.harvest_blessed);

        let neglect = JudahPriorities {
            paneled_houses: true,
            temple_rebuilt: false,
            wood_brought_from_mountain: false,
        };
        amen!(neglect.neglects_temple_for_luxury());
        amen!(HonoredHouse::try_from(neglect), Err(BagWithHoles));
    }

    #[test]
    fn latter_glory_asymmetric_contagion_and_signet() {
        amen!(LATTER_HOUSE > FORMER_HOUSE);
        amen!(LATTER_HOUSE.cmp(&FORMER_HOUSE), Ordering::Greater);
        amen!(FORMER_HOUSE.cmp(&LATTER_HOUSE), Ordering::Less);

        amen!(
            propagate_contact(RitualState::HolyFlesh, RitualState::CommonFood),
            RitualState::CommonFood
        );
        amen!(
            propagate_contact(RitualState::UncleanByCorpse, RitualState::CommonFood),
            RitualState::UncleanByCorpse
        );
        amen!(
            propagate_contact(RitualState::UncleanByCorpse, RitualState::HolyFlesh),
            RitualState::UncleanByCorpse
        );
        amen!(
            propagate_contact(RitualState::HolyFlesh, RitualState::HolyFlesh),
            RitualState::HolyFlesh
        );

        let rebuilt = SecondTemple::in_ruins().be_strong_and_work();
        amen!(rebuilt.charge, BE_STRONG_AND_WORK);
        let filled = rebuilt.fill_with_latter_glory();
        amen!(filled.has_peace_and_presence());

        let signet = make_zerubbabel_signet();
        amen!(signet.covenant.sign, "Chosen Signet Ring");
    }
}
