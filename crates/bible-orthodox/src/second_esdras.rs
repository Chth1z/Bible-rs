//! # Book 75: 2 Esdras / 4 Ezra (16 Chapters)
//!
//! All **7 Apocalyptic Visions with Archangel Uriel** (Ch 3–14, 4 Ezra) framed by
//! Ch 1–2 (Mount Zion crowns) and Ch 15–16 (pilgrim steadfastness):
//! 1. **Vision 1 (Ch 3:1–5:20)**: Theodicy, Adam's *cor malignum*, and Uriel's three
//!    unsolvable riddles (weigh fire, measure wind, recall a past day).
//! 2. **Vision 2 (Ch 5:21–6:34)**: Israel's election and the Most High's [`CosmicBalance`].
//! 3. **Vision 3 (Ch 6:35–9:25)**: Narrow path (fire & water), 400-year Messianic reign,
//!    and non-transferable individual judgment (`SoulRecord`).
//! 4. **Vision 4 (Ch 9:26–10:59)**: Mourning woman transfigured via typestate into
//!    heavenly Zion (`ZionVision<BereavedMother>` -> `ZionVision<HeavenlyZion>`).
//! 5. **Vision 5 (Ch 11:1–12:51)**: **Three-Headed Eagle** (12 wings, 8 contrary wings,
//!    3 heads) rebuked and consumed by the Lion of David.
//! 6. **Vision 6 (Ch 13:1–58)**: **Man Rising from the Sea** conquering without weapons
//!    by fiery breath of the Law and gathering the Ten Lost Tribes from Arzareth.
//! 7. **Vision 7 (Ch 14:1–48)**: Fiery cup of inspiration and 5 swift scribes writing
//!    for 40 days to produce **94 Sacred Books** (**24** public canonical matching
//!    `TANAKH_SCROLL_GROUPS` + **70** hidden exclusively for the wise).

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;
use bible_core::canon::TANAKH_SCROLL_GROUPS;

pub const BOOK_ID: u8 = 75;
pub const NAME: &str = "2 Esdras";
pub const CHAPTERS: u16 = 16;
pub const PATTERN: &str = "All 7 Uriel visions / Impossible-riddle Err / Bereaved-to-Zion typestate / 3-Headed Eagle & 94 Sacred Books (24+70)";

pub const VISION_COUNT: u8 = 7;
pub const PUBLIC_CANONICAL_BOOKS: u16 = 24;
pub const HIDDEN_WISE_BOOKS: u16 = 70;
pub const TOTAL_INSPIRED_BOOKS: u16 = PUBLIC_CANONICAL_BOOKS + HIDDEN_WISE_BOOKS;
pub const SCRIBE_COUNT: u8 = 5;
pub const DICTATION_DAYS: u8 = 40;
pub const MESSIANIC_REIGN_YEARS: u16 = 400;

// --- Registry of All 7 Visions & Ch 1-2 / 15-16 Frame ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApocalypticVision {
    FirstDialogue,
    SecondDialogue,
    ThirdDialogue,
    MourningWoman,
    ThreeHeadedEagle,
    ManFromSea,
    NinetyFourBooks,
}

impl ApocalypticVision {
    pub const ALL: [Self; 7] = [
        Self::FirstDialogue,
        Self::SecondDialogue,
        Self::ThirdDialogue,
        Self::MourningWoman,
        Self::ThreeHeadedEagle,
        Self::ManFromSea,
        Self::NinetyFourBooks,
    ];

    pub const fn chapters(self) -> &'static str {
        match self {
            Self::FirstDialogue => "2 Esdras 3:1-5:20",
            Self::SecondDialogue => "2 Esdras 5:21-6:34",
            Self::ThirdDialogue => "2 Esdras 6:35-9:25",
            Self::MourningWoman => "2 Esdras 9:26-10:59",
            Self::ThreeHeadedEagle => "2 Esdras 11:1-12:51",
            Self::ManFromSea => "2 Esdras 13:1-58",
            Self::NinetyFourBooks => "2 Esdras 14:1-48",
        }
    }

    pub const fn is_symbolic_apocalypse(self) -> bool {
        matches!(
            self,
            Self::MourningWoman | Self::ThreeHeadedEagle | Self::ManFromSea | Self::NinetyFourBooks
        )
    }
}

// --- Visions 1-3 (Ch 3:1-9:25): Uriel Riddles, Evil Heart, Balance, Narrow Path, Judgment ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrielRiddle {
    WeighTheFire,
    MeasureTheWind,
    RecallThePastDay,
}

impl UrielRiddle {
    pub const ALL: [Self; 3] = [
        Self::WeighTheFire,
        Self::MeasureTheWind,
        Self::RecallThePastDay,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeyondHumanMeasureError {
    pub riddle: UrielRiddle,
    pub reply: &'static str,
}

/// 2 Esdras 4:5-11 — Archangel Uriel proves mortal reason cannot solve three creation riddles.
pub const fn uriel_pose_riddle(riddle: UrielRiddle) -> Result<u64, BeyondHumanMeasureError> {
    Err(BeyondHumanMeasureError {
        riddle,
        reply: "Your own things that grew up with you cannot be understood",
    })
}

/// Vision 1-2 (Ch 3:21, 4:36-37, 5:44-55): Adam's evil heart (*cor malignum*) & fixed measure of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmicBalance {
    pub appointed_measure: u32,
    pub fulfilled_measure: u32,
    pub evil_heart_removed_by_mortal_effort: bool,
}

impl CosmicBalance {
    pub const fn is_measure_fulfilled(&self) -> bool {
        self.fulfilled_measure >= self.appointed_measure && self.appointed_measure > 0
    }
}

/// Vision 3 (Ch 7:6-9, 28, 78-115): Narrow entrance & non-`Copy` non-transferable individual soul record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JudgmentOrder {
    RighteousRest { orders: u8 },
    WickedTorment { orders: u8 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct SoulRecord {
    pub soul_name: &'static str,
    pub passed_one_foot_narrow_path: bool,
    pub kept_law_of_most_high: bool,
}

impl SoulRecord {
    pub const fn judge_individually(self) -> JudgmentOrder {
        if self.passed_one_foot_narrow_path && self.kept_law_of_most_high {
            JudgmentOrder::RighteousRest { orders: 7 }
        } else {
            JudgmentOrder::WickedTorment { orders: 7 }
        }
    }
}

// --- Visions 4-6 (Ch 9:26-13:58): Zion Typestate, 3-Headed Eagle, & Man from the Sea ---

#[derive(Debug)]
pub struct BereavedMother;
#[derive(Debug)]
pub struct HeavenlyZion;

/// Vision 4 (Ch 9:26-10:59): Mourning woman transfigured into established heavenly Zion.
#[derive(Debug)]
pub struct ZionVision<State> {
    pub years_barren: u16,
    pub fast_days_on_flowers: u8,
    pub lightning_transfiguration: bool,
    _state: PhantomData<State>,
}

impl ZionVision<BereavedMother> {
    pub const fn encounter_in_ardat() -> Self {
        Self {
            years_barren: 30,
            fast_days_on_flowers: 7,
            lightning_transfiguration: false,
            _state: PhantomData,
        }
    }

    pub const fn transform_into_zion(self) -> ZionVision<HeavenlyZion> {
        ZionVision {
            years_barren: self.years_barren,
            fast_days_on_flowers: self.fast_days_on_flowers,
            lightning_transfiguration: true,
            _state: PhantomData,
        }
    }
}

impl ZionVision<HeavenlyZion> {
    pub const fn symbolic_millennia_years(&self) -> u16 {
        self.years_barren * 100
    }
    pub const fn is_established_city(&self) -> bool {
        self.lightning_transfiguration && self.fast_days_on_flowers == 7
    }
}

/// Vision 5 (Ch 11:1-12:51): Non-`Copy` Three-Headed Eagle (12 wings, 8 contrary wings, 3 heads).
#[derive(Debug, PartialEq, Eq)]
pub struct ThreeHeadedEagle {
    pub main_wings: u8,
    pub contrary_underwings: u8,
    pub heads: u8,
    pub middle_head_greatest: bool,
    pub fourth_kingdom_of_daniel: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarthRefreshed {
    pub deliverer: &'static str,
    pub total_wings_judged: u8,
    pub heads_consumed: u8,
    pub oppressed_liberated: bool,
}

impl ThreeHeadedEagle {
    pub const fn rise_from_sea() -> Self {
        Self {
            main_wings: 12,
            contrary_underwings: 8,
            heads: 3,
            middle_head_greatest: true,
            fourth_kingdom_of_daniel: true,
        }
    }

    /// 2 Esdras 11:37-12:34 — The Lion of David rebukes and consumes the eagle by value.
    pub const fn rebuke_by_lion_of_david(self) -> EarthRefreshed {
        EarthRefreshed {
            deliverer: "Messiah from the seed of David",
            total_wings_judged: self.main_wings + self.contrary_underwings,
            heads_consumed: self.heads,
            oppressed_liberated: self.fourth_kingdom_of_daniel && self.middle_head_greatest,
        }
    }
}

/// Vision 6 (Ch 13:1-58): Man Rising from the Sea conquering with zero weapons and fiery breath.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManFromTheSea {
    pub weapons_of_war: u8,
    pub fiery_breath_of_law: bool,
    pub peaceable_tribes_gathered: u8,
    pub exile_land: &'static str,
    pub euphrates_springs_stayed: bool,
}

impl ManFromTheSea {
    pub const fn appear_with_clouds() -> Self {
        Self {
            weapons_of_war: 0,
            fiery_breath_of_law: true,
            peaceable_tribes_gathered: 10,
            exile_land: "Arzareth",
            euphrates_springs_stayed: true,
        }
    }

    pub const fn conquers_without_spear(&self) -> Result<u8, &'static str> {
        if self.weapons_of_war != 0 || !self.fiery_breath_of_law {
            return Err("2 Esdras 13:9-10 - He lifted neither hand nor spear, only fiery breath");
        }
        Ok(self.peaceable_tribes_gathered)
    }
}

// --- Vision 7 (Ch 14:1-48): Fiery Cup & Inspiration of the 94 Sacred Books (24 + 70) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookAudience {
    PublicCanonical,
    HiddenForTheWise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SacredScroll {
    pub number: u16,
    pub audience: BookAudience,
}

#[derive(Debug)]
pub struct SacredLibrary {
    scrolls: Vec<SacredScroll>,
    pub scribes: [&'static str; 5],
    pub dictation_days: u8,
}

impl SacredLibrary {
    pub fn total_books(&self) -> usize {
        self.scrolls.len()
    }

    pub fn public_books(&self) -> usize {
        self.scrolls
            .iter()
            .filter(|s| s.audience == BookAudience::PublicCanonical)
            .count()
    }

    pub fn hidden_books(&self) -> usize {
        self.scrolls
            .iter()
            .filter(|s| s.audience == BookAudience::HiddenForTheWise)
            .count()
    }

    /// 2 Esdras 14:45 — The 24 public books match `bible_core::canon::TANAKH_SCROLL_GROUPS`.
    pub fn matches_tanakh_scroll_count(&self) -> bool {
        self.public_books() == TANAKH_SCROLL_GROUPS.len()
    }
}

#[derive(Debug)]
pub struct FieryCupOfInspiration {
    pub scribes: [&'static str; 5],
    pub days_of_dictation: u8,
}

impl FieryCupOfInspiration {
    pub const fn offered_by_most_high() -> Self {
        Self {
            scribes: ["Sarea", "Dabria", "Selemia", "Ethan", "Asiel"],
            days_of_dictation: DICTATION_DAYS,
        }
    }

    /// 2 Esdras 14:40-48 — Five scribes write 94 books over 40 days (24 public + 70 hidden).
    pub fn drink_and_dictate(self) -> Result<SacredLibrary, &'static str> {
        if self.days_of_dictation != DICTATION_DAYS {
            return Err("2 Esdras 14:44 - Dictation spanned forty days");
        }
        let mut scrolls = Vec::with_capacity(usize::from(TOTAL_INSPIRED_BOOKS));
        for number in 1..=TOTAL_INSPIRED_BOOKS {
            let audience = if number <= PUBLIC_CANONICAL_BOOKS {
                BookAudience::PublicCanonical
            } else {
                BookAudience::HiddenForTheWise
            };
            scrolls.push(SacredScroll { number, audience });
        }
        Ok(SacredLibrary {
            scrolls,
            scribes: self.scribes,
            dictation_days: self.days_of_dictation,
        })
    }
}

pub fn execute() -> BookWitness {
    let waiting = CosmicBalance {
        appointed_measure: 100,
        fulfilled_measure: 99,
        evil_heart_removed_by_mortal_effort: false,
    };
    let ready = CosmicBalance {
        fulfilled_measure: 100,
        ..waiting
    };
    let faithful = SoulRecord {
        soul_name: "Faithful",
        passed_one_foot_narrow_path: true,
        kept_law_of_most_high: true,
    };
    let unfaithful = SoulRecord {
        soul_name: "Unfaithful",
        passed_one_foot_narrow_path: false,
        kept_law_of_most_high: false,
    };
    let dialogues_ok = UrielRiddle::ALL
        .iter()
        .all(|&r| uriel_pose_riddle(r).is_err())
        && !waiting.evil_heart_removed_by_mortal_effort
        && !waiting.is_measure_fulfilled()
        && ready.is_measure_fulfilled()
        && MESSIANIC_REIGN_YEARS == 400
        && faithful.judge_individually() == JudgmentOrder::RighteousRest { orders: 7 }
        && unfaithful.judge_individually() == JudgmentOrder::WickedTorment { orders: 7 };

    let zion = ZionVision::encounter_in_ardat().transform_into_zion();
    let refreshed = ThreeHeadedEagle::rise_from_sea().rebuke_by_lion_of_david();
    let sea_man = ManFromTheSea::appear_with_clouds();
    let visions_4_6_ok = zion.is_established_city()
        && zion.symbolic_millennia_years() == 3_000
        && refreshed.total_wings_judged == 20
        && refreshed.heads_consumed == 3
        && refreshed.oppressed_liberated
        && sea_man.conquers_without_spear() == Ok(10)
        && sea_man.exile_land == "Arzareth"
        && sea_man.euphrates_springs_stayed;

    let vision_7_ok = FieryCupOfInspiration::offered_by_most_high()
        .drink_and_dictate()
        .is_ok_and(|lib| {
            lib.total_books() == usize::from(TOTAL_INSPIRED_BOOKS)
                && lib.public_books() == usize::from(PUBLIC_CANONICAL_BOOKS)
                && lib.hidden_books() == usize::from(HIDDEN_WISE_BOOKS)
                && lib.matches_tanakh_scroll_count()
                && lib.scribes.len() == usize::from(SCRIBE_COUNT)
                && lib.dictation_days == DICTATION_DAYS
        })
        && ApocalypticVision::ALL.len() == usize::from(VISION_COUNT)
        && ApocalypticVision::ALL
            .iter()
            .filter(|v| v.is_symbolic_apocalypse())
            .count()
            == 4;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        dialogues_ok && visions_4_6_ok && vision_7_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_esdras_witness_and_all_seven_visions() {
        const {
            assert!(PUBLIC_CANONICAL_BOOKS == 24);
            assert!(HIDDEN_WISE_BOOKS == 70);
            assert!(TOTAL_INSPIRED_BOOKS == 94);
            assert!(PUBLIC_CANONICAL_BOOKS as usize == TANAKH_SCROLL_GROUPS.len());
        }
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        for vision in ApocalypticVision::ALL {
            amen!(vision.chapters().contains("2 Esdras"));
        }
        let lib = FieryCupOfInspiration::offered_by_most_high()
            .drink_and_dictate()
            .expect("94 books");
        amen!(lib.total_books(), 94);
        amen!(lib.public_books(), 24);
        amen!(lib.hidden_books(), 70);
        amen!(lib.matches_tanakh_scroll_count());
    }

    #[test]
    fn uriel_riddles_and_vision_edge_cases() {
        for riddle in UrielRiddle::ALL {
            amen!(
                uriel_pose_riddle(riddle)
                    .expect_err("riddle unsolvable")
                    .riddle,
                riddle
            );
        }
        let zero_balance = CosmicBalance {
            appointed_measure: 0,
            fulfilled_measure: 0,
            evil_heart_removed_by_mortal_effort: false,
        };
        amen!(!zero_balance.is_measure_fulfilled());
        let armed = ManFromTheSea {
            weapons_of_war: 1,
            ..ManFromTheSea::appear_with_clouds()
        };
        amen!(armed.conquers_without_spear().is_err());
        let short_cup = FieryCupOfInspiration {
            scribes: ["Sarea", "Dabria", "Selemia", "Ethan", "Asiel"],
            days_of_dictation: 39,
        };
        amen!(short_cup.drink_and_dictate().is_err());
    }
}
