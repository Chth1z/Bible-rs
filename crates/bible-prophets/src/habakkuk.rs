//! # Book 35: Habakkuk — The Just Shall Live by Faith & Unconditional Joy
//!
//! Models the 3-chapter dialogue from perplexed lament to triumphant trust:
//! - Ch 1: Two prophetic complaints ("How long?" and "Why do the wicked devour the
//!   righteous?") met by God's astonishing decree raising the Chaldeans.
//! - Ch 2: Standing on the [`Watchtower`], awaiting the [`TarryingVision`] (`Future`
//!   resolved via `bible_core::block_on`), inscribing [`JUST_BY_FAITH`] ("The just
//!   shall live by his faith" — quoted in Rom 1:17, Gal 3:11, Heb 10:38), and the
//!   [`FIVE_WOES`] against Babylon.
//! - Ch 3: Shigionoth prayer ("in wrath remember mercy"), [`rejoice_despite_scarcity`]
//!   holding even when all six agrarian yields are zero, and hinds' feet on high places.

use bible_core::{BookWitness, Faith, WithWorks, block_on};
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::task::{Context, Poll};

pub const BOOK_ID: u8 = 35;
pub const NAME: &str = "Habakkuk";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Two-complaint dialogue / Watchtower async Future / JUST_BY_FAITH const / Five woes / Zero-harvest joy invariant";

/// Habakkuk 2:4 — Cornerstone verse cited in Romans 1:17, Galatians 3:11, and Hebrews 10:38.
pub const JUST_BY_FAITH: &str = "The just shall live by his faith";
pub const EARTH_FILLED_WITH_GLORY: &str = "For the earth shall be filled with the knowledge of the glory of the LORD, as the waters cover the sea";
pub const HOLY_TEMPLE_SILENCE: &str =
    "But the LORD is in his holy temple: let all the earth keep silence before him";

// --- Ch 1: Two Complaints ("How Long?") and Divine Replies ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProphetComplaint {
    HowLongUncheckedViolence,
    WhyTreacherousDevourRighteous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineAnswer {
    pub reference: &'static str,
    pub declaration: &'static str,
    pub raises_chaldeans: bool,
    pub promises_appointed_reckoning: bool,
}

pub const fn answer_complaint(complaint: ProphetComplaint) -> DivineAnswer {
    match complaint {
        ProphetComplaint::HowLongUncheckedViolence => DivineAnswer {
            reference: "Habakkuk 1:5-11",
            declaration: "I raise up the Chaldeans, that bitter and hasty nation",
            raises_chaldeans: true,
            promises_appointed_reckoning: false,
        },
        ProphetComplaint::WhyTreacherousDevourRighteous => DivineAnswer {
            reference: "Habakkuk 2:2-4",
            declaration: "The vision is yet for an appointed time; it will surely come",
            raises_chaldeans: false,
            promises_appointed_reckoning: true,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChaldeanEmpire {
    pub bitter_and_hasty: bool,
    pub sacrifices_to_own_net: bool,
    pub imputes_power_to_god: bool,
}

impl ChaldeanEmpire {
    pub const fn invading_babylon() -> Self {
        Self {
            bitter_and_hasty: true,
            sacrifices_to_own_net: true,
            imputes_power_to_god: true,
        }
    }

    pub const fn incurs_guilt(&self) -> bool {
        self.sacrifices_to_own_net || self.imputes_power_to_god
    }
}

// --- Ch 2: Watchtower Wait (Future), Plain Tables, Just by Faith, and Five Woes ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InscribedTables {
    pub vision: &'static str,
    pub plain_for_runner: bool,
    pub tarried_yet_arrived: bool,
}

/// Habakkuk 2:3 — "Though it tarry, wait for it; because it will surely come, it will not tarry."
#[derive(Debug)]
pub struct TarryingVision {
    remaining_tarry_polls: u8,
}

impl TarryingVision {
    pub const fn for_appointed_time(tarry_polls: u8) -> Self {
        Self {
            remaining_tarry_polls: tarry_polls,
        }
    }
}

impl Future for TarryingVision {
    type Output = InscribedTables;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining_tarry_polls == 0 {
            Poll::Ready(InscribedTables {
                vision: JUST_BY_FAITH,
                plain_for_runner: true,
                tarried_yet_arrived: true,
            })
        } else {
            self.remaining_tarry_polls -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watching;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inscribed;

/// Habakkuk 2:1-4 — Standing upon the watchtower until the LORD inscribes the plain vision.
#[derive(Debug, PartialEq, Eq)]
pub struct Watchtower<State> {
    pub watchman: &'static str,
    tables: Option<InscribedTables>,
    _state: PhantomData<State>,
}

impl Watchtower<Watching> {
    pub const fn stand_upon_watch(watchman: &'static str) -> Self {
        Self {
            watchman,
            tables: None,
            _state: PhantomData,
        }
    }

    pub fn wait_for_vision(self, tarry_polls: u8) -> Watchtower<Inscribed> {
        let tables = block_on(TarryingVision::for_appointed_time(tarry_polls));
        Watchtower {
            watchman: self.watchman,
            tables: Some(tables),
            _state: PhantomData,
        }
    }
}

impl Watchtower<Inscribed> {
    pub const fn tables(&self) -> Option<InscribedTables> {
        self.tables
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoulPosture {
    PuffedUpInPride,
    SteadfastInFaith,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoulVerdict {
    pub upright: bool,
    pub shall_live: bool,
    pub verdict: &'static str,
}

pub const fn evaluate_soul(posture: SoulPosture) -> SoulVerdict {
    match posture {
        SoulPosture::PuffedUpInPride => SoulVerdict {
            upright: false,
            shall_live: false,
            verdict: "His soul which is lifted up is not upright in him",
        },
        SoulPosture::SteadfastInFaith => SoulVerdict {
            upright: true,
            shall_live: true,
            verdict: JUST_BY_FAITH,
        },
    }
}

pub const fn live_by_faithful_endurance() -> Faith<WithWorks> {
    Faith::confess(JUST_BY_FAITH).act_in_love("Waited patiently upon the watchtower")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BabylonianIndictment {
    Plunderer,
    UnjustGain,
    BloodBuiltCity,
    CupOfWrath,
    SpeechlessIdol,
}

/// Habakkuk 2:6-19 — The five taunt-song woes pronounced against arrogant empire.
pub const FIVE_WOES: [(BabylonianIndictment, &str); 5] = [
    (
        BabylonianIndictment::Plunderer,
        "Woe to him that increaseth that which is not his",
    ),
    (
        BabylonianIndictment::UnjustGain,
        "Woe to him that coveteth an evil covetousness to his house",
    ),
    (
        BabylonianIndictment::BloodBuiltCity,
        "Woe to him that buildeth a town with blood",
    ),
    (
        BabylonianIndictment::CupOfWrath,
        "Woe unto him that giveth his neighbour drink",
    ),
    (
        BabylonianIndictment::SpeechlessIdol,
        "Woe unto him that saith to the wood, Awake; to the dumb stone, Arise",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarvedIdol {
    pub material: &'static str,
    pub overlaid_with_gold_and_silver: bool,
}

impl CarvedIdol {
    /// Habakkuk 2:19 — "There is no breath at all in the midst of it."
    pub const fn has_breath(&self) -> bool {
        let _ = self.overlaid_with_gold_and_silver;
        false
    }
}

// --- Ch 3: Shigionoth Prayer, Unconditional Zero-Harvest Joy, and Hinds' Feet ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShigionothPrayer {
    pub revive_thy_work: bool,
    pub in_wrath_remember_mercy: bool,
    pub glory_covered_heavens: bool,
}

pub const fn pray_on_shigionoth() -> ShigionothPrayer {
    ShigionothPrayer {
        revive_thy_work: true,
        in_wrath_remember_mercy: true,
        glory_covered_heavens: true,
    }
}

/// Habakkuk 3:17 — All six pillars of Judah's agrarian economy stripped to zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarvestLedger {
    pub fig_blossoms: u32,
    pub vine_fruit: u32,
    pub olive_yield: u32,
    pub field_food: u32,
    pub flock_in_fold: u32,
    pub herd_in_stalls: u32,
}

impl HarvestLedger {
    pub const fn total_famine() -> Self {
        Self {
            fig_blossoms: 0,
            vine_fruit: 0,
            olive_yield: 0,
            field_food: 0,
            flock_in_fold: 0,
            herd_in_stalls: 0,
        }
    }

    pub const fn total_provisions(&self) -> u32 {
        self.fig_blossoms
            .saturating_add(self.vine_fruit)
            .saturating_add(self.olive_yield)
            .saturating_add(self.field_food)
            .saturating_add(self.flock_in_fold)
            .saturating_add(self.herd_in_stalls)
    }

    pub const fn is_total_scarcity(&self) -> bool {
        self.total_provisions() == 0
    }

    /// Habakkuk 3:18 — "Yet I will rejoice in the LORD, I will joy in the God of my salvation."
    pub const fn yet_will_i_rejoice(&self) -> bool {
        let _ = self.total_provisions();
        true
    }
}

/// Habakkuk 3:17-18 — Unconditional joy invariant: even when fig blossoms, vines, olives,
/// fields, flocks, and herds all stand at zero, covenant joy in the God of salvation holds.
pub const fn rejoice_despite_scarcity(
    fig_blossoms: u32,
    vine_fruit: u32,
    olive_yield: u32,
    field_food: u32,
    flock_in_fold: u32,
    herd_in_stalls: u32,
) -> bool {
    let ledger = HarvestLedger {
        fig_blossoms,
        vine_fruit,
        olive_yield,
        field_food,
        flock_in_fold,
        herd_in_stalls,
    };
    ledger.yet_will_i_rejoice()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TremblingInTroubles;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HindsFeetOnHighPlaces;

/// Habakkuk 3:16-19 — Transforms trembling into sure-footed ascent upon high places.
#[derive(Debug, PartialEq, Eq)]
pub struct ProphetStrength<State> {
    pub source: &'static str,
    _state: PhantomData<State>,
}

impl ProphetStrength<TremblingInTroubles> {
    pub const fn hearing_report() -> Self {
        Self {
            source: "The LORD God is my strength",
            _state: PhantomData,
        }
    }

    pub const fn grant_hinds_feet(self) -> ProphetStrength<HindsFeetOnHighPlaces> {
        ProphetStrength {
            source: self.source,
            _state: PhantomData,
        }
    }
}

impl ProphetStrength<HindsFeetOnHighPlaces> {
    pub const fn walks_upon_high_places(&self) -> bool {
        true
    }
}

/// Executes and verifies the full 3-chapter Habakkuk witness.
pub fn execute() -> BookWitness {
    let first_reply = answer_complaint(ProphetComplaint::HowLongUncheckedViolence);
    let second_reply = answer_complaint(ProphetComplaint::WhyTreacherousDevourRighteous);
    let babylon = ChaldeanEmpire::invading_babylon();
    let tables = Watchtower::stand_upon_watch("Habakkuk")
        .wait_for_vision(3)
        .tables();
    let proud = evaluate_soul(SoulPosture::PuffedUpInPride);
    let righteous = evaluate_soul(SoulPosture::SteadfastInFaith);
    let idol = CarvedIdol {
        material: "Wood and dumb stone",
        overlaid_with_gold_and_silver: true,
    };
    let prayer = pray_on_shigionoth();
    let zero_harvest = HarvestLedger::total_famine();

    let passed = first_reply.raises_chaldeans
        && second_reply.promises_appointed_reckoning
        && babylon.bitter_and_hasty
        && babylon.incurs_guilt()
        && tables.is_some_and(|t| {
            t.vision == JUST_BY_FAITH && t.plain_for_runner && t.tarried_yet_arrived
        })
        && !proud.upright
        && !proud.shall_live
        && righteous.upright
        && righteous.shall_live
        && righteous.verdict == JUST_BY_FAITH
        && live_by_faithful_endurance().is_alive()
        && FIVE_WOES.len() == 5
        && !idol.has_breath()
        && EARTH_FILLED_WITH_GLORY.contains("waters cover the sea")
        && HOLY_TEMPLE_SILENCE.contains("keep silence")
        && prayer.revive_thy_work
        && prayer.in_wrath_remember_mercy
        && prayer.glory_covered_heavens
        && zero_harvest.is_total_scarcity()
        && rejoice_despite_scarcity(0, 0, 0, 0, 0, 0)
        && rejoice_despite_scarcity(10, 25, 14, 80, 40, 12)
        && ProphetStrength::hearing_report()
            .grant_hinds_feet()
            .walks_upon_high_places();

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn habakkuk_witness_watchtower_and_faith() {
        let w = execute();
        amen!(w.id, 35);
        amen!(w.name, "Habakkuk");
        amen!(w.chapters_modeled, 3);
        amen!(w.passed);
        amen!(JUST_BY_FAITH, "The just shall live by his faith");

        let tables = Watchtower::stand_upon_watch("Habakkuk")
            .wait_for_vision(5)
            .tables()
            .expect("appointed vision surely arrives");
        amen!(tables.vision, JUST_BY_FAITH);
        amen!(tables.plain_for_runner);

        amen!(!evaluate_soul(SoulPosture::PuffedUpInPride).upright);
        let just = evaluate_soul(SoulPosture::SteadfastInFaith);
        amen!(just.upright);
        amen!(just.verdict, JUST_BY_FAITH);
    }

    #[test]
    fn unconditional_joy_invariant_and_woes() {
        amen!(rejoice_despite_scarcity(0, 0, 0, 0, 0, 0));
        amen!(rejoice_despite_scarcity(0, 0, 0, 0, 0, 1));
        amen!(rejoice_despite_scarcity(100, 200, 300, 400, 500, 600));

        let famine = HarvestLedger::total_famine();
        amen!(famine.is_total_scarcity());
        amen!(famine.yet_will_i_rejoice());

        let idol = CarvedIdol {
            material: "Graven image",
            overlaid_with_gold_and_silver: true,
        };
        amen!(!idol.has_breath());
        amen!(FIVE_WOES.len(), 5);
        amen!(
            ProphetStrength::hearing_report()
                .grant_hinds_feet()
                .walks_upon_high_places()
        );
    }
}
