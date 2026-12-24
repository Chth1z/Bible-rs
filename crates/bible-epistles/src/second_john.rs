//! # Book 63: 2 John (1 Chapter, 13 Verses)
//!
//! Epistle from the Elder to the Elect Lady and her children:
//! - **Vv. 1–3**: Greeting in truth that abides forever with grace, mercy, and peace.
//! - **Vv. 4–6**: Walking in the strict conjunction `truth && love` and keeping His commandments.
//! - **V. 7**: Exposing deceivers who deny that Jesus Christ is come in the flesh.
//! - **V. 8**: Vigilance so believers lose not what was wrought, but receive a full reward.
//! - **V. 9**: Typestate boundary of abiding in the doctrine of Christ (having both Father & Son).
//! - **Vv. 10–11**: Household hospitality guard refusing deceivers to avoid partaking in evil deeds.
//! - **Vv. 12–13**: Paper and ink yielding to face-to-face fellowship so joy may be full.

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 63;
pub const NAME: &str = "2 John";
pub const CHAPTERS: u16 = 1;
pub const VERSES: u8 = 13;
pub const PATTERN: &str = "13-verse epistle / truth && love conjunction / Doctrine of Christ typestate / Deceiver boundary";

/// 2 John 1:6 — Apostolic definition of walking in love.
pub const LOVE_COMMANDMENT: &str = "And this is love, that we walk after his commandments.";

/// 2 John 1:9 — Boundary of authentic fellowship with Father and Son.
pub const DOCTRINE_OF_CHRIST_RULE: &str =
    "He that abideth in the doctrine of Christ, he hath both the Father and the Son.";

// --- Verses 1–3: Apostolic Benediction Rooted in Abiding Truth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApostolicGreeting {
    pub sender: &'static str,
    pub recipient: &'static str,
    pub grace: bool,
    pub mercy: bool,
    pub peace: bool,
    pub truth_abides_forever: bool,
}

impl ApostolicGreeting {
    pub const TO_ELECT_LADY: Self = Self {
        sender: "The Elder",
        recipient: "The Elect Lady and her children",
        grace: true,
        mercy: true,
        peace: true,
        truth_abides_forever: true,
    };

    pub const fn is_complete(&self) -> bool {
        self.grace && self.mercy && self.peace && self.truth_abides_forever
    }
}

// --- Verses 4–6: Walking in `truth && love` Conjunction ---

/// 2 John 1:4–6 — Neither truth without love nor love without truth satisfies the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BelieverWalk {
    pub walks_in_truth: bool,
    pub walks_in_love: bool,
    pub obeys_commandments: bool,
}

impl BelieverWalk {
    pub const fn in_truth_and_love() -> Self {
        Self {
            walks_in_truth: true,
            walks_in_love: true,
            obeys_commandments: true,
        }
    }

    /// Strict logical conjunction: `truth && love` expressed in obedience.
    pub const fn is_faithful_walk(&self) -> bool {
        self.walks_in_truth && self.walks_in_love && self.obeys_commandments
    }
}

// --- Verses 7–9: Vigilance for Full Reward & Abiding in the Doctrine of Christ ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardOutcome {
    FullReward,
    PartialLossThroughDeception,
}

/// 2 John 1:8 — Watchfulness preserves full apostolic reward.
pub const fn evaluate_reward(watched_against_deceivers: bool) -> RewardOutcome {
    if watched_against_deceivers {
        RewardOutcome::FullReward
    } else {
        RewardOutcome::PartialLossThroughDeception
    }
}

#[derive(Debug)]
pub struct Transgressing;
#[derive(Debug)]
pub struct AbidingInChristDoctrine;

/// 2 John 1:9 — Typestate enforcing that only those who abide in Christ's doctrine have God.
#[derive(Debug)]
pub struct DoctrineStanding<State> {
    pub confesses_jesus_in_flesh: bool,
    _state: PhantomData<State>,
}

impl DoctrineStanding<Transgressing> {
    pub const fn unverified(confesses_jesus_in_flesh: bool) -> Self {
        Self {
            confesses_jesus_in_flesh,
            _state: PhantomData,
        }
    }

    pub const fn has_god(&self) -> bool {
        false
    }

    pub fn verify_abiding(self) -> Result<DoctrineStanding<AbidingInChristDoctrine>, &'static str> {
        if !self.confesses_jesus_in_flesh {
            return Err("2 John 1:7, 9 - Deceiver and antichrist hath not God");
        }
        Ok(DoctrineStanding {
            confesses_jesus_in_flesh: true,
            _state: PhantomData,
        })
    }
}

impl DoctrineStanding<AbidingInChristDoctrine> {
    pub const fn has_father_and_son(&self) -> bool {
        self.confesses_jesus_in_flesh
    }
}

// --- Verses 10–11: Rejecting Deceivers to Prevent Complicity in Evil Deeds ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TravelingTeacher {
    pub name: &'static str,
    pub brings_doctrine_of_christ: bool,
    pub confesses_christ_in_flesh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HospitalityVerdict {
    WelcomeIntoHouse,
    RefuseHouseAndGodSpeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdDecision {
    pub verdict: HospitalityVerdict,
    pub partaker_of_evil_deeds: bool,
}

/// 2 John 1:10–11 — Refusing a deceiver prevents becoming a partaker of his evil deeds.
pub const fn guard_household_threshold(visitor: &TravelingTeacher) -> HouseholdDecision {
    if visitor.brings_doctrine_of_christ && visitor.confesses_christ_in_flesh {
        HouseholdDecision {
            verdict: HospitalityVerdict::WelcomeIntoHouse,
            partaker_of_evil_deeds: false,
        }
    } else {
        HouseholdDecision {
            verdict: HospitalityVerdict::RefuseHouseAndGodSpeed,
            partaker_of_evil_deeds: false,
        }
    }
}

/// 2 John 1:11 — Explicitly models the warning when someone wrongly bids a deceiver God speed.
pub const fn bid_god_speed_to_visitor(visitor: &TravelingTeacher) -> bool {
    !(visitor.brings_doctrine_of_christ && visitor.confesses_christ_in_flesh)
}

// --- Verses 12–13: Face-to-Face Fellowship for Full Joy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FellowshipMedium {
    PaperAndInk,
    FaceToFace,
}

impl FellowshipMedium {
    pub const fn joy_is_full(self) -> bool {
        matches!(self, Self::FaceToFace)
    }
}

pub fn execute() -> BookWitness {
    let greeting_ok = ApostolicGreeting::TO_ELECT_LADY.is_complete() && VERSES == 13;

    let faithful_walk = BelieverWalk::in_truth_and_love();
    let truth_only = BelieverWalk {
        walks_in_truth: true,
        walks_in_love: false,
        obeys_commandments: true,
    };
    let love_only = BelieverWalk {
        walks_in_truth: false,
        walks_in_love: true,
        obeys_commandments: true,
    };
    let walk_ok = faithful_walk.is_faithful_walk()
        && !truth_only.is_faithful_walk()
        && !love_only.is_faithful_walk()
        && LOVE_COMMANDMENT.contains("commandments");

    let abiding = DoctrineStanding::unverified(true).verify_abiding();
    let apostate = DoctrineStanding::unverified(false).verify_abiding();
    let doctrine_ok = abiding.is_ok_and(|s| s.has_father_and_son())
        && apostate.is_err()
        && evaluate_reward(true) == RewardOutcome::FullReward
        && evaluate_reward(false) == RewardOutcome::PartialLossThroughDeception
        && DOCTRINE_OF_CHRIST_RULE.contains("Father and the Son");

    let faithful_teacher = TravelingTeacher {
        name: "Apostolic Messenger",
        brings_doctrine_of_christ: true,
        confesses_christ_in_flesh: true,
    };
    let deceiver = TravelingTeacher {
        name: "Gnostic Deceiver",
        brings_doctrine_of_christ: false,
        confesses_christ_in_flesh: false,
    };
    let welcome = guard_household_threshold(&faithful_teacher);
    let refused = guard_household_threshold(&deceiver);
    let boundary_ok = welcome.verdict == HospitalityVerdict::WelcomeIntoHouse
        && !welcome.partaker_of_evil_deeds
        && refused.verdict == HospitalityVerdict::RefuseHouseAndGodSpeed
        && !refused.partaker_of_evil_deeds
        && bid_god_speed_to_visitor(&deceiver)
        && !bid_god_speed_to_visitor(&faithful_teacher);

    let closing_ok =
        !FellowshipMedium::PaperAndInk.joy_is_full() && FellowshipMedium::FaceToFace.joy_is_full();

    let passed = greeting_ok && walk_ok && doctrine_ok && boundary_ok && closing_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_john_witness_and_truth_love_conjunction() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, 1);

        let balanced = BelieverWalk::in_truth_and_love();
        amen!(balanced.is_faithful_walk());

        let cold_orthodoxy = BelieverWalk {
            walks_in_truth: true,
            walks_in_love: false,
            obeys_commandments: true,
        };
        amen!(!cold_orthodoxy.is_faithful_walk());

        let ungrounded_sentiment = BelieverWalk {
            walks_in_truth: false,
            walks_in_love: true,
            obeys_commandments: true,
        };
        amen!(!ungrounded_sentiment.is_faithful_walk());
    }

    #[test]
    fn doctrine_boundary_and_deceiver_rejection() {
        let unverified = DoctrineStanding::unverified(false);
        amen!(!unverified.has_god());
        amen!(unverified.verify_abiding().is_err());

        let abiding = DoctrineStanding::unverified(true)
            .verify_abiding()
            .expect("abides in Christ's doctrine");
        amen!(abiding.has_father_and_son());

        let partial_deceiver = TravelingTeacher {
            name: "Subtle Heretic",
            brings_doctrine_of_christ: true,
            confesses_christ_in_flesh: false,
        };
        let decision = guard_household_threshold(&partial_deceiver);
        amen!(decision.verdict, HospitalityVerdict::RefuseHouseAndGodSpeed);
        amen!(bid_god_speed_to_visitor(&partial_deceiver));
    }
}
