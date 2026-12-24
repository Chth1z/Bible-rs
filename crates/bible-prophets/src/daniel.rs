//! # Book 27: Daniel (12 Chapters)
//!
//! Handcrafted `#![no_std]` model of all 12 chapters of Daniel:
//! - Ch 1: 10-day pulse-and-water dietary test proving 10x greater wisdom than Babylon's magicians.
//! - Ch 2: Nebuchadnezzar's 4-empire statue (Gold Babylon, Silver Medo-Persia, Bronze Greece,
//!   Iron/Clay Rome) shattered by the Stone cut without hands into an eternal mountain kingdom.
//! - Ch 3: Sevenfold Fiery Furnace (`cast_in: 3`, `persons_seen: 4`, no singed hair, no fire smell).
//! - Ch 4: Nebuchadnezzar humbled for 7 times (`Prideful` -> `BeastLikeExile` -> `RestoredKing`).
//! - Ch 5: Structured Aramaic wall-writing parser (`MENE, MENE, TEKEL, UPHARSIN` -> `BelshazzarVerdict`).
//! - Ch 6: Sealed Lions' Den survival via `AngelShutLionsMouths` with zero hurt because innocence was found.
//! - Ch 7–11: Four Beasts, Ancient of Days & Son of Man eternal dominion, Ram & Goat (2,300 evenings/mornings),
//!   Seventy Weeks (`70 * 7 = 490` years) timeline, and 21-day spiritual conflict with Michael.
//! - Ch 12: Resurrection from the dust and the wise shining like the stars of heaven forever.

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Prophecy};

pub const BOOK_ID: u8 = 27;
pub const NAME: &str = "Daniel";
pub const CHAPTERS: u16 = 12;
pub const PATTERN: &str = "4-empire Stone smash / Sevenfold Furnace / 7-times Humbling typestate / MENE TEKEL parser / 70x7 timeline";

pub const SEVENTY_WEEKS: u16 = 70;
pub const YEARS_PER_WEEK: u16 = 7;
pub const SEVENTY_WEEKS_YEARS: u16 = SEVENTY_WEEKS * YEARS_PER_WEEK;

// --- Chapter 1: 10-Day Pulse-and-Water Test ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DietChoice {
    RoyalDaintiesAndWine,
    PulseAndWater,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DietaryOutcome {
    pub days_tested: u8,
    pub fairer_countenance: bool,
    pub wisdom_multiplier: u8,
    pub companions: [&'static str; 4],
}

/// Daniel 1:8–20 — Proves Daniel, Hananiah, Mishael, and Azariah 10x wiser after 10 days.
pub const fn ten_day_dietary_test(
    choice: DietChoice,
    days: u8,
) -> Result<DietaryOutcome, &'static str> {
    if !matches!(choice, DietChoice::PulseAndWater) {
        return Err("Daniel 1:8 — Daniel purposed in his heart not to defile himself");
    }
    if days != 10 {
        return Err("Daniel 1:12 — Prove thy servants ten days with pulse and water");
    }
    Ok(DietaryOutcome {
        days_tested: days,
        fairer_countenance: true,
        wisdom_multiplier: 10,
        companions: ["Daniel", "Hananiah", "Mishael", "Azariah"],
    })
}

// --- Chapter 2: Nebuchadnezzar's 4-Empire Statue & Stone Cut Without Hands ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatueMetal {
    Gold,
    Silver,
    Bronze,
    IronAndClay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Empire {
    Babylon,
    MedoPersia,
    Greece,
    Rome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatueTier {
    pub metal: StatueMetal,
    pub empire: Empire,
    pub body_part: &'static str,
}

pub const FOUR_EMPIRE_STATUE: [StatueTier; 4] = [
    StatueTier {
        metal: StatueMetal::Gold,
        empire: Empire::Babylon,
        body_part: "Head",
    },
    StatueTier {
        metal: StatueMetal::Silver,
        empire: Empire::MedoPersia,
        body_part: "Breast and arms",
    },
    StatueTier {
        metal: StatueMetal::Bronze,
        empire: Empire::Greece,
        body_part: "Belly and thighs",
    },
    StatueTier {
        metal: StatueMetal::IronAndClay,
        empire: Empire::Rome,
        body_part: "Legs of iron, feet of iron and clay",
    },
];

#[derive(Debug, PartialEq, Eq)]
pub struct StoneCutWithoutHands;

#[derive(Debug, PartialEq, Eq)]
pub struct EternalMountainKingdom {
    pub empires_shattered: u8,
    pub fills_whole_earth: bool,
    pub stands_forever: bool,
}

impl StoneCutWithoutHands {
    /// Daniel 2:34–45 — Consumes the 4-empire statue by value and becomes an eternal mountain.
    pub const fn shatter_statue(self, statue: [StatueTier; 4]) -> EternalMountainKingdom {
        let [_, _, _, _] = statue;
        EternalMountainKingdom {
            empires_shattered: 4,
            fills_whole_earth: true,
            stands_forever: true,
        }
    }
}

// --- Chapter 3: Sevenfold Fiery Furnace ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FurnaceOutcome {
    pub cast_in: u8,
    pub persons_seen: u8,
    pub hair_singed: bool,
    pub smell_of_fire: bool,
}

/// Daniel 3:16–27 — Three faithful Hebrew exiles cast into a 7x heated furnace walk with a Fourth.
pub const fn enter_fiery_furnace(
    refused_golden_image: bool,
    heat_multiplier: u8,
) -> Result<FurnaceOutcome, &'static str> {
    if !refused_golden_image {
        return Err("Daniel 3:18 — Shadrach, Meshach, and Abed-nego refused to bow");
    }
    if heat_multiplier != 7 {
        return Err("Daniel 3:19 — Furnace was heated one seven times more than wont");
    }
    Ok(FurnaceOutcome {
        cast_in: 3,
        persons_seen: 4,
        hair_singed: false,
        smell_of_fire: false,
    })
}

// --- Chapter 4: Nebuchadnezzar Humbled for Seven Times ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prideful;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeastLikeExile;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoredKing;

#[derive(Debug, PartialEq, Eq)]
pub struct Nebuchadnezzar<State> {
    pub times_humbled: u8,
    pub acknowledges_heaven_rules: bool,
    _state: PhantomData<State>,
}

impl Nebuchadnezzar<Prideful> {
    pub const fn over_great_babylon() -> Self {
        Self {
            times_humbled: 0,
            acknowledges_heaven_rules: false,
            _state: PhantomData,
        }
    }

    /// Daniel 4:30–33 — Driven from men until seven times pass over him.
    pub const fn driven_into_fields(self) -> Nebuchadnezzar<BeastLikeExile> {
        Nebuchadnezzar {
            times_humbled: 0,
            acknowledges_heaven_rules: false,
            _state: PhantomData,
        }
    }
}

impl Nebuchadnezzar<BeastLikeExile> {
    pub fn pass_one_time(&mut self) {
        self.times_humbled = self.times_humbled.saturating_add(1);
    }

    /// Daniel 4:34–37 — Reason and kingdom return only after all seven times pass.
    pub const fn lift_eyes_to_heaven(self) -> Result<Nebuchadnezzar<RestoredKing>, Self> {
        if self.times_humbled < 7 {
            return Err(self);
        }
        Ok(Nebuchadnezzar {
            times_humbled: self.times_humbled,
            acknowledges_heaven_rules: true,
            _state: PhantomData,
        })
    }
}

// --- Chapter 5: Aramaic Wall-Writing Parser ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AramaicWord {
    Mene,
    Tekel,
    Upharsin,
    Peres,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallWritingError {
    EmptyInscription,
    UnknownWord,
    UnexpectedSequence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BelshazzarVerdict {
    pub mene_count: u8,
    pub numbered_and_finished: bool,
    pub weighed_and_wanting: bool,
    pub kingdom_divided_to: [&'static str; 2],
    pub reference: &'static str,
}

/// Daniel 5:25–28 — Tokenizes and parses the Aramaic wall inscription into [`BelshazzarVerdict`].
pub fn parse_wall_writing(inscription: &str) -> Result<BelshazzarVerdict, WallWritingError> {
    let mut words = Vec::new();
    for token in inscription
        .split([',', ' ', '\t', '\r', '\n'])
        .filter(|tok| !tok.is_empty())
    {
        let word = if token.eq_ignore_ascii_case("MENE") {
            AramaicWord::Mene
        } else if token.eq_ignore_ascii_case("TEKEL") {
            AramaicWord::Tekel
        } else if token.eq_ignore_ascii_case("UPHARSIN") {
            AramaicWord::Upharsin
        } else if token.eq_ignore_ascii_case("PERES") {
            AramaicWord::Peres
        } else {
            return Err(WallWritingError::UnknownWord);
        };
        words.push(word);
    }
    if words.is_empty() {
        return Err(WallWritingError::EmptyInscription);
    }
    match words.as_slice() {
        [
            AramaicWord::Mene,
            AramaicWord::Mene,
            AramaicWord::Tekel,
            AramaicWord::Upharsin | AramaicWord::Peres,
        ] => Ok(BelshazzarVerdict {
            mene_count: 2,
            numbered_and_finished: true,
            weighed_and_wanting: true,
            kingdom_divided_to: ["Medes", "Persians"],
            reference: "Daniel 5:25-28",
        }),
        _ => Err(WallWritingError::UnexpectedSequence),
    }
}

// --- Chapter 6: Sealed Lions' Den Survival ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AngelShutLionsMouths {
    pub mouths_shut: bool,
    pub innocence_found: bool,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LionsDenOutcome {
    pub prayers_per_day: u8,
    pub stone_sealed_with_signet: bool,
    pub angel: AngelShutLionsMouths,
    pub hurt_found: u8,
}

/// Daniel 6:10–23 — Thrice-daily prayer leads to angelic protection and zero hurt.
pub const fn survive_lions_den(
    prayers_per_day: u8,
    innocent: bool,
) -> Result<LionsDenOutcome, &'static str> {
    if prayers_per_day < 3 || !innocent {
        return Err("Daniel 6:22 — Deliverance attested because innocency was found before God");
    }
    Ok(LionsDenOutcome {
        prayers_per_day,
        stone_sealed_with_signet: true,
        angel: AngelShutLionsMouths {
            mouths_shut: true,
            innocence_found: true,
            reference: "Daniel 6:22",
        },
        hurt_found: 0,
    })
}

// --- Chapters 7–11: Four Beasts, Son of Man, Seventy Weeks & Spiritual Warfare ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeaBeast {
    WingedLion,
    LopsidedBear,
    FourHeadedLeopard,
    TenHornedDread,
}

pub const FOUR_BEASTS: [SeaBeast; 4] = [
    SeaBeast::WingedLion,
    SeaBeast::LopsidedBear,
    SeaBeast::FourHeadedLeopard,
    SeaBeast::TenHornedDread,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AncientOfDays;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SonOfMan;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EternalDominion {
    pub everlasting: bool,
    pub indestructible: bool,
    pub all_nations_serve: bool,
}

impl AncientOfDays {
    /// Daniel 7:13–14 — Confers everlasting dominion upon one like the Son of Man.
    pub const fn confer_dominion(
        &self,
        _recipient: SonOfMan,
    ) -> (EternalDominion, Prophecy<EternalDominion>) {
        (
            EternalDominion {
                everlasting: true,
                indestructible: true,
                all_nations_serve: true,
            },
            Prophecy::issue(
                "Daniel 7:14",
                "His dominion is an everlasting dominion, which shall not pass away",
            ),
        )
    }
}

/// Daniel 8 & 10–11 — Sanctuary cleansing (2,300 evenings/mornings) and 21-day Michael conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApocalypticVisions {
    pub sanctuary_evenings_mornings: u16,
    pub persia_delay_days: u8,
    pub archangel_helper: &'static str,
    pub north_south_conflict_chapter: u8,
}

impl ApocalypticVisions {
    pub const fn revealed_to_daniel() -> Self {
        Self {
            sanctuary_evenings_mornings: 2_300,
            persia_delay_days: 21,
            archangel_helper: "Michael",
            north_south_conflict_chapter: 11,
        }
    }
}

/// Daniel 9:24–27 — Seventy Weeks (`7 + 62 + 1 = 70` weeks = `490` years) Messianic timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeventyWeeksTimeline {
    pub rebuild_weeks: u16,
    pub until_messiah_weeks: u16,
    pub final_covenant_week: u16,
}

impl SeventyWeeksTimeline {
    pub const fn gabriels_decree() -> Self {
        Self {
            rebuild_weeks: 7,
            until_messiah_weeks: 62,
            final_covenant_week: 1,
        }
    }
    pub const fn total_weeks(&self) -> u16 {
        self.rebuild_weeks + self.until_messiah_weeks + self.final_covenant_week
    }
    pub const fn total_years(&self) -> u16 {
        self.total_weeks() * YEARS_PER_WEEK
    }
    pub const fn years_until_messiah_cut_off(&self) -> u16 {
        (self.rebuild_weeks + self.until_messiah_weeks) * YEARS_PER_WEEK
    }
}

// --- Chapter 12: Resurrection & Shining Like the Stars Forever ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResurrectionDestiny {
    EverlastingLife,
    ShameAndContempt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StarlikeGlory {
    pub destiny: ResurrectionDestiny,
    pub turns_many_to_righteousness: bool,
    pub shines_forever: bool,
    pub reference: &'static str,
}

/// Daniel 12:1–3 — Those written in the book who turn many to righteousness shine as stars forever.
pub const fn final_resurrection(written_in_book: bool, wise_witness: bool) -> StarlikeGlory {
    if written_in_book {
        StarlikeGlory {
            destiny: ResurrectionDestiny::EverlastingLife,
            turns_many_to_righteousness: wise_witness,
            shines_forever: wise_witness,
            reference: "Daniel 12:3",
        }
    } else {
        StarlikeGlory {
            destiny: ResurrectionDestiny::ShameAndContempt,
            turns_many_to_righteousness: false,
            shines_forever: false,
            reference: "Daniel 12:2",
        }
    }
}

pub fn execute() -> BookWitness {
    let diet_ok = ten_day_dietary_test(DietChoice::PulseAndWater, 10)
        .is_ok_and(|d| d.days_tested == 10 && d.wisdom_multiplier == 10 && d.fairer_countenance);
    let kingdom = StoneCutWithoutHands.shatter_statue(FOUR_EMPIRE_STATUE);
    let furnace_ok = enter_fiery_furnace(true, 7)
        == Ok(FurnaceOutcome {
            cast_in: 3,
            persons_seen: 4,
            hair_singed: false,
            smell_of_fire: false,
        });

    let mut exile = Nebuchadnezzar::over_great_babylon().driven_into_fields();
    for _ in 0..7 {
        exile.pass_one_time();
    }
    let humbled_ok = exile
        .lift_eyes_to_heaven()
        .is_ok_and(|r| r.times_humbled == 7 && r.acknowledges_heaven_rules);
    let wall_ok = parse_wall_writing("MENE, MENE, TEKEL, UPHARSIN").is_ok_and(|v| {
        v.mene_count == 2 && v.weighed_and_wanting && v.kingdom_divided_to == ["Medes", "Persians"]
    });
    let den_ok = survive_lions_den(3, true)
        .is_ok_and(|d| d.hurt_found == 0 && d.angel.mouths_shut && d.angel.innocence_found);

    let (dominion, prophecy) = AncientOfDays.confer_dominion(SonOfMan);
    let visions = ApocalypticVisions::revealed_to_daniel();
    let weeks = SeventyWeeksTimeline::gabriels_decree();
    let stars = final_resurrection(true, true);

    let passed = diet_ok
        && kingdom.empires_shattered == 4
        && kingdom.fills_whole_earth
        && kingdom.stands_forever
        && furnace_ok
        && humbled_ok
        && wall_ok
        && den_ok
        && FOUR_BEASTS.contains(&SeaBeast::TenHornedDread)
        && dominion.everlasting
        && dominion.indestructible
        && prophecy.issued_at == "Daniel 7:14"
        && visions.sanctuary_evenings_mornings == 2_300
        && visions.persia_delay_days == 21
        && weeks.total_weeks() == SEVENTY_WEEKS
        && weeks.total_years() == SEVENTY_WEEKS_YEARS
        && weeks.years_until_messiah_cut_off() == 483
        && stars.destiny == ResurrectionDestiny::EverlastingLife
        && stars.shines_forever;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn daniel_witness_furnace_and_lions_den() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        amen!(ten_day_dietary_test(DietChoice::RoyalDaintiesAndWine, 10).is_err());
        amen!(ten_day_dietary_test(DietChoice::PulseAndWater, 5).is_err());
        amen!(enter_fiery_furnace(false, 7).is_err());
        amen!(enter_fiery_furnace(true, 3).is_err());
        let outcome = enter_fiery_furnace(true, 7).expect("delivered from sevenfold furnace");
        amen!(
            outcome,
            FurnaceOutcome {
                cast_in: 3,
                persons_seen: 4,
                hair_singed: false,
                smell_of_fire: false
            }
        );

        amen!(survive_lions_den(2, true).is_err());
        amen!(survive_lions_den(3, false).is_err());
        let den = survive_lions_den(3, true).expect("angel shut lions' mouths");
        amen!(den.hurt_found, 0);
        amen!(den.angel.mouths_shut);
    }

    #[test]
    fn humbling_wall_parser_timeline_and_resurrection_edges() {
        let mut king = Nebuchadnezzar::over_great_babylon().driven_into_fields();
        for _ in 0..6 {
            king.pass_one_time();
        }
        let mut still_exiled = king
            .lift_eyes_to_heaven()
            .expect_err("6 times insufficient");
        still_exiled.pass_one_time();
        let restored = still_exiled
            .lift_eyes_to_heaven()
            .expect("7 times complete");
        amen!(restored.acknowledges_heaven_rules);

        amen!(
            parse_wall_writing("   "),
            Err(WallWritingError::EmptyInscription)
        );
        amen!(
            parse_wall_writing("MENE, BABYLON"),
            Err(WallWritingError::UnknownWord)
        );
        amen!(
            parse_wall_writing("MENE, TEKEL"),
            Err(WallWritingError::UnexpectedSequence)
        );
        amen!(
            parse_wall_writing("mene mene tekel peres")
                .expect("valid Aramaic")
                .weighed_and_wanting
        );

        let timeline = SeventyWeeksTimeline::gabriels_decree();
        amen!(timeline.total_years(), 490);
        amen!(timeline.years_until_messiah_cut_off(), 483);

        let unrecorded = final_resurrection(false, false);
        amen!(unrecorded.destiny, ResurrectionDestiny::ShameAndContempt);
        amen!(!unrecorded.shines_forever);
    }
}
