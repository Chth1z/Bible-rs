//! # Book 36: Zephaniah — Day of the LORD, Pure Language, and the Humble Remnant
//!
//! Models the 3-chapter prophecy during the reign of King Josiah:
//! - Ch 1: Cosmic Day of the LORD sweeping the earth, searching Jerusalem with candles
//!   to expose those settled on their lees, and proving silver and gold powerless
//!   to ransom anyone in the day of wrath ([`ransom_day_of_wrath_with_wealth`]).
//! - Ch 2: Call to seek righteousness and meekness before the decree brings forth,
//!   plus [`FOUR_COMPASS_ORACLES`] spanning West, East, South, and North.
//! - Ch 3: Judgment on Jerusalem's corrupted offices, refining nations to a
//!   [`LipLanguage<PureSpeech>`] of one consent (Zeph 3:9), [`preserve_remnant`]
//!   retaining the meek and lowly via `Vec::retain`, and [`DivineSongOverZion`]
//!   celebrating Zephaniah 3:17 ("He will rejoice over thee with singing").

use alloc::vec::Vec;
use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 36;
pub const NAME: &str = "Zephaniah";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Day of the LORD wealth-ransom rejection / 4-compass oracles / Pure-language typestate / Vec::retain humble remnant / Singing Redeemer";

/// Zephaniah 2:3 — Urgent summons before the fierce anger of the LORD arrives.
pub const SEEK_MEEKNESS_CALL: &str =
    "Seek ye the LORD, all ye meek of the earth; seek righteousness, seek meekness";

/// Zephaniah 3:9 — Reversal of Babel's fractured pride into unified worship.
pub const PURE_LANGUAGE_PROMISE: &str = "For then will I turn to the people a pure language, that they may all call upon the name of the LORD, to serve him with one consent";

/// Zephaniah 3:17 — The Almighty delighting over His redeemed people in song.
pub const SINGING_REDEEMER: &str = "He will rejoice over thee with singing";

// --- Ch 1: Day of the LORD, Candle Search, and Worthless Wealth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandleSearchVerdict {
    HumbleAndWatchful,
    SettledOnLees,
    SyncretisticIdolater,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JerusalemResident {
    pub name: &'static str,
    pub swears_by_lord_and_malcham: bool,
    pub claims_lord_does_neither_good_nor_evil: bool,
}

impl JerusalemResident {
    /// Zephaniah 1:5, 12 — Searching Jerusalem with candles exposes both syncretism and complacency.
    pub const fn inspect_with_candles(&self) -> CandleSearchVerdict {
        if self.swears_by_lord_and_malcham {
            CandleSearchVerdict::SyncretisticIdolater
        } else if self.claims_lord_does_neither_good_nor_evil {
            CandleSearchVerdict::SettledOnLees
        } else {
            CandleSearchVerdict::HumbleAndWatchful
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WealthPowerlessInWrath {
    pub silver_offered: u64,
    pub gold_offered: u64,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOfWrathShelter {
    pub hidden_by_meekness: bool,
    pub reference: &'static str,
}

/// Zephaniah 1:18 — "Neither their silver nor their gold shall be able to deliver them
/// in the day of the LORD's wrath."
pub const fn ransom_day_of_wrath_with_wealth(
    silver: u64,
    gold: u64,
) -> Result<DayOfWrathShelter, WealthPowerlessInWrath> {
    Err(WealthPowerlessInWrath {
        silver_offered: silver,
        gold_offered: gold,
        reference: "Zephaniah 1:18",
    })
}

// --- Ch 2: Call to Meekness & Four-Compass-Point Oracles ---

/// Zephaniah 2:3 — Shelter is granted not to wealth, but to those seeking the LORD,
/// righteousness, and meekness.
pub const fn seek_shelter_in_meekness(
    seeks_lord: bool,
    seeks_righteousness: bool,
    seeks_meekness: bool,
) -> Option<DayOfWrathShelter> {
    if seeks_lord && seeks_righteousness && seeks_meekness {
        Some(DayOfWrathShelter {
            hidden_by_meekness: true,
            reference: "Zephaniah 2:3",
        })
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompassPoint {
    West,
    East,
    South,
    North,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NationOracle {
    pub direction: CompassPoint,
    pub nation: &'static str,
    pub judgment: &'static str,
}

/// Zephaniah 2:4-15 — Universal sovereignty radiating across all four points of the compass.
pub const FOUR_COMPASS_ORACLES: [NationOracle; 4] = [
    NationOracle {
        direction: CompassPoint::West,
        nation: "Philistia (Gaza, Ashkelon, Ashdod, Ekron)",
        judgment: "Sea coast turned to pastures for the remnant of Judah",
    },
    NationOracle {
        direction: CompassPoint::East,
        nation: "Moab and Ammon",
        judgment: "Reproach against the LORD's people ends like Sodom and Gomorrah",
    },
    NationOracle {
        direction: CompassPoint::South,
        nation: "Ethiopia (Cush)",
        judgment: "Slain by the sword of the LORD",
    },
    NationOracle {
        direction: CompassPoint::North,
        nation: "Assyria and Nineveh",
        judgment: "Boastful city reduced to a dry desolation",
    },
];

// --- Ch 3: Corrupted Offices, Pure Language Refinement, Humble Remnant, and Singing Joy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorruptedOffice {
    pub office: &'static str,
    pub charge: &'static str,
}

/// Zephaniah 3:3-4 — All four civic and sacred pillars of Jerusalem indicted.
pub const FOUR_CORRUPTED_OFFICES: [CorruptedOffice; 4] = [
    CorruptedOffice {
        office: "Princes",
        charge: "Roaring lions",
    },
    CorruptedOffice {
        office: "Judges",
        charge: "Evening wolves leaving no bones till the morrow",
    },
    CorruptedOffice {
        office: "Prophets",
        charge: "Light and treacherous persons",
    },
    CorruptedOffice {
        office: "Priests",
        charge: "Polluted the sanctuary and done violence to the law",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefiledSpeech;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PureSpeech;

/// Zephaniah 3:9 — Refining corrupted lips into a pure language serving with one consent.
#[derive(Debug, PartialEq, Eq)]
pub struct LipLanguage<State> {
    pub confession: &'static str,
    pub one_consent: bool,
    _state: PhantomData<State>,
}

impl LipLanguage<DefiledSpeech> {
    pub const fn prideful_lips() -> Self {
        Self {
            confession: "Boastful and divided speech",
            one_consent: false,
            _state: PhantomData,
        }
    }

    pub const fn refine_to_pure_language(self) -> LipLanguage<PureSpeech> {
        let _ = self.one_consent;
        LipLanguage {
            confession: PURE_LANGUAGE_PROMISE,
            one_consent: true,
            _state: PhantomData,
        }
    }
}

impl LipLanguage<PureSpeech> {
    pub const fn serves_with_one_consent(&self) -> bool {
        self.one_consent
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartPosture {
    ProudBoaster,
    MeekAndLowly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemnantCandidate {
    pub name: &'static str,
    pub posture: HeartPosture,
    pub trusts_in_lords_name: bool,
    pub speaks_deceit: bool,
}

impl RemnantCandidate {
    /// Zephaniah 3:11-13 — Afflicted and poor people trusting in the name of the LORD,
    /// free of proud haughtiness and deceitful tongues.
    pub const fn is_meek_and_lowly(&self) -> bool {
        matches!(self.posture, HeartPosture::MeekAndLowly)
            && self.trusts_in_lords_name
            && !self.speaks_deceit
    }
}

/// Zephaniah 3:11-13 — Removes proud boasters and deceitful speakers in place via `Vec::retain`,
/// preserving only the meek and lowly remnant who trust in the name of the LORD.
pub fn preserve_remnant(population: &mut Vec<RemnantCandidate>) {
    population.retain(RemnantCandidate::is_meek_and_lowly);
}

/// Zephaniah 3:14-20 — The King of Israel in Zion's midst singing over His restored people.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineSongOverZion {
    pub judgments_taken_away: bool,
    pub mighty_to_save: bool,
    pub quiets_in_love: bool,
    pub refrain: &'static str,
    pub gathers_lame_and_outcast: bool,
}

pub const fn sing_over_zion() -> DivineSongOverZion {
    DivineSongOverZion {
        judgments_taken_away: true,
        mighty_to_save: true,
        quiets_in_love: true,
        refrain: SINGING_REDEEMER,
        gathers_lame_and_outcast: true,
    }
}

/// Executes and verifies the full 3-chapter Zephaniah witness.
pub fn execute() -> BookWitness {
    let complacent = JerusalemResident {
        name: "Indifferent Merchant",
        swears_by_lord_and_malcham: false,
        claims_lord_does_neither_good_nor_evil: true,
    };
    let syncretist = JerusalemResident {
        name: "Baal Worshipper",
        swears_by_lord_and_malcham: true,
        claims_lord_does_neither_good_nor_evil: false,
    };
    let faithful = JerusalemResident {
        name: "Humble Seeker",
        swears_by_lord_and_malcham: false,
        claims_lord_does_neither_good_nor_evil: false,
    };

    let wealth_rejected = ransom_day_of_wrath_with_wealth(10_000, 5_000);
    let meek_shelter = seek_shelter_in_meekness(true, true, true);
    let pure_lips = LipLanguage::prideful_lips().refine_to_pure_language();

    let mut population = alloc::vec![
        RemnantCandidate {
            name: "Haughty Prince",
            posture: HeartPosture::ProudBoaster,
            trusts_in_lords_name: false,
            speaks_deceit: true,
        },
        RemnantCandidate {
            name: "Meek Widow",
            posture: HeartPosture::MeekAndLowly,
            trusts_in_lords_name: true,
            speaks_deceit: false,
        },
        RemnantCandidate {
            name: "Deceitful Scribe",
            posture: HeartPosture::MeekAndLowly,
            trusts_in_lords_name: true,
            speaks_deceit: true,
        },
        RemnantCandidate {
            name: "Lowly Shepherd",
            posture: HeartPosture::MeekAndLowly,
            trusts_in_lords_name: true,
            speaks_deceit: false,
        },
    ];
    preserve_remnant(&mut population);

    let song = sing_over_zion();

    let passed = complacent.inspect_with_candles() == CandleSearchVerdict::SettledOnLees
        && syncretist.inspect_with_candles() == CandleSearchVerdict::SyncretisticIdolater
        && faithful.inspect_with_candles() == CandleSearchVerdict::HumbleAndWatchful
        && wealth_rejected.is_err_and(|e| e.silver_offered == 10_000 && e.gold_offered == 5_000)
        && meek_shelter.is_some_and(|s| s.hidden_by_meekness)
        && seek_shelter_in_meekness(true, false, true).is_none()
        && SEEK_MEEKNESS_CALL.contains("meekness")
        && FOUR_COMPASS_ORACLES.len() == 4
        && FOUR_CORRUPTED_OFFICES.len() == 4
        && pure_lips.serves_with_one_consent()
        && pure_lips.confession == PURE_LANGUAGE_PROMISE
        && population.len() == 2
        && population[0].name == "Meek Widow"
        && population[1].name == "Lowly Shepherd"
        && song.judgments_taken_away
        && song.mighty_to_save
        && song.quiets_in_love
        && song.refrain == SINGING_REDEEMER
        && song.gathers_lame_and_outcast;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn zephaniah_witness_and_day_of_wrath() {
        let w = execute();
        amen!(w.id, 36);
        amen!(w.name, "Zephaniah");
        amen!(w.chapters_modeled, 3);
        amen!(w.passed);

        let err = ransom_day_of_wrath_with_wealth(u64::MAX, u64::MAX)
            .expect_err("silver and gold cannot deliver in the day of wrath");
        amen!(err.reference, "Zephaniah 1:18");

        amen!(seek_shelter_in_meekness(false, true, true).is_none());
        amen!(seek_shelter_in_meekness(true, true, false).is_none());
        let shelter = seek_shelter_in_meekness(true, true, true).expect("meekness finds shelter");
        amen!(shelter.hidden_by_meekness);
    }

    #[test]
    fn preserve_remnant_and_singing_redeemer() {
        let mut people = alloc::vec![
            RemnantCandidate {
                name: "Proud Boaster",
                posture: HeartPosture::ProudBoaster,
                trusts_in_lords_name: true,
                speaks_deceit: false,
            },
            RemnantCandidate {
                name: "Untrusting",
                posture: HeartPosture::MeekAndLowly,
                trusts_in_lords_name: false,
                speaks_deceit: false,
            },
            RemnantCandidate {
                name: "Meek Faithful",
                posture: HeartPosture::MeekAndLowly,
                trusts_in_lords_name: true,
                speaks_deceit: false,
            },
            RemnantCandidate {
                name: "Lying Tongue",
                posture: HeartPosture::MeekAndLowly,
                trusts_in_lords_name: true,
                speaks_deceit: true,
            },
        ];
        preserve_remnant(&mut people);
        amen!(people.len(), 1);
        amen!(people[0].name, "Meek Faithful");

        let pure = LipLanguage::prideful_lips().refine_to_pure_language();
        amen!(pure.serves_with_one_consent());

        let song = sing_over_zion();
        amen!(song.refrain, "He will rejoice over thee with singing");
        amen!(song.mighty_to_save);
        amen!(song.quiets_in_love);
    }
}
