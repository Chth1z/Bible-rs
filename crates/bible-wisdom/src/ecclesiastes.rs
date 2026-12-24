//! # Ecclesiastes (Book 21) — 12 Chapters of Qoheleth Under the Sun
//!
//! - **Ch. 1–2**: `Vanity<T>` Zero-Sized Type (`size_of::<Vanity<EarthlyKingdom>>() == 0` even
//!   when [`EarthlyKingdom`] is 1,024 bytes!), plus the never-full [`Sea`] (1:7).
//! - **Ch. 3**: All **14 opposite pairs of Seasons** (28 appointed times: `Born`/`Die` through
//!   `War`/`Peace`, strict involution `s.opposite().opposite() == s`) and [`HumanHeart`] bearing
//!   eternity set within it (3:11).
//! - **Ch. 4**: [`ThreefoldCord`] (`ThreefoldCord::is_quickly_broken() == false` vs. single/twofold).
//! - **Ch. 5–8**: Wise vows (5:4–5) and human inability to retain the spirit in death (8:8).
//! - **Ch. 9–11**: Race not to the swift nor battle to the strong (9:11); bread cast upon waters (11:1–2).
//! - **Ch. 12**: Remember Creator in youth (12:1), [`MortalVessel`] dissolution (silver cord, golden
//!   bowl, pitcher, cistern wheel — 12:6–7), and [`THE_WHOLE_DUTY_OF_MAN`] (12:13).

use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 21;
pub const NAME: &str = "Ecclesiastes";
pub const CHAPTERS: u16 = 12;
pub const PATTERN: &str = "Vanity<T> Zero-Sized Type (size_of == 0) / 14-pair Season involution / ThreefoldCord / MortalVessel dissolution";

/// Ecclesiastes 1:2 — Opening and closing refrain of Qoheleth (*hevel*, vapor).
pub const VANITY_OF_VANITIES: &str = "Vanity of vanities, all is vanity";

/// Ecclesiastes 12:13 — The conclusion of the whole matter.
pub const THE_WHOLE_DUTY_OF_MAN: &str =
    "Fear God, and keep his commandments: for this is the whole duty of man.";

// --- Chapters 1–2: Vanity<T> Zero-Sized Type & Endless Cycles Under the Sun ---

/// A 1,024-byte earthly kingdom of palaces, vineyards, and treasuries (Ecclesiastes 2:4–8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarthlyKingdom {
    pub treasury: [u8; 1024],
}

impl EarthlyKingdom {
    pub const fn vast_wealth() -> Self {
        Self {
            treasury: [0xFF; 1024],
        }
    }
}

/// Ecclesiastes 1:2, 2:11 — *Hevel* (vapor) as a Zero-Sized Type (`PhantomData<T>`).
/// Even `Vanity<EarthlyKingdom>` occupies strictly 0 bytes (`size_of == 0`).
#[derive(Debug, PartialEq, Eq)]
pub struct Vanity<T> {
    _vapor: PhantomData<T>,
}

impl<T> Vanity<T> {
    pub fn strive_after(possession: T) -> Self {
        drop(possession);
        Self {
            _vapor: PhantomData,
        }
    }
    pub const fn vapor() -> Self {
        Self {
            _vapor: PhantomData,
        }
    }
    pub const fn byte_weight(&self) -> usize {
        core::mem::size_of::<Self>()
    }
    pub const fn is_chasing_wind(&self) -> bool {
        core::mem::size_of::<Self>() == 0
    }
}

/// Ecclesiastes 1:7 — "All the rivers run into the sea; yet the sea is not full."
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sea {
    rivers_received: u64,
}

impl Sea {
    pub const fn new() -> Self {
        Self { rivers_received: 0 }
    }
    pub fn receive_river(&mut self, volume: u64) {
        self.rivers_received = self.rivers_received.saturating_add(volume);
    }
    pub const fn is_full(&self) -> bool {
        false
    }
    pub const fn rivers_received(&self) -> u64 {
        self.rivers_received
    }
}

// --- Chapter 3: 14 Opposite Pairs of Seasons (28 Times) & Eternity in Heart ---

/// Ecclesiastes 3:2–8 — All 28 appointed times under heaven in 14 opposite pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Born,
    Die,
    Plant,
    PluckUp,
    Kill,
    Heal,
    BreakDown,
    BuildUp,
    Weep,
    Laugh,
    Mourn,
    Dance,
    CastAwayStones,
    GatherStones,
    Embrace,
    RefrainFromEmbracing,
    Seek,
    Lose,
    Keep,
    CastAway,
    Rend,
    Sew,
    KeepSilence,
    Speak,
    Love,
    Hate,
    War,
    Peace,
}

/// Complete 14 canonical opposite pairs of Ecclesiastes 3:2–8.
pub const SEASON_PAIRS: [(Season, Season); 14] = [
    (Season::Born, Season::Die),
    (Season::Plant, Season::PluckUp),
    (Season::Kill, Season::Heal),
    (Season::BreakDown, Season::BuildUp),
    (Season::Weep, Season::Laugh),
    (Season::Mourn, Season::Dance),
    (Season::CastAwayStones, Season::GatherStones),
    (Season::Embrace, Season::RefrainFromEmbracing),
    (Season::Seek, Season::Lose),
    (Season::Keep, Season::CastAway),
    (Season::Rend, Season::Sew),
    (Season::KeepSilence, Season::Speak),
    (Season::Love, Season::Hate),
    (Season::War, Season::Peace),
];

impl Season {
    /// Strict involution returning the opposite appointed time (`s.opposite().opposite() == s`).
    pub const fn opposite(self) -> Self {
        match self {
            Self::Born => Self::Die,
            Self::Die => Self::Born,
            Self::Plant => Self::PluckUp,
            Self::PluckUp => Self::Plant,
            Self::Kill => Self::Heal,
            Self::Heal => Self::Kill,
            Self::BreakDown => Self::BuildUp,
            Self::BuildUp => Self::BreakDown,
            Self::Weep => Self::Laugh,
            Self::Laugh => Self::Weep,
            Self::Mourn => Self::Dance,
            Self::Dance => Self::Mourn,
            Self::CastAwayStones => Self::GatherStones,
            Self::GatherStones => Self::CastAwayStones,
            Self::Embrace => Self::RefrainFromEmbracing,
            Self::RefrainFromEmbracing => Self::Embrace,
            Self::Seek => Self::Lose,
            Self::Lose => Self::Seek,
            Self::Keep => Self::CastAway,
            Self::CastAway => Self::Keep,
            Self::Rend => Self::Sew,
            Self::Sew => Self::Rend,
            Self::KeepSilence => Self::Speak,
            Self::Speak => Self::KeepSilence,
            Self::Love => Self::Hate,
            Self::Hate => Self::Love,
            Self::War => Self::Peace,
            Self::Peace => Self::War,
        }
    }

    pub const fn chapter_three_verse(self) -> u8 {
        match self {
            Self::Born | Self::Die | Self::Plant | Self::PluckUp => 2,
            Self::Kill | Self::Heal | Self::BreakDown | Self::BuildUp => 3,
            Self::Weep | Self::Laugh | Self::Mourn | Self::Dance => 4,
            Self::CastAwayStones
            | Self::GatherStones
            | Self::Embrace
            | Self::RefrainFromEmbracing => 5,
            Self::Seek | Self::Lose | Self::Keep | Self::CastAway => 6,
            Self::Rend | Self::Sew | Self::KeepSilence | Self::Speak => 7,
            Self::Love | Self::Hate | Self::War | Self::Peace => 8,
        }
    }
}

/// Iterator walking through all 28 appointed seasons derived directly from [`SEASON_PAIRS`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SeasonCalendar {
    pair_index: usize,
    second_of_pair: bool,
}

impl Iterator for SeasonCalendar {
    type Item = Season;

    fn next(&mut self) -> Option<Self::Item> {
        let pair = SEASON_PAIRS.get(self.pair_index)?;
        let item = if self.second_of_pair {
            self.pair_index += 1;
            self.second_of_pair = false;
            pair.1
        } else {
            self.second_of_pair = true;
            pair.0
        };
        Some(item)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EternityInHeart;

impl EternityInHeart {
    const fn is_present(self) -> bool {
        true
    }
}

/// Ecclesiastes 3:11 — Eternity set in the human heart; mortal spans cannot fathom all God's work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HumanHeart {
    eternity: EternityInHeart,
    mortal_span_years: u32,
}

impl HumanHeart {
    pub const fn created(mortal_span_years: u32) -> Self {
        Self {
            eternity: EternityInHeart,
            mortal_span_years,
        }
    }

    pub const fn has_eternity_set(&self) -> bool {
        self.eternity.is_present()
    }
    pub const fn mortal_span_years(&self) -> u32 {
        self.mortal_span_years
    }
    pub const fn fathoms_entire_work_of_god(&self) -> bool {
        false
    }
}

// --- Chapter 4: Threefold Cord & Chapters 5–8: Vows and Mortality ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SingleStrand;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwofoldCord;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreefoldCord;

impl SingleStrand {
    pub const fn is_quickly_broken() -> bool {
        true
    }
    pub const fn join(self, _companion: SingleStrand) -> TwofoldCord {
        TwofoldCord
    }
}

impl TwofoldCord {
    pub const fn is_quickly_broken() -> bool {
        true
    }
    pub const fn lifts_fallen_companion(&self) -> bool {
        true
    }
    pub const fn braid(self, _third: SingleStrand) -> ThreefoldCord {
        ThreefoldCord
    }
}

impl ThreefoldCord {
    /// Ecclesiastes 4:12 — "And a threefold cord is not quickly broken."
    pub const fn is_quickly_broken() -> bool {
        false
    }
    pub const fn strands(&self) -> u8 {
        3
    }
}

/// Ecclesiastes 5:4–5 — Better not to vow than to vow and not pay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VowConduct {
    NoVowMade,
    VowedAndPaid,
    VowedAndDeferred,
}

pub const fn vow_is_wise(conduct: VowConduct) -> bool {
    matches!(conduct, VowConduct::NoVowMade | VowConduct::VowedAndPaid)
}

/// Ecclesiastes 8:8 — No authority can retain the spirit in the day of death.
pub const fn retain_spirit_in_death(royal_power: u64) -> bool {
    let _ = royal_power;
    false
}

// --- Chapters 9–11: Time & Chance, Bread Cast Upon the Waters ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contender {
    pub name: &'static str,
    pub speed: u32,
    pub strength: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeAndChance {
    ExpectedCourse,
    SuddenReversal,
}

/// Ecclesiastes 9:11 — "The race is not to the swift."
pub fn race_under_the_sun<'a>(
    swift: &'a Contender,
    steady: &'a Contender,
    providence: TimeAndChance,
) -> &'a Contender {
    match providence {
        TimeAndChance::ExpectedCourse if swift.speed >= steady.speed => swift,
        TimeAndChance::ExpectedCourse | TimeAndChance::SuddenReversal => steady,
    }
}

/// Ecclesiastes 9:11 — "Nor the battle to the strong."
pub fn battle_under_the_sun<'a>(
    strong: &'a Contender,
    humble: &'a Contender,
    providence: TimeAndChance,
) -> &'a Contender {
    match providence {
        TimeAndChance::ExpectedCourse if strong.strength >= humble.strength => strong,
        TimeAndChance::ExpectedCourse | TimeAndChance::SuddenReversal => humble,
    }
}

/// Ecclesiastes 11:1–2 — Bread cast upon the waters found after many days; seven or eight portions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CastBread {
    pub loaves: u32,
    pub days_elapsed: u32,
}

pub const fn find_bread_after_days(cast: CastBread) -> Option<u32> {
    if cast.loaves > 0 && cast.days_elapsed >= 7 {
        Some(cast.loaves)
    } else {
        None
    }
}

pub const fn diversified_wisely(portions: u8) -> bool {
    matches!(portions, 7..=8)
}

// --- Chapter 12: Remember Creator, Broken Silver Cord / Golden Bowl, Whole Duty ---

#[derive(Debug, PartialEq, Eq)]
pub struct SilverCord;
#[derive(Debug, PartialEq, Eq)]
pub struct GoldenBowl;
#[derive(Debug, PartialEq, Eq)]
pub struct FountainPitcher;
#[derive(Debug, PartialEq, Eq)]
pub struct CisternWheel;
#[derive(Debug, PartialEq, Eq)]
pub struct DustReturnedToEarth;
#[derive(Debug, PartialEq, Eq)]
pub struct SpiritReturnedToGod;

/// Ecclesiastes 12:1–7 — Mortal frame remembered in youth before its fragile emblems dissolve.
#[derive(Debug, PartialEq, Eq)]
pub struct MortalVessel {
    pub remembered_creator_in_youth: bool,
    pub silver_cord: SilverCord,
    pub golden_bowl: GoldenBowl,
    pub pitcher: FountainPitcher,
    pub cistern_wheel: CisternWheel,
}

impl MortalVessel {
    pub const fn in_youth(remember_creator: bool) -> Self {
        Self {
            remembered_creator_in_youth: remember_creator,
            silver_cord: SilverCord,
            golden_bowl: GoldenBowl,
            pitcher: FountainPitcher,
            cistern_wheel: CisternWheel,
        }
    }

    /// Consumes the mortal vessel: dust returns to earth, spirit returns to God (Eccl 12:6–7).
    pub const fn dissolve(self) -> (DustReturnedToEarth, SpiritReturnedToGod) {
        let Self {
            remembered_creator_in_youth: _,
            silver_cord: _,
            golden_bowl: _,
            pitcher: _,
            cistern_wheel: _,
        } = self;
        (DustReturnedToEarth, SpiritReturnedToGod)
    }
}

/// Ecclesiastes 12:13–14 — Final audit of the whole duty of man.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WholeDuty {
    pub fears_god: bool,
    pub keeps_commandments: bool,
}

pub const fn fulfills_whole_duty(duty: WholeDuty) -> bool {
    duty.fears_god && duty.keeps_commandments
}

// --- Book Witness Execution & Tests ---

pub fn execute() -> BookWitness {
    let vanity_kingdom = Vanity::strive_after(EarthlyKingdom::vast_wealth());
    let vanity_of_vanities: Vanity<Vanity<EarthlyKingdom>> = Vanity::strive_after(vanity_kingdom);
    let zst_ok = core::mem::size_of::<EarthlyKingdom>() == 1024
        && core::mem::size_of::<Vanity<EarthlyKingdom>>() == 0
        && vanity_of_vanities.byte_weight() == 0
        && vanity_of_vanities.is_chasing_wind();

    let mut sea = Sea::new();
    sea.receive_river(u64::MAX);
    let sea_ok = !sea.is_full() && sea.rivers_received() == u64::MAX;

    let seasons_ok = SEASON_PAIRS.len() == 14
        && SEASON_PAIRS
            .iter()
            .all(|&(a, b)| a.opposite() == b && b.opposite() == a && a != b)
        && SeasonCalendar::default().count() == 28;

    let heart = HumanHeart::created(70);
    let heart_ok = heart.has_eternity_set()
        && heart.mortal_span_years() == 70
        && !heart.fathoms_entire_work_of_god();

    let cord = SingleStrand.join(SingleStrand).braid(SingleStrand);
    let cord_ok = SingleStrand::is_quickly_broken()
        && TwofoldCord::is_quickly_broken()
        && !ThreefoldCord::is_quickly_broken()
        && cord.strands() == 3
        && vow_is_wise(VowConduct::VowedAndPaid)
        && !vow_is_wise(VowConduct::VowedAndDeferred)
        && !retain_spirit_in_death(u64::MAX);

    let swift = Contender {
        name: "Swift",
        speed: 100,
        strength: 95,
    };
    let steady = Contender {
        name: "Steady",
        speed: 60,
        strength: 50,
    };
    let ch09_11_ok = race_under_the_sun(&swift, &steady, TimeAndChance::SuddenReversal).name
        == "Steady"
        && battle_under_the_sun(&swift, &steady, TimeAndChance::SuddenReversal).name == "Steady"
        && find_bread_after_days(CastBread {
            loaves: 5,
            days_elapsed: 30,
        }) == Some(5)
        && find_bread_after_days(CastBread {
            loaves: 5,
            days_elapsed: 1,
        })
        .is_none()
        && diversified_wisely(7)
        && diversified_wisely(8);

    let youth = MortalVessel::in_youth(true);
    let remembered = youth.remembered_creator_in_youth;
    let (dust, spirit) = youth.dissolve();
    let ch12_ok = remembered
        && dust == DustReturnedToEarth
        && spirit == SpiritReturnedToGod
        && fulfills_whole_duty(WholeDuty {
            fears_god: true,
            keeps_commandments: true,
        })
        && !fulfills_whole_duty(WholeDuty {
            fears_god: true,
            keeps_commandments: false,
        })
        && VANITY_OF_VANITIES.contains("vanity")
        && THE_WHOLE_DUTY_OF_MAN.contains("Fear God");

    let passed = zst_ok && sea_ok && seasons_ok && heart_ok && cord_ok && ch09_11_ok && ch12_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn vanity_zst_and_fourteen_season_pairs() {
        amen!(core::mem::size_of::<EarthlyKingdom>(), 1024);
        amen!(core::mem::size_of::<Vanity<EarthlyKingdom>>(), 0);
        amen!(core::mem::size_of::<Vanity<[u8; 4096]>>(), 0);
        let vapor = Vanity::strive_after(EarthlyKingdom::vast_wealth());
        amen!(vapor.byte_weight(), 0);
        amen!(vapor.is_chasing_wind());
        amen!(Vanity::<EarthlyKingdom>::vapor(), vapor);

        amen!(SEASON_PAIRS.len(), 14);
        amen!(SeasonCalendar::default().count(), 28);
        for (first, second) in SEASON_PAIRS {
            amen!(first.opposite(), second);
            amen!(second.opposite(), first);
            amen!(first.chapter_three_verse(), second.chapter_three_verse());
        }
        let heart = HumanHeart::created(80);
        amen!(heart.has_eternity_set());
        amen!(heart.mortal_span_years(), 80);
        amen!(!heart.fathoms_entire_work_of_god());
    }

    #[test]
    fn threefold_cord_race_and_bread() {
        amen!(SingleStrand::is_quickly_broken());
        amen!(TwofoldCord::is_quickly_broken());
        amen!(!ThreefoldCord::is_quickly_broken());
        let pair = SingleStrand.join(SingleStrand);
        amen!(pair.lifts_fallen_companion());
        amen!(pair.braid(SingleStrand).strands(), 3);

        let swift = Contender {
            name: "Asahel",
            speed: 99,
            strength: 80,
        };
        let steady = Contender {
            name: "Underdog",
            speed: 45,
            strength: 40,
        };
        amen!(
            race_under_the_sun(&swift, &steady, TimeAndChance::SuddenReversal).name,
            "Underdog"
        );
        amen!(
            race_under_the_sun(&swift, &steady, TimeAndChance::ExpectedCourse).name,
            "Asahel"
        );
        amen!(
            battle_under_the_sun(&swift, &steady, TimeAndChance::SuddenReversal).name,
            "Underdog"
        );
        amen!(
            find_bread_after_days(CastBread {
                loaves: 12,
                days_elapsed: 40
            }),
            Some(12)
        );
        amen!(
            find_bread_after_days(CastBread {
                loaves: 0,
                days_elapsed: 40
            }),
            None
        );
        amen!(diversified_wisely(7));
        amen!(!diversified_wisely(1));
    }

    #[test]
    fn chapter_twelve_and_witness() {
        let vessel = MortalVessel::in_youth(true);
        amen!(vessel.remembered_creator_in_youth);
        amen!(
            vessel.dissolve(),
            (DustReturnedToEarth, SpiritReturnedToGod)
        );
        amen!(fulfills_whole_duty(WholeDuty {
            fears_god: true,
            keeps_commandments: true
        }));
        amen!(!fulfills_whole_duty(WholeDuty {
            fears_god: false,
            keeps_commandments: true
        }));
        amen!(
            THE_WHOLE_DUTY_OF_MAN,
            "Fear God, and keep his commandments: for this is the whole duty of man."
        );

        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 21);
        amen!(witness.chapters_modeled, 12);
    }
}
