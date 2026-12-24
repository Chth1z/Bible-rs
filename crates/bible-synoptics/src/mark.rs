//! # Book 41: Gospel According to Mark (16 Chapters)
//!
//! Gospel of the Suffering Servant ("immediately" / `euthys`): rapid zero-latency
//! inauguration, forgiving sins before healing the paralytic via typestate, instant
//! storm calming (`Peace, be still`), Gerasene Legion (2,000 swine), 12-year
//! hemorrhaging woman healed by active faith, Jairus's daughter (`Talitha cumi`),
//! three Passion predictions, Mark 10:45 ransom manifesto, blind Bartimaeus, fig tree
//! & Temple cleansing, widow's two mites (`Ord`), top-to-bottom torn veil, and Easter dawn.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;
use core::time::Duration;

use bible_core::{BookWitness, Faith, Sin, WithWorks, Word};

pub const BOOK_ID: u8 = 41;
pub const NAME: &str = "Mark";
pub const CHAPTERS: u16 = 16;
pub const PATTERN: &str = "Zero-latency euthys transitions / Forgive-before-heal typestate / Custom Ord widow's mites / Top-to-bottom torn veil";

pub const SERVANT_MOTTO: &str =
    "For even the Son of man came not to be ministered unto, but to minister (Mark 10:45)";
pub const FULL_RANSOM_VERSE: &str = "For even the Son of man came not to be ministered unto, but to minister, and to give his life a ransom for many";
pub const EUTHYS_OCCURRENCES: usize = 41;

// --- Ch 1: Rapid-Fire Zero-Latency Inauguration ("Immediately" / `euthys`) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InaugurationStep {
    JohnPreparedWay,
    BaptizedInJordan,
    DrivenIntoWilderness,
    CalledFishermen,
    CleansedLeper,
}

impl InaugurationStep {
    pub const ALL: [Self; 5] = [
        Self::JohnPreparedWay,
        Self::BaptizedInJordan,
        Self::DrivenIntoWilderness,
        Self::CalledFishermen,
        Self::CleansedLeper,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImmediateInauguration {
    completed: usize,
    pub elapsed: Duration,
}

impl ImmediateInauguration {
    pub const fn new() -> Self {
        Self {
            completed: 0,
            elapsed: Duration::ZERO,
        }
    }

    /// Mark 1 — Advances each inaugural act with zero latency (`euthys`).
    pub fn act_immediately(&mut self) -> Option<InaugurationStep> {
        let step = *InaugurationStep::ALL.get(self.completed)?;
        self.completed += 1;
        Some(step)
    }

    pub const fn completed_steps(&self) -> usize {
        self.completed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeperState {
    Unclean,
    Clean,
}

impl LeperState {
    pub const fn touch_and_cleanse(self) -> (Word, Self) {
        (Word("I will; be thou clean"), Self::Clean)
    }
}

// --- Ch 2: Paralytic Lowered Through Roof — Forgiving Sins Before Healing Legs ---

#[derive(Debug)]
pub struct UnforgivenParalytic;
#[derive(Debug)]
pub struct SinsForgiven;
#[derive(Debug)]
pub struct WalkingHealed;

/// Mark 2:1-12 — Typestate proving authority to forgive sins precedes physical healing.
#[derive(Debug)]
pub struct Paralytic<State> {
    pub lowered_through_roof: bool,
    sins: Vec<Sin>,
    _state: PhantomData<State>,
}

impl Paralytic<UnforgivenParalytic> {
    pub fn lower_through_roof(sins: Vec<Sin>) -> Self {
        Self {
            lowered_through_roof: true,
            sins,
            _state: PhantomData,
        }
    }
    pub fn sin_count(&self) -> usize {
        self.sins.len()
    }

    /// Mark 2:5 — "Son, thy sins be forgiven thee" must occur before walking.
    pub fn forgive_sins(mut self) -> (Paralytic<SinsForgiven>, usize) {
        let forgiven = self.sins.len();
        self.sins.clear();
        (
            Paralytic {
                lowered_through_roof: self.lowered_through_roof,
                sins: self.sins,
                _state: PhantomData,
            },
            forgiven,
        )
    }
}

impl Paralytic<SinsForgiven> {
    /// Mark 2:11 — "Arise, and take up thy bed, and go thy way into thine house."
    pub fn take_up_bed_and_walk(self) -> Paralytic<WalkingHealed> {
        Paralytic {
            lowered_through_roof: self.lowered_through_roof,
            sins: self.sins,
            _state: PhantomData,
        }
    }
}

impl Paralytic<WalkingHealed> {
    pub fn is_forgiven_and_walking(&self) -> bool {
        self.lowered_through_roof && self.sins.is_empty()
    }
}

// --- Ch 4: Zero-Latency Storm Calming ("Peace, be still") ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeaState {
    FuriousSquall,
    CompletelyCalm,
}

pub const REBUKE_WORD: Word = Word("Peace, be still");

/// Mark 4:39 — Immediate zero-latency silencing of wind and waves.
pub fn calm_storm(sea: &mut SeaState) {
    *sea = SeaState::CompletelyCalm;
}

pub fn rebuke_wind_and_sea(sea: &mut SeaState) -> (Word, Duration) {
    calm_storm(sea);
    (REBUKE_WORD, Duration::ZERO)
}

// --- Ch 5: Gerasene Legion (2,000 Swine), Hemorrhaging Woman (12 yr), & Jairus's Daughter ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeraseneDeliverance {
    pub expelled_name: &'static str,
    pub swine_drowned: u16,
    pub clothed_and_in_right_mind: bool,
}

pub const fn cast_out_legion(swine_herd: u16) -> Result<GeraseneDeliverance, &'static str> {
    if swine_herd == 2_000 {
        Ok(GeraseneDeliverance {
            expelled_name: "Legion",
            swine_drowned: swine_herd,
            clothed_and_in_right_mind: true,
        })
    } else {
        Err("Mark 5:13 records about two thousand swine")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HemorrhagingWoman {
    pub years_afflicted: u8,
    pub healed: bool,
}

impl HemorrhagingWoman {
    pub const fn twelve_years_suffering() -> Self {
        Self {
            years_afflicted: 12,
            healed: false,
        }
    }

    /// Mark 5:27-34 — Active faith (`Faith<WithWorks>`) touching his garment heals instantly.
    pub fn touch_garment_in_faith(&mut self, faith: &Faith<WithWorks>) -> &'static str {
        if faith.is_alive() {
            self.healed = true;
        }
        "Daughter, thy faith hath made thee whole; go in peace"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GirlState {
    AsleepInDeath,
    RisenAndWalking { age_years: u8 },
}

/// Mark 5:41-42 — "Talitha cumi" raises Jairus's twelve-year-old daughter immediately.
pub const fn talitha_cumi(_state: GirlState) -> (Word, GirlState) {
    (
        Word("Talitha cumi"),
        GirlState::RisenAndWalking { age_years: 12 },
    )
}

// --- Ch 8-10: Three Passion Predictions, Ransom Manifesto (10:45), & Blind Bartimaeus ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassionPrediction {
    pub reference: &'static str,
    pub delivered_to_death: bool,
    pub rise_after_three_days: bool,
}

pub const PASSION_PREDICTIONS: [PassionPrediction; 3] = [
    PassionPrediction {
        reference: "Mark 8:31",
        delivered_to_death: true,
        rise_after_three_days: true,
    },
    PassionPrediction {
        reference: "Mark 9:31",
        delivered_to_death: true,
        rise_after_three_days: true,
    },
    PassionPrediction {
        reference: "Mark 10:33-34",
        delivered_to_death: true,
        rise_after_three_days: true,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RansomManifesto {
    pub motto: &'static str,
    pub full_declaration: &'static str,
    pub came_to_serve: bool,
    pub life_as_ransom_for_many: bool,
}

pub const RANSOM_MANIFESTO: RansomManifesto = RansomManifesto {
    motto: SERVANT_MOTTO,
    full_declaration: FULL_RANSOM_VERSE,
    came_to_serve: true,
    life_as_ransom_for_many: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bartimaeus {
    pub can_see: bool,
    pub cries_count: u8,
    pub following_in_the_way: bool,
}

impl Bartimaeus {
    pub const fn blind_by_jericho() -> Self {
        Self {
            can_see: false,
            cries_count: 1,
            following_in_the_way: false,
        }
    }
    pub const fn cry_out_the_more(mut self) -> Self {
        self.cries_count = self.cries_count.saturating_add(1);
        self
    }
    pub const fn receive_sight(mut self) -> Self {
        self.can_see = true;
        self.following_in_the_way = true;
        self
    }
}

// --- Ch 11-16: Fig Tree, Temple Cleansing, Widow's Mites `Ord`, Torn Veil, & Easter ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FigTreeState {
    Fruitful,
    WitheredFromRoots,
}

pub const fn inspect_fig_tree(has_fruit: bool) -> FigTreeState {
    if has_fruit {
        FigTreeState::Fruitful
    } else {
        FigTreeState::WitheredFromRoots
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleansedTemple {
    pub tables_overturned: usize,
    pub house_of_prayer_for_all_nations: bool,
}

pub fn cleanse_temple(merchant_tables: &mut Vec<&'static str>) -> CleansedTemple {
    let tables_overturned = merchant_tables.len();
    merchant_tables.clear();
    CleansedTemple {
        tables_overturned,
        house_of_prayer_for_all_nations: true,
    }
}

/// Mark 12:41-44 — Proportional generosity ranking: two mites (100%) outrank rich surplus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreasuryOffering {
    pub giver: &'static str,
    pub coins_given: u64,
    pub total_wealth: u64,
}

impl TreasuryOffering {
    pub const fn new(giver: &'static str, coins_given: u64, total_wealth: u64) -> Self {
        Self {
            giver,
            coins_given,
            total_wealth,
        }
    }
    pub const fn percent_of_livelihood(&self) -> u64 {
        if self.total_wealth == 0 {
            0
        } else {
            let scaled = self.coins_given as u128 * 100;
            (scaled / self.total_wealth as u128) as u64
        }
    }
}

impl Ord for TreasuryOffering {
    fn cmp(&self, other: &Self) -> Ordering {
        let ratio_ord = match (self.total_wealth, other.total_wealth) {
            (0, 0) => Ordering::Equal,
            (0, _) => Ordering::Less,
            (_, 0) => Ordering::Greater,
            (w1, w2) => {
                let lhs = u128::from(self.coins_given) * u128::from(w2);
                let rhs = u128::from(other.coins_given) * u128::from(w1);
                lhs.cmp(&rhs)
            }
        };
        ratio_ord
            .then_with(|| self.coins_given.cmp(&other.coins_given))
            .then_with(|| self.total_wealth.cmp(&other.total_wealth))
            .then_with(|| self.giver.cmp(other.giver))
    }
}

impl PartialOrd for TreasuryOffering {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TearDirection {
    TopToBottom,
    BottomToTop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TempleVeil {
    pub torn: bool,
    pub direction: Option<TearDirection>,
    pub parted_in_two: bool,
}

pub fn rend_veil_at_death(veil: &mut TempleVeil) {
    veil.torn = true;
    veil.direction = Some(TearDirection::TopToBottom);
    veil.parted_in_two = true;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CenturionConfession {
    pub speaker: &'static str,
    pub declaration: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResurrectionMorning {
    pub stone_rolled_away: bool,
    pub witnesses: [&'static str; 3],
    pub proclamation: &'static str,
    pub meets_in_galilee: bool,
}

pub const CENTURION_CONFESSION: CenturionConfession = CenturionConfession {
    speaker: "Roman Centurion",
    declaration: "Truly this man was the Son of God",
};

pub const EASTER_MORNING: ResurrectionMorning = ResurrectionMorning {
    stone_rolled_away: true,
    witnesses: ["Mary Magdalene", "Mary the mother of James", "Salome"],
    proclamation: "He is risen; he is not here",
    meets_in_galilee: true,
};

pub fn execute() -> BookWitness {
    let mut init = ImmediateInauguration::new();
    while init.act_immediately().is_some() {}
    let (cleanse_word, leper) = LeperState::Unclean.touch_and_cleanse();
    let ch1_ok = init.completed_steps() == 5
        && init.elapsed == Duration::ZERO
        && cleanse_word == Word("I will; be thou clean")
        && leper == LeperState::Clean;

    let paralytic = Paralytic::lower_through_roof(vec![Sin::new("Mark 2:5", "Unforgiven debt")]);
    let (forgiven, sin_count) = paralytic.forgive_sins();
    let ch2_ok = sin_count == 1 && forgiven.take_up_bed_and_walk().is_forgiven_and_walking();

    let mut sea = SeaState::FuriousSquall;
    let (word, storm_latency) = rebuke_wind_and_sea(&mut sea);
    let ch4_ok =
        sea == SeaState::CompletelyCalm && word == REBUKE_WORD && storm_latency == Duration::ZERO;

    let legion = cast_out_legion(2_000);
    let active_faith = Faith::confess("If I may touch but his clothes, I shall be whole")
        .act_in_love("Pressed through the crowd and touched his garment");
    let mut woman = HemorrhagingWoman::twelve_years_suffering();
    let blessing = woman.touch_garment_in_faith(&active_faith);
    let (aramaic, girl) = talitha_cumi(GirlState::AsleepInDeath);
    let ch5_ok = legion.is_ok_and(|d| d.swine_drowned == 2_000 && d.clothed_and_in_right_mind)
        && woman.years_afflicted == 12
        && woman.healed
        && blessing.contains("made thee whole")
        && aramaic == Word("Talitha cumi")
        && girl == GirlState::RisenAndWalking { age_years: 12 };

    let bartimaeus = Bartimaeus::blind_by_jericho()
        .cry_out_the_more()
        .receive_sight();
    let ch8_10_ok = PASSION_PREDICTIONS
        .iter()
        .all(|p| p.delivered_to_death && p.rise_after_three_days)
        && RANSOM_MANIFESTO.came_to_serve
        && RANSOM_MANIFESTO.life_as_ransom_for_many
        && RANSOM_MANIFESTO.motto == SERVANT_MOTTO
        && bartimaeus.can_see
        && bartimaeus.following_in_the_way
        && bartimaeus.cries_count == 2;

    let mut tables = vec!["Moneychangers", "Dove Sellers"];
    let temple = cleanse_temple(&mut tables);
    let widow = TreasuryOffering::new("Poor Widow", 2, 2);
    let rich = TreasuryOffering::new("Rich Donor", 10_000, 1_000_000);
    let mut veil = TempleVeil::default();
    rend_veil_at_death(&mut veil);
    let ch11_16_ok = inspect_fig_tree(false) == FigTreeState::WitheredFromRoots
        && tables.is_empty()
        && temple.tables_overturned == 2
        && temple.house_of_prayer_for_all_nations
        && widow > rich
        && widow.percent_of_livelihood() == 100
        && veil.torn
        && veil.direction == Some(TearDirection::TopToBottom)
        && veil.parted_in_two
        && CENTURION_CONFESSION.declaration.contains("Son of God")
        && EASTER_MORNING.stone_rolled_away
        && EASTER_MORNING.meets_in_galilee;

    let passed = ch1_ok && ch2_ok && ch4_ok && ch5_ok && ch8_10_ok && ch11_16_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn mark_witness_and_widow_mites_ranking_verify() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        let widow = TreasuryOffering::new("Poor Widow", 2, 2);
        let rich = TreasuryOffering::new("Wealthy Scribe", 50_000, 5_000_000);
        amen!(widow > rich);
        amen!(widow.percent_of_livelihood(), 100);
        amen!(rich.percent_of_livelihood(), 1);
    }

    #[test]
    fn mark_negative_and_edge_cases() {
        amen!(cast_out_legion(500).is_err());
        amen!(inspect_fig_tree(true), FigTreeState::Fruitful);
        let paralytic = Paralytic::lower_through_roof(vec![
            Sin::new("Mark 2:5", "Debt A"),
            Sin::new("Mark 2:5", "Debt B"),
        ]);
        amen!(paralytic.sin_count(), 2);
        let (forgiven, count) = paralytic.forgive_sins();
        amen!(count, 2);
        amen!(forgiven.take_up_bed_and_walk().is_forgiven_and_walking());
        let zero_wealth = TreasuryOffering::new("Destitute", 0, 0);
        amen!(zero_wealth.percent_of_livelihood(), 0);
        amen!(zero_wealth < TreasuryOffering::new("Small", 1, 10));
        let mut sea = SeaState::FuriousSquall;
        calm_storm(&mut sea);
        amen!(sea, SeaState::CompletelyCalm);
    }
}
