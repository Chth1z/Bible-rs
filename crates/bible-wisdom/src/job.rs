//! Book 18: Job (42 Chapters) — Sovereign Bounds, Sealed Integrity, Whirlwind & Double Restoration.
//!
//! Models Ch 1–2 (`SovereignLimit` bounds + sealed private `integrity`), Ch 3–31 (3 debate cycles,
//! `RetributionTheology` fallacy, Daysman & living Redeemer), Ch 28 (`WisdomPrice::priceless`),
//! Ch 32–37 (`Elihu` storm prelude), Ch 38–41 (`WhirlwindExamination` typestate -> `HandOverMouth`),
//! and Ch 42 (intercession for his three friends -> exact 2x restoration).

use alloc::vec::Vec;
use bible_core::{BookWitness, Prophecy};
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 18;
pub const NAME: &str = "Job";
pub const CHAPTERS: u16 = 42;
pub const PATTERN: &str =
    "Sovereign permission bounds + sealed private integrity + Whirlwind typestate + 2x restoration";

// --- Chapters 1–2: Land of Uz, Heavenly Council & Sovereign Hedge ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estate {
    pub sheep: u32,
    pub camels: u32,
    pub oxen_yokes: u32,
    pub she_asses: u32,
    pub children: u8,
}

impl Estate {
    pub const INITIAL: Self = Self {
        sheep: 7_000,
        camels: 3_000,
        oxen_yokes: 500,
        she_asses: 500,
        children: 10,
    };
    pub const ZEROED: Self = Self {
        sheep: 0,
        camels: 0,
        oxen_yokes: 0,
        she_asses: 0,
        children: 0,
    };

    pub const fn doubled_restoration(prior: Self) -> Self {
        Self {
            sheep: prior.sheep * 2,
            camels: prior.camels * 2,
            oxen_yokes: prior.oxen_yokes * 2,
            she_asses: prior.she_asses * 2,
            children: 10,
        }
    }
}

/// Job of the land of Uz — blameless, upright, fearing God, and eschewing evil (Job 1:1).
///
/// External possessions and health may be struck within divine permission bounds, but Job's
/// private `integrity` field is sealed and cannot be mutated by any adversary:
///
/// ```compile_fail
/// use bible_wisdom::job::Job;
///
/// let mut job = Job::in_land_of_uz();
/// job.integrity = false; // Compile error: field `integrity` of struct `Job` is private!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Job {
    pub estate: Estate,
    pub afflicted_with_boils: bool,
    pub life_spared: bool,
    pub additional_years: u16,
    integrity: bool,
}

impl Job {
    pub const fn in_land_of_uz() -> Self {
        Self {
            estate: Estate::INITIAL,
            afflicted_with_boils: false,
            life_spared: true,
            additional_years: 0,
            integrity: true,
        }
    }

    pub const fn holds_integrity(&self) -> bool {
        self.integrity
    }

    /// Job 9:33 — Cries for a heavenly Daysman (Umpire/Mediator) able to lay his hand on both.
    pub const fn plead_for_daysman(&self) -> &'static str {
        "Neither is there any daysman betwixt us, that might lay his hand upon us both"
    }

    /// Job 19:25 — Prophetic certainty of a living Kinsman-Redeemer (*Goel*).
    pub const fn profess_living_redeemer(&self) -> Prophecy<LivingRedeemer> {
        Prophecy::issue(
            "Job 19:25",
            "For I know that my redeemer liveth, and that he shall stand at the latter day upon the earth",
        )
    }

    /// Job 42:7–17 — Praying for his three friends turns Job's captivity into exact 2x restoration.
    pub fn intercede_for_friends(
        &mut self,
        friends: [Friend; 3],
        bullocks: u8,
        rams: u8,
        humbled: WhirlwindExamination<HumbledBeforeCreator>,
    ) -> Result<Estate, &'static str> {
        if bullocks != 7 || rams != 7 {
            return Err("Job 42:8 requires seven bullocks and seven rams");
        }
        if !friends.contains(&Friend::Eliphaz)
            || !friends.contains(&Friend::Bildad)
            || !friends.contains(&Friend::Zophar)
        {
            return Err("All three friends must come to Job for intercession");
        }
        let _ = humbled.speeches_heard;
        self.estate = Estate::doubled_restoration(Estate::INITIAL);
        self.afflicted_with_boils = false;
        self.additional_years = 140;
        Ok(self.estate)
    }
}

/// Divine permission boundaries imposed on the adversary in the heavenly council (Job 1:12, 2:6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SovereignLimit {
    TouchPossessionsNotBody,
    TouchBodySpareLife,
}

/// Sealed permission decree minted solely in the heavenly council (inner limit is private).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SovereignDecree(SovereignLimit);

impl SovereignDecree {
    pub const fn from_heavenly_council(limit: SovereignLimit) -> Self {
        Self(limit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdversaryStrike {
    PossessionsAndChildren,
    BodyWithBoils,
    TakeLife,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HedgeViolation {
    BodyProtectedByHedge,
    LifeSparedByDecree,
}

pub struct Adversary;

impl Adversary {
    /// Satan acts ONLY within a [`SovereignDecree`]; life and private `integrity` stay unreachable.
    pub fn strike(
        job: &mut Job,
        decree: &SovereignDecree,
        attack: AdversaryStrike,
    ) -> Result<&'static str, HedgeViolation> {
        match (decree.0, attack) {
            (_, AdversaryStrike::TakeLife) => Err(HedgeViolation::LifeSparedByDecree),
            (SovereignLimit::TouchPossessionsNotBody, AdversaryStrike::BodyWithBoils) => {
                Err(HedgeViolation::BodyProtectedByHedge)
            }
            (_, AdversaryStrike::PossessionsAndChildren) => {
                job.estate = Estate::ZEROED;
                Ok("The LORD gave, and the LORD hath taken away; blessed be the name of the LORD")
            }
            (SovereignLimit::TouchBodySpareLife, AdversaryStrike::BodyWithBoils) => {
                job.afflicted_with_boils = true;
                Ok("Shall we receive good at the hand of God, and shall we not receive evil?")
            }
        }
    }
}

// --- Chapters 3–31: Three Debate Cycles, Retribution Fallacy & Living Redeemer ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Friend {
    Eliphaz,
    Bildad,
    Zophar,
}

/// Three speech cycles across Job 4–31; Zophar falls silent in Cycle 3.
pub const DEBATE_CYCLES: [(u8, &[Friend]); 3] = [
    (1, &[Friend::Eliphaz, Friend::Bildad, Friend::Zophar]),
    (2, &[Friend::Eliphaz, Friend::Bildad, Friend::Zophar]),
    (3, &[Friend::Eliphaz, Friend::Bildad]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suffering {
    pub accuser: Friend,
    pub cycle: u8,
    pub innocent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FalseAccusation {
    pub accuser: Friend,
    pub cycle: u8,
}

/// Mechanistic retribution dogma refuted by God in Job 42:7.
pub struct RetributionTheology;

impl RetributionTheology {
    pub const fn evaluate(suffering: Suffering) -> Result<&'static str, FalseAccusation> {
        if suffering.innocent {
            Err(FalseAccusation {
                accuser: suffering.accuser,
                cycle: suffering.cycle,
            })
        } else {
            Ok("Consequence matches unrepented wickedness")
        }
    }

    pub fn evaluate_three_cycles(job: &Job) -> Vec<FalseAccusation> {
        let mut out = Vec::new();
        for (cycle, speakers) in DEBATE_CYCLES {
            for &accuser in speakers {
                let case = Suffering {
                    accuser,
                    cycle,
                    innocent: job.holds_integrity(),
                };
                if let Err(err) = Self::evaluate(case) {
                    out.push(err);
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingRedeemer;

// --- Chapter 28: Hymn to Wisdom & Chapters 32–37: Elihu's Interlude ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarthlyTreasure {
    GoldOfOphir,
    Sapphire,
    Pearls,
    Rubies,
}

/// Job 28:12–28 — Mining depths and rare gems cannot purchase divine Wisdom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WisdomPrice {
    pub purchasable: bool,
    pub fear_of_the_lord: &'static str,
}

impl WisdomPrice {
    pub const fn priceless() -> Self {
        Self {
            purchasable: false,
            fear_of_the_lord: "Behold, the fear of the Lord, that is wisdom; and to depart from evil is understanding.",
        }
    }

    pub const fn mine_depths(_shaft_cubits: u32) -> Option<Self> {
        None
    }
}

impl TryFrom<EarthlyTreasure> for WisdomPrice {
    type Error = EarthlyTreasure;
    fn try_from(bid: EarthlyTreasure) -> Result<Self, Self::Error> {
        Err(bid)
    }
}

/// Sealed herald token emitted by Elihu (Job 32–37) as golden splendor gathers in the north.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StormPrelude {
    pub theme: &'static str,
}

pub struct Elihu;

impl Elihu {
    /// Young counselor defers until the three elder friends cease answering Job (Job 32:1–7).
    pub const fn counsel_after_elders(elders_silent: bool) -> Result<StormPrelude, &'static str> {
        if elders_silent {
            Ok(StormPrelude {
                theme: "Refining discipline in affliction; fair weather comes out of the north",
            })
        } else {
            Err("Elihu deferred because the three friends were older than he (Job 32:4)")
        }
    }
}

// --- Chapters 38–41: God Answers Out of the Whirlwind (Compile-Time Typestate) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmicInterrogation;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BehemothAndLeviathan;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HumbledBeforeCreator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobResponse {
    HandOverMouth,
    RepentInDustAndAshes,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WhirlwindExamination<Stage> {
    pub speeches_heard: u8,
    _stage: PhantomData<Stage>,
}

impl WhirlwindExamination<CosmicInterrogation> {
    pub fn answer_out_of_whirlwind(prelude: StormPrelude) -> Self {
        let _ = prelude.theme;
        Self {
            speeches_heard: 1,
            _stage: PhantomData,
        }
    }

    pub const fn foundations_question(&self) -> &'static str {
        "Where wast thou when I laid the foundations of the earth?"
    }

    pub const fn constellations(&self) -> [&'static str; 2] {
        ["Pleiades", "Orion"]
    }

    pub const fn answer_first_speech(
        self,
    ) -> (JobResponse, WhirlwindExamination<BehemothAndLeviathan>) {
        (
            JobResponse::HandOverMouth,
            WhirlwindExamination {
                speeches_heard: 2,
                _stage: PhantomData,
            },
        )
    }
}

impl WhirlwindExamination<BehemothAndLeviathan> {
    /// Job 40:15–41:34 — Untamable sovereign creatures (`(name, mortal_can_tame)`).
    pub const fn cosmic_beasts(&self) -> [(&'static str, bool); 2] {
        [("Behemoth", false), ("Leviathan", false)]
    }

    pub const fn answer_second_speech(
        self,
    ) -> (JobResponse, WhirlwindExamination<HumbledBeforeCreator>) {
        (
            JobResponse::RepentInDustAndAshes,
            WhirlwindExamination {
                speeches_heard: self.speeches_heard,
                _stage: PhantomData,
            },
        )
    }
}

/// Executes all 42 chapters of Job and returns a verified [`BookWitness`].
pub fn execute() -> BookWitness {
    let fail = || BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, false);
    let mut job = Job::in_land_of_uz();

    let d1 = SovereignDecree::from_heavenly_council(SovereignLimit::TouchPossessionsNotBody);
    let hedge_ok = matches!(
        Adversary::strike(&mut job, &d1, AdversaryStrike::BodyWithBoils),
        Err(HedgeViolation::BodyProtectedByHedge)
    );
    let Ok(doxology) = Adversary::strike(&mut job, &d1, AdversaryStrike::PossessionsAndChildren)
    else {
        return fail();
    };
    let zeroed_ok = job.estate == Estate::ZEROED && job.holds_integrity();

    let d2 = SovereignDecree::from_heavenly_council(SovereignLimit::TouchBodySpareLife);
    let life_ok = matches!(
        Adversary::strike(&mut job, &d2, AdversaryStrike::TakeLife),
        Err(HedgeViolation::LifeSparedByDecree)
    );
    let Ok(reply) = Adversary::strike(&mut job, &d2, AdversaryStrike::BodyWithBoils) else {
        return fail();
    };

    let accusations = RetributionTheology::evaluate_three_cycles(&job);
    let redeemer = job.profess_living_redeemer();
    let wisdom = WisdomPrice::priceless();
    let Ok(prelude) = Elihu::counsel_after_elders(true) else {
        return fail();
    };

    let exam1 = WhirlwindExamination::answer_out_of_whirlwind(prelude);
    let cosmos_ok = exam1
        .foundations_question()
        .contains("foundations of the earth")
        && exam1.constellations() == ["Pleiades", "Orion"];
    let (resp1, exam2) = exam1.answer_first_speech();
    let beasts_ok = resp1 == JobResponse::HandOverMouth
        && exam2.cosmic_beasts() == [("Behemoth", false), ("Leviathan", false)];
    let (resp2, humbled) = exam2.answer_second_speech();

    let Ok(restored) = job.intercede_for_friends(
        [Friend::Eliphaz, Friend::Bildad, Friend::Zophar],
        7,
        7,
        humbled,
    ) else {
        return fail();
    };

    let expected = Estate {
        sheep: 14_000,
        camels: 6_000,
        oxen_yokes: 1_000,
        she_asses: 1_000,
        children: 10,
    };
    let passed = hedge_ok
        && zeroed_ok
        && life_ok
        && job.life_spared
        && doxology.contains("blessed be the name of the LORD")
        && reply.contains("receive good")
        && job.plead_for_daysman().contains("daysman")
        && accusations.len() == 8
        && redeemer.issued_at == "Job 19:25"
        && redeemer.oracle.contains("redeemer liveth")
        && !wisdom.purchasable
        && wisdom.fear_of_the_lord.contains("fear of the Lord")
        && WisdomPrice::mine_depths(1_000).is_none()
        && WisdomPrice::try_from(EarthlyTreasure::Rubies).is_err()
        && Elihu::counsel_after_elders(false).is_err()
        && cosmos_ok
        && beasts_ok
        && resp2 == JobResponse::RepentInDustAndAshes
        && restored == expected
        && job.additional_years == 140
        && !job.afflicted_with_boils
        && job.holds_integrity();

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    fn humbled_from_whirlwind() -> WhirlwindExamination<HumbledBeforeCreator> {
        let prelude = Elihu::counsel_after_elders(true).expect("elders finished speaking");
        let (_, exam2) =
            WhirlwindExamination::answer_out_of_whirlwind(prelude).answer_first_speech();
        let (_, humbled) = exam2.answer_second_speech();
        humbled
    }

    #[test]
    fn full_witness_and_sovereign_hedge_bounds() {
        let witness = execute();
        amen!(witness.id, 18);
        amen!(witness.name, "Job");
        amen!(witness.chapters_modeled, 42);
        amen!(witness.passed);

        let mut job = Job::in_land_of_uz();
        let d1 = SovereignDecree::from_heavenly_council(SovereignLimit::TouchPossessionsNotBody);
        amen!(
            Adversary::strike(&mut job, &d1, AdversaryStrike::BodyWithBoils),
            Err(HedgeViolation::BodyProtectedByHedge)
        );
        amen!(
            Adversary::strike(&mut job, &d1, AdversaryStrike::TakeLife),
            Err(HedgeViolation::LifeSparedByDecree)
        );
        amen!(Adversary::strike(&mut job, &d1, AdversaryStrike::PossessionsAndChildren).is_ok());
        amen!(job.estate, Estate::ZEROED);
        amen!(job.holds_integrity());
    }

    #[test]
    fn retribution_fallacy_and_priceless_wisdom() {
        let err = RetributionTheology::evaluate(Suffering {
            accuser: Friend::Eliphaz,
            cycle: 1,
            innocent: true,
        })
        .unwrap_err();
        amen!(
            err,
            FalseAccusation {
                accuser: Friend::Eliphaz,
                cycle: 1
            }
        );
        amen!(
            RetributionTheology::evaluate(Suffering {
                accuser: Friend::Zophar,
                cycle: 2,
                innocent: false
            })
            .is_ok()
        );
        for bid in [
            EarthlyTreasure::GoldOfOphir,
            EarthlyTreasure::Sapphire,
            EarthlyTreasure::Pearls,
            EarthlyTreasure::Rubies,
        ] {
            amen!(WisdomPrice::try_from(bid), Err(bid));
        }
        amen!(!WisdomPrice::priceless().purchasable);
        amen!(WisdomPrice::mine_depths(500).is_none());
    }

    #[test]
    fn elihu_wait_and_double_restoration_validation() {
        amen!(Elihu::counsel_after_elders(false).is_err());
        let mut job = Job::in_land_of_uz();
        let friends = [Friend::Eliphaz, Friend::Bildad, Friend::Zophar];
        amen!(
            job.intercede_for_friends(friends, 6, 7, humbled_from_whirlwind())
                .is_err()
        );
        amen!(
            job.intercede_for_friends(
                [Friend::Eliphaz, Friend::Bildad, Friend::Bildad],
                7,
                7,
                humbled_from_whirlwind()
            )
            .is_err()
        );
        let restored = job
            .intercede_for_friends(friends, 7, 7, humbled_from_whirlwind())
            .expect("intercession restores Job");
        amen!(
            restored,
            Estate {
                sheep: 14_000,
                camels: 6_000,
                oxen_yokes: 1_000,
                she_asses: 1_000,
                children: 10
            }
        );
        amen!(job.additional_years, 140);
        amen!(job.holds_integrity());
    }
}
