//! # Book 59: James (5 Chapters)
//!
//! - **Ch. 1**: Trials producing patience and perfection; asking God for wisdom without doubting;
//!   temptation originating in lust rather than God; Hearers vs. Doers mirror check; pure religion.
//! - **Ch. 2**: No partiality under the Royal Law; violating one commandment breaks the whole law;
//!   [`bible_core::Faith<WithoutWorks>`] transitioning into living `Faith<WithWorks>` (Abraham &
//!   Rahab vs. dead belief).
//! - **Ch. 3**: Small bit, small rudder, small spark, and untamed tongue power-leverage ratios;
//!   fountain consistency invariant; heavenly vs. earthly wisdom.
//! - **Ch. 4–5**: Submitting to God and resisting the devil; vapor brevity of life (`IfTheLordWill`);
//!   withheld wages and Job's endurance; Elijah's effectual fervent prayer shutting and opening heaven.

use core::marker::PhantomData;

use bible_core::{BookWitness, Faith, WithWorks, WithoutWorks};

pub const BOOK_ID: u8 = 59;
pub const NAME: &str = "James";
pub const CHAPTERS: u16 = 5;
pub const PATTERN: &str = "Faith<WithoutWorks> -> Faith<WithWorks> typestate / Mirror check / Small rudder leverage / Elijah prayer";

/// James 2:8 — The Royal Law of Scripture.
pub const ROYAL_LAW: &str = "Thou shalt love thy neighbour as thyself.";

/// James 5:16 — Power of righteous intercession.
pub const FERVENT_PRAYER_MAXIM: &str =
    "The effectual fervent prayer of a righteous man availeth much.";

// --- Ch. 1: Trials Producing Patience, Asking for Wisdom, & Hearers vs. Doers Mirror ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnduranceMaturity {
    pub trials_endured: u16,
    pub patience_level: u16,
    pub lacking_nothing: bool,
}

impl EnduranceMaturity {
    /// James 1:2–4 — Trying of faith works patience; patience having its perfect work yields maturity.
    pub const fn endure_trials(trials: u16) -> Self {
        let patience = trials.saturating_mul(10);
        Self {
            trials_endured: trials,
            patience_level: patience,
            lacking_nothing: patience >= 100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoubleMindedWave {
    pub unstable_in_all_ways: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WisdomFromAbove {
    pub pure: bool,
    pub peaceable: bool,
    pub gentle: bool,
    pub full_of_mercy: bool,
    pub without_hypocrisy: bool,
}

/// James 1:5–8 & 3:17 — Ask in faith without wavering to receive heavenly wisdom.
pub const fn ask_god_for_wisdom(
    asks_in_faith_without_wavering: bool,
) -> Result<WisdomFromAbove, DoubleMindedWave> {
    if !asks_in_faith_without_wavering {
        return Err(DoubleMindedWave {
            unstable_in_all_ways: true,
        });
    }
    Ok(WisdomFromAbove {
        pure: true,
        peaceable: true,
        gentle: true,
        full_of_mercy: true,
        without_hypocrisy: true,
    })
}

/// James 1:13–15 — God tempts no man; temptation proceeds from one's own lust -> sin -> death.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralOrigin {
    FatherOfLights,
    OwnLust,
}

pub const fn source_of_temptation() -> MoralOrigin {
    MoralOrigin::OwnLust
}

/// James 1:22–25 — Mirror check distinguishing forgetful hearers from blessed doers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordResponse {
    HearerOnly,
    DoerOfTheWord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MirrorCheck {
    pub remembers_reflection: bool,
    pub blessed_in_deed: bool,
    pub self_deceived: bool,
}

pub const fn inspect_in_law_of_liberty(response: WordResponse) -> MirrorCheck {
    match response {
        WordResponse::HearerOnly => MirrorCheck {
            remembers_reflection: false,
            blessed_in_deed: false,
            self_deceived: true,
        },
        WordResponse::DoerOfTheWord => MirrorCheck {
            remembers_reflection: true,
            blessed_in_deed: true,
            self_deceived: false,
        },
    }
}

// --- Ch. 2: Partiality, Whole-Law Solidarity, & Faith<WithoutWorks> -> Faith<WithWorks> ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssemblySeating {
    pub rich_given_best_seat: bool,
    pub poor_told_stand_under_footstool: bool,
}

impl AssemblySeating {
    /// James 2:1–9 — Respecting persons commits sin and violates the Royal Law.
    pub const fn honors_royal_law(&self) -> bool {
        !(self.rich_given_best_seat && self.poor_told_stand_under_footstool)
    }
}

/// James 2:10 — Offending in even one point makes one guilty of breaking the whole law.
pub const fn guilty_of_all_law(points_offended: u16) -> bool {
    points_offended > 0
}

/// James 2:17–26 — Transitions dead `Faith<WithoutWorks>` into living `Faith<WithWorks>`.
pub const fn prove_faith_by_works(
    faith: Faith<WithoutWorks>,
    deed: &'static str,
) -> Faith<WithWorks> {
    faith.act_in_love(deed)
}

// --- Ch. 3: Small Bit, Small Rudder, Spark, & Untamed Tongue Leverage Ratio ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmallLeverage {
    HorseBit,
    ShipRudder,
    ForestSpark,
    HumanTongue,
}

impl SmallLeverage {
    pub const ALL: [Self; 4] = [
        Self::HorseBit,
        Self::ShipRudder,
        Self::ForestSpark,
        Self::HumanTongue,
    ];

    pub const fn component_weight_units(self) -> u32 {
        match self {
            Self::HorseBit => 1,
            Self::ShipRudder => 5,
            Self::ForestSpark => 1,
            Self::HumanTongue => 1,
        }
    }

    pub const fn steered_mass_units(self) -> u32 {
        match self {
            Self::HorseBit => 500,
            Self::ShipRudder => 10_000,
            Self::ForestSpark => 100_000,
            Self::HumanTongue => 1_000_000,
        }
    }

    /// James 3:3–6 — Disproportionate power ratio of tiny members over massive wholes.
    pub const fn power_ratio(self) -> u32 {
        self.steered_mass_units() / self.component_weight_units()
    }

    /// James 3:8 — "But the tongue can no man tame."
    pub const fn tamable_by_man(self) -> bool {
        !matches!(self, Self::HumanTongue)
    }
}

/// James 3:11–12 — A single fountain cannot consistently send forth both sweet and bitter water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechFountain {
    pub blesses_god: bool,
    pub curses_men_in_gods_image: bool,
}

impl SpeechFountain {
    pub const fn is_consistent(&self) -> bool {
        !(self.blesses_god && self.curses_men_in_gods_image)
    }
}

// --- Ch. 4–5: Submit to God, Vapor Life, & Elijah's Fervent Prayer ---

#[derive(Debug)]
pub struct ProudResistance;
#[derive(Debug)]
pub struct HumbleSubmission;

#[derive(Debug)]
pub struct SpiritualPosture<State> {
    pub believer: &'static str,
    pub receives_grace: bool,
    pub devil_fled: bool,
    _state: PhantomData<State>,
}

impl SpiritualPosture<ProudResistance> {
    pub const fn proud(believer: &'static str) -> Self {
        Self {
            believer,
            receives_grace: false,
            devil_fled: false,
            _state: PhantomData,
        }
    }

    /// James 4:6–7 — God resists the proud, gives grace to the humble; submit & devil flees.
    pub const fn submit_to_god_and_resist_devil(self) -> SpiritualPosture<HumbleSubmission> {
        let Self {
            believer,
            receives_grace: _,
            devil_fled: _,
            _state: _,
        } = self;
        SpiritualPosture {
            believer,
            receives_grace: true,
            devil_fled: true,
            _state: PhantomData,
        }
    }
}

/// James 4:13–15 — Human life is a vapor appearing briefly; plans belong under "If the Lord will."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeVapor {
    pub brief_duration_seconds: u32,
    pub subject_to_lords_will: bool,
}

impl LifeVapor {
    pub const fn plan_humbly(duration: u32) -> Self {
        Self {
            brief_duration_seconds: duration,
            subject_to_lords_will: true,
        }
    }

    pub const fn is_humble_plan(&self) -> bool {
        self.subject_to_lords_will
    }
}

/// James 5:17–18 — Elijah, a man of like passions, prayed for 3.5 years of drought, then rain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkyCondition {
    SealedDrought { months: u8 },
    AbundantRain { fruit_brought_forth: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElijahIntercession {
    pub man_of_like_passions: bool,
    pub sky: SkyCondition,
}

impl ElijahIntercession {
    pub const fn pray_for_drought() -> Self {
        Self {
            man_of_like_passions: true,
            sky: SkyCondition::SealedDrought { months: 42 },
        }
    }

    pub const fn pray_again_for_rain(self) -> Self {
        Self {
            man_of_like_passions: self.man_of_like_passions,
            sky: SkyCondition::AbundantRain {
                fruit_brought_forth: true,
            },
        }
    }
}

pub fn execute() -> BookWitness {
    let ch1_ok = EnduranceMaturity::endure_trials(10).lacking_nothing
        && !EnduranceMaturity::endure_trials(3).lacking_nothing
        && ask_god_for_wisdom(true).is_ok_and(|w| w.pure && w.peaceable && w.without_hypocrisy)
        && ask_god_for_wisdom(false).is_err()
        && source_of_temptation() == MoralOrigin::OwnLust
        && inspect_in_law_of_liberty(WordResponse::HearerOnly).self_deceived
        && inspect_in_law_of_liberty(WordResponse::DoerOfTheWord).blessed_in_deed;

    let dead_faith = Faith::<WithoutWorks>::confess("Thou believest that there is one God");
    let abraham_living = prove_faith_by_works(
        Faith::<WithoutWorks>::confess("Abraham believed God"),
        "Offered Isaac his son upon the altar (James 2:21)",
    );
    let rahab_living = prove_faith_by_works(
        Faith::<WithoutWorks>::confess("Rahab confessed the LORD"),
        "Received the messengers and sent them out another way (James 2:25)",
    );
    let biased = AssemblySeating {
        rich_given_best_seat: true,
        poor_told_stand_under_footstool: true,
    };
    let ch2_ok = !dead_faith.is_alive()
        && abraham_living.is_alive()
        && rahab_living.is_alive()
        && !biased.honors_royal_law()
        && guilty_of_all_law(1)
        && !guilty_of_all_law(0)
        && ROYAL_LAW.contains("neighbour");

    let ch3_ok = SmallLeverage::ALL.iter().all(|&m| m.power_ratio() >= 500)
        && SmallLeverage::ShipRudder.power_ratio() == 2_000
        && !SmallLeverage::HumanTongue.tamable_by_man()
        && SmallLeverage::HorseBit.tamable_by_man()
        && !SpeechFountain {
            blesses_god: true,
            curses_men_in_gods_image: true,
        }
        .is_consistent();

    let humbled = SpiritualPosture::proud("Humbled Disciple").submit_to_god_and_resist_devil();
    let vapor = LifeVapor::plan_humbly(3);
    let drought = ElijahIntercession::pray_for_drought();
    let rain = drought.pray_again_for_rain();
    let ch4_5_ok = humbled.receives_grace
        && humbled.devil_fled
        && vapor.is_humble_plan()
        && matches!(drought.sky, SkyCondition::SealedDrought { months: 42 })
        && matches!(
            rain.sky,
            SkyCondition::AbundantRain {
                fruit_brought_forth: true
            }
        )
        && FERVENT_PRAYER_MAXIM.contains("availeth much");

    let passed = ch1_ok && ch2_ok && ch3_ok && ch4_5_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn james_witness_and_faith_typestate() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let dead = Faith::<WithoutWorks>::confess("Even the devils believe and tremble");
        amen!(!dead.is_alive());
        let alive = prove_faith_by_works(dead, "Clothed and fed a destitute brother");
        amen!(alive.is_alive());
    }

    #[test]
    fn rudder_leverage_mirror_and_elijah_prayer() {
        amen!(SmallLeverage::ShipRudder.power_ratio() > 1_000);
        amen!(SmallLeverage::HumanTongue.power_ratio() > SmallLeverage::ShipRudder.power_ratio());
        amen!(!SmallLeverage::HumanTongue.tamable_by_man());

        let hearer = inspect_in_law_of_liberty(WordResponse::HearerOnly);
        amen!(!hearer.remembers_reflection);
        amen!(hearer.self_deceived);

        let doer = inspect_in_law_of_liberty(WordResponse::DoerOfTheWord);
        amen!(doer.remembers_reflection);
        amen!(doer.blessed_in_deed);

        let wave = ask_god_for_wisdom(false).expect_err("doubter receives wave");
        amen!(wave.unstable_in_all_ways);

        let drought = ElijahIntercession::pray_for_drought();
        amen!(drought.man_of_like_passions);
        amen!(drought.sky, SkyCondition::SealedDrought { months: 42 });
        let rain = drought.pray_again_for_rain();
        amen!(
            rain.sky,
            SkyCondition::AbundantRain {
                fruit_brought_forth: true
            }
        );
    }
}
