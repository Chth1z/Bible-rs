//! # Book 61: 2 Peter (3 Chapters)
//!
//! - **Ch. 1**: Precious faith and divine nature; the eight-step typestate ladder of virtue
//!   (`Faith -> Virtue -> Knowledge -> Temperance -> Patience -> Godliness -> BrotherlyKindness ->
//!   Charity`); eyewitness testimony of the Transfiguration; the more sure word of prophecy moved
//!   by the Holy Ghost.
//! - **Ch. 2**: Exposing false teachers (wells without water, Balaam's wages); divine precision
//!   rescuing righteous Noah (8th person) and Lot while reserving the unjust for judgment.
//! - **Ch. 3**: Answering scoffers; 2 Peter 3:8 divine time scaling (`lords_days_to_human_years(1)
//!   == 1_000`); God's longsuffering patience (not slackness); melting elements and looking for
//!   new heavens and a new earth wherein dwelleth righteousness.

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 61;
pub const NAME: &str = "2 Peter";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "8-step VirtueLadder typestate / Transfiguration witness / 1 Lord Day == 1,000 years / Divine patience";

/// 2 Peter 3:8 — One day is with the Lord as a thousand years.
pub const YEARS_PER_LORDS_DAY: u64 = 1_000;

/// 2 Peter 3:13 — Promise of new heavens and a new earth.
pub const NEW_HEAVENS_PROMISE: &str =
    "We look for new heavens and a new earth, wherein dwelleth righteousness.";

// --- Ch. 1: Eight-Step Virtue Ladder Typestate (2 Peter 1:5–8) ---

#[derive(Debug)]
pub struct FaithStage;
#[derive(Debug)]
pub struct Virtue;
#[derive(Debug)]
pub struct Knowledge;
#[derive(Debug)]
pub struct Temperance;
#[derive(Debug)]
pub struct Patience;
#[derive(Debug)]
pub struct Godliness;
#[derive(Debug)]
pub struct BrotherlyKindness;
#[derive(Debug)]
pub struct Charity;

/// 2 Peter 1:5–8 — Compile-time 8-rung virtue progression crowning in Charity.
#[derive(Debug)]
pub struct VirtueLadder<Stage> {
    rungs_completed: u8,
    _stage: PhantomData<Stage>,
}

impl VirtueLadder<FaithStage> {
    pub const fn begin_with_faith() -> Self {
        Self {
            rungs_completed: 1,
            _stage: PhantomData,
        }
    }

    pub const fn add_virtue(self) -> VirtueLadder<Virtue> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Virtue> {
    pub const fn add_knowledge(self) -> VirtueLadder<Knowledge> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Knowledge> {
    pub const fn add_temperance(self) -> VirtueLadder<Temperance> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Temperance> {
    pub const fn add_patience(self) -> VirtueLadder<Patience> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Patience> {
    pub const fn add_godliness(self) -> VirtueLadder<Godliness> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Godliness> {
    pub const fn add_brotherly_kindness(self) -> VirtueLadder<BrotherlyKindness> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<BrotherlyKindness> {
    pub const fn add_charity(self) -> VirtueLadder<Charity> {
        let Self {
            rungs_completed,
            _stage: _,
        } = self;
        VirtueLadder {
            rungs_completed: rungs_completed + 1,
            _stage: PhantomData,
        }
    }
}

impl VirtueLadder<Charity> {
    pub const fn rungs(&self) -> u8 {
        self.rungs_completed
    }

    /// 2 Peter 1:8–10 — Neither barren nor unfruitful in the knowledge of Christ.
    pub const fn is_fruitful_and_steadfast(&self) -> bool {
        self.rungs_completed == 8
    }
}

// --- Ch. 1:16–21 — Eyewitnesses of Transfiguration & Sure Word of Prophecy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransfigurationWitness {
    pub eyewitness_of_majesty: bool,
    pub cunningly_devised_fable: bool,
    pub heavenly_voice: &'static str,
}

impl TransfigurationWitness {
    pub const HOLY_MOUNT: Self = Self {
        eyewitness_of_majesty: true,
        cunningly_devised_fable: false,
        heavenly_voice: "This is my beloved Son, in whom I am well pleased.",
    };

    pub const fn is_authentic(&self) -> bool {
        self.eyewitness_of_majesty && !self.cunningly_devised_fable
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SureWordOfProphecy {
    pub light_in_dark_place: bool,
    pub moved_by_holy_ghost: bool,
}

/// 2 Peter 1:20–21 — No prophecy of Scripture is of any private interpretation.
pub const fn verify_prophetic_word(
    private_interpretation: bool,
    moved_by_holy_ghost: bool,
) -> Result<SureWordOfProphecy, &'static str> {
    if private_interpretation || !moved_by_holy_ghost {
        return Err("2 Peter 1:20-21 - Prophecy came not by the will of man");
    }
    Ok(SureWordOfProphecy {
        light_in_dark_place: true,
        moved_by_holy_ghost: true,
    })
}

// --- Ch. 2: False Teachers & Divine Rescue of the Godly ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FalseTeacherMark {
    PrivilyBringsHeresies,
    DeniesTheLordWhoBoughtThem,
    LovesWagesOfBalaam,
    WellWithoutWater,
    PromisesLibertyWhileSlaveOfCorruption,
}

impl FalseTeacherMark {
    pub const ALL: [Self; 5] = [
        Self::PrivilyBringsHeresies,
        Self::DeniesTheLordWhoBoughtThem,
        Self::LovesWagesOfBalaam,
        Self::WellWithoutWater,
        Self::PromisesLibertyWhileSlaveOfCorruption,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralAlignment {
    Godly,
    Unjust,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivineVerdict {
    DeliveredOutOfTemptation,
    ReservedUntoDayOfJudgment,
}

/// 2 Peter 2:5–9 — The Lord knows how to deliver Noah and Lot while reserving the unjust.
pub const fn divine_discrimination(alignment: MoralAlignment) -> DivineVerdict {
    match alignment {
        MoralAlignment::Godly => DivineVerdict::DeliveredOutOfTemptation,
        MoralAlignment::Unjust => DivineVerdict::ReservedUntoDayOfJudgment,
    }
}

// --- Ch. 3: Divine Time Scaling, Patience Not Slackness, & New Heavens ---

/// 2 Peter 3:8 — One day is with the Lord as a thousand years.
pub const fn lords_days_to_human_years(lords_days: u64) -> u64 {
    lords_days.saturating_mul(YEARS_PER_LORDS_DAY)
}

/// 2 Peter 3:8 — Symmetric inverse converting millennia into Lord's days.
pub const fn human_years_to_lords_days(human_years: u64) -> u64 {
    human_years / YEARS_PER_LORDS_DAY
}

/// 2 Peter 3:9 — The Lord is not slack concerning His promise, but longsuffering to us-ward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivinePatience {
    pub slack_concerning_promise: bool,
    pub longsuffering_to_usward: bool,
    pub willing_any_should_perish: bool,
    pub desires_all_come_to_repentance: bool,
}

impl DivinePatience {
    pub const CHARACTER: Self = Self {
        slack_concerning_promise: false,
        longsuffering_to_usward: true,
        willing_any_should_perish: false,
        desires_all_come_to_repentance: true,
    };

    pub const fn is_redemptive_patience(&self) -> bool {
        !self.slack_concerning_promise
            && self.longsuffering_to_usward
            && !self.willing_any_should_perish
            && self.desires_all_come_to_repentance
    }
}

/// 2 Peter 3:10–18 — Day of the Lord melts old elements; saints grow in grace and knowledge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenewedCosmos {
    pub old_elements_melted: bool,
    pub righteousness_dwells: bool,
    pub grown_in_grace_and_knowledge: bool,
}

impl RenewedCosmos {
    pub const fn await_in_holiness() -> Self {
        Self {
            old_elements_melted: true,
            righteousness_dwells: true,
            grown_in_grace_and_knowledge: true,
        }
    }

    pub const fn is_complete(&self) -> bool {
        self.old_elements_melted && self.righteousness_dwells && self.grown_in_grace_and_knowledge
    }
}

pub fn execute() -> BookWitness {
    let ladder = VirtueLadder::begin_with_faith()
        .add_virtue()
        .add_knowledge()
        .add_temperance()
        .add_patience()
        .add_godliness()
        .add_brotherly_kindness()
        .add_charity();

    let ch1_ok = ladder.rungs() == 8
        && ladder.is_fruitful_and_steadfast()
        && TransfigurationWitness::HOLY_MOUNT.is_authentic()
        && TransfigurationWitness::HOLY_MOUNT
            .heavenly_voice
            .contains("beloved Son")
        && verify_prophetic_word(false, true).is_ok_and(|p| p.light_in_dark_place)
        && verify_prophetic_word(true, true).is_err()
        && verify_prophetic_word(false, false).is_err();

    let ch2_ok = FalseTeacherMark::ALL.len() == 5
        && divine_discrimination(MoralAlignment::Godly) == DivineVerdict::DeliveredOutOfTemptation
        && divine_discrimination(MoralAlignment::Unjust)
            == DivineVerdict::ReservedUntoDayOfJudgment;

    let cosmos = RenewedCosmos::await_in_holiness();
    let ch3_ok = lords_days_to_human_years(1) == 1_000
        && lords_days_to_human_years(7) == 7_000
        && human_years_to_lords_days(1_000) == 1
        && DivinePatience::CHARACTER.is_redemptive_patience()
        && cosmos.is_complete()
        && NEW_HEAVENS_PROMISE.contains("righteousness");

    let passed = ch1_ok && ch2_ok && ch3_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_peter_witness_and_eight_rung_virtue_ladder() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let crowned = VirtueLadder::begin_with_faith()
            .add_virtue()
            .add_knowledge()
            .add_temperance()
            .add_patience()
            .add_godliness()
            .add_brotherly_kindness()
            .add_charity();
        amen!(crowned.rungs(), 8);
        amen!(crowned.is_fruitful_and_steadfast());
    }

    #[test]
    fn time_scaling_prophecy_and_patience_edge_cases() {
        amen!(lords_days_to_human_years(0), 0);
        amen!(lords_days_to_human_years(1), 1_000);
        amen!(lords_days_to_human_years(u64::MAX), u64::MAX);
        amen!(human_years_to_lords_days(999), 0);
        amen!(human_years_to_lords_days(3_000), 3);

        let patience = DivinePatience::CHARACTER;
        amen!(!patience.slack_concerning_promise);
        amen!(patience.longsuffering_to_usward);
        amen!(!patience.willing_any_should_perish);
        amen!(patience.is_redemptive_patience());

        amen!(verify_prophetic_word(true, false).is_err());
        let sure = verify_prophetic_word(false, true).expect("spirit-moved prophecy");
        amen!(sure.moved_by_holy_ghost);
    }
}
