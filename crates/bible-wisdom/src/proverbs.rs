//! # Proverbs (Book 20) — 31 Chapters of Practical & Creation Wisdom
//!
//! - **Ch. 1–9**: Fear of the LORD const root ([`ROOT_OF_KNOWLEDGE`]), Lady Wisdom vs. Dame Folly
//!   typestate (`Pilgrim<UntestedPath>` -> `choose_wisdom()` / `choose_folly()`), wholehearted
//!   trust (3:5–6), seven abominations (6:16–19), Creation Wisdom (Ch. 8), and seven pillars (9:1).
//! - **Ch. 10–29**: Antithetical proverbs as pure functions and disjoint `&mut` borrow invariants
//!   (just weights 11:1, soft answer 15:1, pride before fall 16:18, iron sharpens iron 27:17).
//! - **Ch. 30**: Words of Agur — neither poverty nor riches (30:7–9), four marvelous trackless
//!   ways (30:18–19), and four exceedingly wise little creatures (30:24–28).
//! - **Ch. 31**: Complete 22-letter Hebrew acrostic (Aleph–Tav, vv. 10–31) of the Virtuous Woman
//!   whose worth outranks every finite measure of rubies ([`PRICE_FAR_ABOVE_RUBIES`]).

use bible_core::BookWitness;
use core::cmp::Ordering;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 20;
pub const NAME: &str = "Proverbs";
pub const CHAPTERS: u16 = 31;
pub const PATTERN: &str = "Fear-of-LORD const root / Wisdom vs Folly typestate / Creation Wisdom / Agur marvels / 22-letter Virtuous Woman acrostic";

// --- Chapters 1–9: Fear of the LORD, Lady Wisdom vs. Dame Folly, Creation Wisdom ---

/// Proverbs 1:7 — Foundational axiom opening the book.
pub const ROOT_OF_KNOWLEDGE: &str = "The fear of the LORD is the beginning of knowledge";
/// Proverbs 9:10 — Capstone closing the prologue (Chapters 1–9).
pub const ROOT_OF_WISDOM: &str = "The fear of the LORD is the beginning of wisdom";
/// Proverbs 9:1 — The seven pillars hewn out for Wisdom's house.
pub const WISDOM_SEVEN_PILLARS: [&str; 7] = [
    "Fear of the LORD",
    "Knowledge",
    "Understanding",
    "Discretion",
    "Prudence",
    "Counsel",
    "Sound Wisdom",
];
/// Proverbs 6:16–19 — Six things the LORD hates, yea, seven are an abomination.
pub const SEVEN_ABOMINATIONS: [&str; 7] = [
    "A proud look",
    "A lying tongue",
    "Hands that shed innocent blood",
    "An heart that deviseth wicked imaginations",
    "Feet that be swift in running to mischief",
    "A false witness that speaketh lies",
    "He that soweth discord among brethren",
];

/// Typestate markers for the crossroads of Proverbs 1–9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UntestedPath;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LadyWisdom;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DameFolly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateVoice {
    Wisdom,
    Folly,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PathOutcome {
    TreeOfLife(Pilgrim<LadyWisdom>),
    DepthsOfSheol(Pilgrim<DameFolly>),
}

/// Wayfarer whose destination is fixed at the type level by choosing Wisdom or Folly.
#[derive(Debug, PartialEq, Eq)]
pub struct Pilgrim<State> {
    pub name: &'static str,
    _state: PhantomData<State>,
}

impl Pilgrim<UntestedPath> {
    pub const fn at_the_crossroads(name: &'static str) -> Self {
        Self {
            name,
            _state: PhantomData,
        }
    }
    pub const fn choose_wisdom(self) -> Pilgrim<LadyWisdom> {
        Pilgrim {
            name: self.name,
            _state: PhantomData,
        }
    }
    pub const fn choose_folly(self) -> Pilgrim<DameFolly> {
        Pilgrim {
            name: self.name,
            _state: PhantomData,
        }
    }
    pub const fn heed(self, voice: GateVoice) -> PathOutcome {
        match voice {
            GateVoice::Wisdom => PathOutcome::TreeOfLife(self.choose_wisdom()),
            GateVoice::Folly => PathOutcome::DepthsOfSheol(self.choose_folly()),
        }
    }
}

impl Pilgrim<LadyWisdom> {
    pub const fn walks_in_life(&self) -> bool {
        true
    }
    pub const fn house_pillars(&self) -> usize {
        WISDOM_SEVEN_PILLARS.len()
    }
}

impl Pilgrim<DameFolly> {
    pub const fn walks_in_life(&self) -> bool {
        false
    }
    pub const fn guests_in_sheol(&self) -> bool {
        true
    }
}

/// Proverbs 3:5–6 — Trusting in the LORD with all thine heart vs. leaning on own understanding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathGuidance {
    StraightPath,
    CrookedWay,
}

pub const fn trust_in_the_lord(
    whole_heart_trust: bool,
    leans_on_own_understanding: bool,
) -> PathGuidance {
    if whole_heart_trust && !leans_on_own_understanding {
        PathGuidance::StraightPath
    } else {
        PathGuidance::CrookedWay
    }
}

/// Proverbs 8:22–31 — Primordial creation stages witnessed by Wisdom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationStage {
    BeforeTheDepths,
    BeforeTheMountains,
    CompassingTheDeep,
    FoundationsOfEarth,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CreationWisdom;

impl CreationWisdom {
    pub const ETERNAL_ORIGIN: &str = "The LORD possessed me in the beginning of his way";

    pub const fn was_present_at(stage: CreationStage) -> bool {
        let _ = stage;
        true
    }

    pub const fn daily_delight(&self) -> bool {
        true
    }
}

// --- Chapters 10–29: Antithetical Proverbs & Borrow-Checked Invariants ---

/// Proverbs 15:1 — "A soft answer turneth away wrath: but grievous words stir up anger."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyTone {
    Soft,
    Grievous,
}

pub const fn answer_wrath(initial_wrath: u16, tone: ReplyTone) -> u16 {
    match tone {
        ReplyTone::Soft => 0,
        ReplyTone::Grievous => initial_wrath.saturating_add(50),
    }
}

/// Proverbs 27:17 — Iron blade representing a friend's discernment (sharpness capped at 100).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IronBlade {
    pub sharpness: u8,
}

impl IronBlade {
    pub const fn new(sharpness: u8) -> Self {
        let clamped = if sharpness > 100 { 100 } else { sharpness };
        Self { sharpness: clamped }
    }
}

/// Proverbs 27:17 — "Iron sharpeneth iron; so a man sharpeneth the countenance of his friend."
/// Disjoint `&mut` borrows ensure sharpening happens strictly between two distinct friends.
pub fn sharpen_iron(first: &mut IronBlade, second: &mut IronBlade) {
    let boost_first = (second.sharpness / 10).max(5);
    let boost_second = (first.sharpness / 10).max(5);
    first.sharpness = first.sharpness.saturating_add(boost_first).min(100);
    second.sharpness = second.sharpness.saturating_add(boost_second).min(100);
}

/// Proverbs 16:18 & 18:12 — Pride goes before destruction; humility precedes honor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritPosture {
    Humble,
    Haughty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralDestiny {
    Honor,
    Destruction,
}

pub const fn posture_destiny(posture: SpiritPosture) -> MoralDestiny {
    match posture {
        SpiritPosture::Humble => MoralDestiny::Honor,
        SpiritPosture::Haughty => MoralDestiny::Destruction,
    }
}

/// Proverbs 11:1 — "A false balance is abomination to the LORD: but a just weight is his delight."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceVerdict {
    JustWeightDelight,
    FalseBalanceAbomination,
}

pub const fn inspect_scales(declared_weight: u32, actual_weight: u32) -> BalanceVerdict {
    if declared_weight == actual_weight && actual_weight > 0 {
        BalanceVerdict::JustWeightDelight
    } else {
        BalanceVerdict::FalseBalanceAbomination
    }
}

// --- Chapter 30: The Words of Agur ---

/// Proverbs 30:18–19 — Four things too wonderful to trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarvelousWay {
    EagleInAir,
    SerpentOnRock,
    ShipInMidstOfSea,
    ManWithMaid,
}

pub const FOUR_MARVELOUS_WAYS: [MarvelousWay; 4] = [
    MarvelousWay::EagleInAir,
    MarvelousWay::SerpentOnRock,
    MarvelousWay::ShipInMidstOfSea,
    MarvelousWay::ManWithMaid,
];

impl MarvelousWay {
    pub const fn leaves_visible_track(self) -> bool {
        let _ = self;
        false
    }

    pub const fn verse_phrase(self) -> &'static str {
        match self {
            Self::EagleInAir => "The way of an eagle in the air",
            Self::SerpentOnRock => "The way of a serpent upon a rock",
            Self::ShipInMidstOfSea => "The way of a ship in the midst of the sea",
            Self::ManWithMaid => "The way of a man with a maid",
        }
    }
}

/// Proverbs 30:24–28 — Four little things exceedingly wise.
pub const FOUR_WISE_CREATURES: [(&str, &str); 4] = [
    ("Ants", "Prepare their meat in the summer"),
    ("Conies", "Make their houses in the rocks"),
    ("Locusts", "Have no king, yet go forth all of them by bands"),
    (
        "Spider",
        "Taketh hold with her hands, and is in kings' palaces",
    ),
];

/// Proverbs 30:8–9 — "Give me neither poverty nor riches; feed me with food convenient for me."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialPortion {
    Poverty,
    ConvenientFood,
    Riches,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgurRisk {
    StealAndProfaneName,
    ContentAndFaithful,
    FullAndDenyTheLord,
}

pub const fn agur_portion_verdict(portion: MaterialPortion) -> AgurRisk {
    match portion {
        MaterialPortion::Poverty => AgurRisk::StealAndProfaneName,
        MaterialPortion::ConvenientFood => AgurRisk::ContentAndFaithful,
        MaterialPortion::Riches => AgurRisk::FullAndDenyTheLord,
    }
}

pub const fn satisfies_agur_prayer(portion: MaterialPortion) -> bool {
    matches!(portion, MaterialPortion::ConvenientFood)
}

// --- Chapter 31: Virtuous Woman — 22-Letter Hebrew Acrostic (vv. 10–31) ---

/// Proverbs 31:10 — Valuation benchmark of the Virtuous Woman.
pub const PRICE_FAR_ABOVE_RUBIES: &str = "Her price is far above rubies";

/// Custom total `Ord` proving `VirtuousWoman > Rubies(u64::MAX)` (Proverbs 31:10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Worth {
    Rubies(u64),
    VirtuousWoman,
}

impl Ord for Worth {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::VirtuousWoman, Self::VirtuousWoman) => Ordering::Equal,
            (Self::VirtuousWoman, Self::Rubies(_)) => Ordering::Greater,
            (Self::Rubies(_), Self::VirtuousWoman) => Ordering::Less,
            (Self::Rubies(a), Self::Rubies(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Worth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcrosticStanza {
    pub hebrew_letter: &'static str,
    pub verse: u8,
    pub trait_summary: &'static str,
}

/// Complete 22-letter Hebrew acrostic (Aleph–Tav) spanning Proverbs 31:10–31.
pub const VIRTUOUS_WOMAN_ACROSTIC: [AcrosticStanza; 22] = [
    AcrosticStanza {
        hebrew_letter: "Aleph",
        verse: 10,
        trait_summary: "Her price is far above rubies",
    },
    AcrosticStanza {
        hebrew_letter: "Bet",
        verse: 11,
        trait_summary: "Her husband's heart safely trusts in her",
    },
    AcrosticStanza {
        hebrew_letter: "Gimel",
        verse: 12,
        trait_summary: "She does him good all the days of her life",
    },
    AcrosticStanza {
        hebrew_letter: "Dalet",
        verse: 13,
        trait_summary: "She seeks wool and flax and works willingly",
    },
    AcrosticStanza {
        hebrew_letter: "He",
        verse: 14,
        trait_summary: "Like merchant ships she brings food from afar",
    },
    AcrosticStanza {
        hebrew_letter: "Vav",
        verse: 15,
        trait_summary: "She rises while it is night to feed her household",
    },
    AcrosticStanza {
        hebrew_letter: "Zayin",
        verse: 16,
        trait_summary: "She considers a field, buys it, and plants a vineyard",
    },
    AcrosticStanza {
        hebrew_letter: "Chet",
        verse: 17,
        trait_summary: "She girds her loins with strength",
    },
    AcrosticStanza {
        hebrew_letter: "Tet",
        verse: 18,
        trait_summary: "Her lamp goes not out by night",
    },
    AcrosticStanza {
        hebrew_letter: "Yod",
        verse: 19,
        trait_summary: "Her hands lay hold on spindle and distaff",
    },
    AcrosticStanza {
        hebrew_letter: "Kaf",
        verse: 20,
        trait_summary: "She stretches out her hand to the poor and needy",
    },
    AcrosticStanza {
        hebrew_letter: "Lamed",
        verse: 21,
        trait_summary: "Her household is clothed in scarlet against snow",
    },
    AcrosticStanza {
        hebrew_letter: "Mem",
        verse: 22,
        trait_summary: "She makes coverings of tapestry, silk, and purple",
    },
    AcrosticStanza {
        hebrew_letter: "Nun",
        verse: 23,
        trait_summary: "Her husband is known in the gates among elders",
    },
    AcrosticStanza {
        hebrew_letter: "Samekh",
        verse: 24,
        trait_summary: "She crafts fine linen and delivers girdles to merchants",
    },
    AcrosticStanza {
        hebrew_letter: "Ayin",
        verse: 25,
        trait_summary: "Strength and honor are her clothing",
    },
    AcrosticStanza {
        hebrew_letter: "Pe",
        verse: 26,
        trait_summary: "She opens her mouth with wisdom and law of kindness",
    },
    AcrosticStanza {
        hebrew_letter: "Tsade",
        verse: 27,
        trait_summary: "She eats not the bread of idleness",
    },
    AcrosticStanza {
        hebrew_letter: "Qof",
        verse: 28,
        trait_summary: "Her children and husband rise up and call her blessed",
    },
    AcrosticStanza {
        hebrew_letter: "Resh",
        verse: 29,
        trait_summary: "Many daughters have done virtuously, yet she excels all",
    },
    AcrosticStanza {
        hebrew_letter: "Shin",
        verse: 30,
        trait_summary: "A woman who fears the LORD shall be praised",
    },
    AcrosticStanza {
        hebrew_letter: "Tav",
        verse: 31,
        trait_summary: "Let her own works praise her in the gates",
    },
];

pub fn acrostic_is_complete() -> bool {
    VIRTUOUS_WOMAN_ACROSTIC
        .iter()
        .enumerate()
        .all(|(i, s)| s.verse == 10 + i as u8)
        && VIRTUOUS_WOMAN_ACROSTIC[0].hebrew_letter == "Aleph"
        && VIRTUOUS_WOMAN_ACROSTIC[21].hebrew_letter == "Tav"
}

// --- Book Witness Execution & Tests ---

pub fn execute() -> BookWitness {
    let wise = Pilgrim::at_the_crossroads("Son").choose_wisdom();
    let foolish = Pilgrim::at_the_crossroads("SimpleOne").choose_folly();
    let gate_ok = matches!(
        Pilgrim::at_the_crossroads("Seeker").heed(GateVoice::Wisdom),
        PathOutcome::TreeOfLife(_)
    );
    let trust_ok = trust_in_the_lord(true, false) == PathGuidance::StraightPath
        && trust_in_the_lord(true, true) == PathGuidance::CrookedWay;
    let creation_ok = CreationWisdom::was_present_at(CreationStage::BeforeTheDepths)
        && CreationWisdom::was_present_at(CreationStage::FoundationsOfEarth)
        && CreationWisdom.daily_delight();

    let mut blade_a = IronBlade::new(40);
    let mut blade_b = IronBlade::new(50);
    sharpen_iron(&mut blade_a, &mut blade_b);

    let proverbs_ok = answer_wrath(80, ReplyTone::Soft) == 0
        && answer_wrath(80, ReplyTone::Grievous) > 80
        && blade_a.sharpness > 40
        && blade_b.sharpness > 50
        && posture_destiny(SpiritPosture::Haughty) == MoralDestiny::Destruction
        && posture_destiny(SpiritPosture::Humble) == MoralDestiny::Honor
        && inspect_scales(10, 10) == BalanceVerdict::JustWeightDelight
        && inspect_scales(10, 8) == BalanceVerdict::FalseBalanceAbomination;

    let agur_ok = FOUR_MARVELOUS_WAYS
        .iter()
        .all(|w| !w.leaves_visible_track() && !w.verse_phrase().is_empty())
        && satisfies_agur_prayer(MaterialPortion::ConvenientFood)
        && !satisfies_agur_prayer(MaterialPortion::Poverty)
        && !satisfies_agur_prayer(MaterialPortion::Riches)
        && agur_portion_verdict(MaterialPortion::Riches) == AgurRisk::FullAndDenyTheLord
        && FOUR_WISE_CREATURES.len() == 4;

    let ch31_ok = acrostic_is_complete()
        && Worth::VirtuousWoman > Worth::Rubies(u64::MAX)
        && ROOT_OF_KNOWLEDGE.contains("fear of the LORD")
        && ROOT_OF_WISDOM.contains("fear of the LORD")
        && PRICE_FAR_ABOVE_RUBIES.contains("rubies")
        && SEVEN_ABOMINATIONS.len() == 7;

    let passed = wise.walks_in_life()
        && wise.house_pillars() == 7
        && !foolish.walks_in_life()
        && foolish.guests_in_sheol()
        && gate_ok
        && trust_ok
        && creation_ok
        && proverbs_ok
        && agur_ok
        && ch31_ok;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn prologue_wisdom_folly_and_creation() {
        let wise = Pilgrim::at_the_crossroads("Disciple").choose_wisdom();
        let fool = Pilgrim::at_the_crossroads("Scoffer").choose_folly();
        amen!(wise.walks_in_life());
        amen!(wise.house_pillars(), 7);
        amen!(!fool.walks_in_life());
        amen!(fool.guests_in_sheol());
        amen!(
            ROOT_OF_KNOWLEDGE,
            "The fear of the LORD is the beginning of knowledge"
        );
        let outcome = Pilgrim::at_the_crossroads("Youth").heed(GateVoice::Folly);
        amen!(matches!(outcome, PathOutcome::DepthsOfSheol(_)));
        amen!(trust_in_the_lord(true, false), PathGuidance::StraightPath);
        amen!(trust_in_the_lord(true, true), PathGuidance::CrookedWay);
        amen!(trust_in_the_lord(false, false), PathGuidance::CrookedWay);
        for stage in [
            CreationStage::BeforeTheDepths,
            CreationStage::BeforeTheMountains,
            CreationStage::CompassingTheDeep,
            CreationStage::FoundationsOfEarth,
        ] {
            amen!(CreationWisdom::was_present_at(stage));
        }
        amen!(CreationWisdom::ETERNAL_ORIGIN.contains("beginning"));
    }

    #[test]
    fn antithetical_proverbs_and_edge_cases() {
        amen!(answer_wrath(u16::MAX, ReplyTone::Soft), 0);
        amen!(answer_wrath(u16::MAX, ReplyTone::Grievous), u16::MAX);
        amen!(answer_wrath(10, ReplyTone::Grievous), 60);

        let mut a = IronBlade::new(98);
        let mut b = IronBlade::new(20);
        sharpen_iron(&mut a, &mut b);
        amen!(a.sharpness, 100);
        amen!(b.sharpness, 29);

        amen!(
            posture_destiny(SpiritPosture::Haughty),
            MoralDestiny::Destruction
        );
        amen!(posture_destiny(SpiritPosture::Humble), MoralDestiny::Honor);
        amen!(
            inspect_scales(0, 0),
            BalanceVerdict::FalseBalanceAbomination
        );
        amen!(inspect_scales(50, 50), BalanceVerdict::JustWeightDelight);
    }

    #[test]
    fn agur_and_virtuous_woman_acrostic() {
        amen!(FOUR_MARVELOUS_WAYS.len(), 4);
        for way in FOUR_MARVELOUS_WAYS {
            amen!(!way.leaves_visible_track());
        }
        amen!(
            agur_portion_verdict(MaterialPortion::Poverty),
            AgurRisk::StealAndProfaneName
        );
        amen!(
            agur_portion_verdict(MaterialPortion::ConvenientFood),
            AgurRisk::ContentAndFaithful
        );
        amen!(
            agur_portion_verdict(MaterialPortion::Riches),
            AgurRisk::FullAndDenyTheLord
        );
        amen!(satisfies_agur_prayer(MaterialPortion::ConvenientFood));
        amen!(!satisfies_agur_prayer(MaterialPortion::Riches));

        amen!(acrostic_is_complete());
        amen!(VIRTUOUS_WOMAN_ACROSTIC.len(), 22);
        amen!(Worth::VirtuousWoman > Worth::Rubies(u64::MAX));
        amen!(Worth::Rubies(100) < Worth::Rubies(200));
        amen!(
            VIRTUOUS_WOMAN_ACROSTIC[20]
                .trait_summary
                .contains("fears the LORD")
        );

        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 20);
        amen!(witness.chapters_modeled, 31);
    }
}
