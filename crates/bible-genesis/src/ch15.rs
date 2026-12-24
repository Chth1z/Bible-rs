//! Genesis Chapter 15: Righteousness by Faith and the Unilateral Covenant.
//!
//! Models numbering the stars with `u128`, crediting `Faith` directly as
//! `Righteousness`, and the smoking furnace and burning lamp passing alone
//! between the halved sacrifices while Abram lies in deep sleep.

use bible_core::{AbrahamicPromise, Covenant, Faith, Prophecy, WithoutWorks};

pub const CHAPTER: u8 = 15;
pub const TITLE: &str = "Righteousness by Faith and the Unilateral Covenant";
pub const PATTERN: &str =
    "u128 Star Enumeration, Faith->Righteousness Transform, & Unilateral Covenant";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarCensus {
    Counted(u128),
    BeyondHumanNumbering { counted_so_far: u128 },
}

/// Genesis 15:5: Attempts to number the stars of heaven up to a human ceiling.
pub const fn attempt_star_census(sky_stars: u128, human_limit: u128) -> StarCensus {
    if sky_stars > human_limit {
        StarCensus::BeyondHumanNumbering {
            counted_so_far: human_limit,
        }
    } else {
        StarCensus::Counted(sky_stars)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Righteousness {
    pub recipient: &'static str,
    pub confession: &'static str,
    pub by_faith_alone: bool,
}

/// Genesis 15:6: Consumes `Faith<WithoutWorks>` by value to credit `Righteousness`.
pub const fn credit_righteousness(
    recipient: &'static str,
    faith: Faith<WithoutWorks>,
) -> Righteousness {
    Righteousness {
        recipient,
        confession: faith.confession,
        by_faith_alone: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SacrificePiece {
    Halved {
        animal: &'static str,
        left_half: &'static str,
        right_half: &'static str,
    },
    UndividedBird {
        species: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbramState {
    AwakeGuardingCarcasses,
    DeepSleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineTorchPassage {
    pub smoking_furnace: bool,
    pub burning_lamp: bool,
}

impl DivineTorchPassage {
    pub const fn appear_at_darkness() -> Self {
        Self {
            smoking_furnace: true,
            burning_lamp: true,
        }
    }

    /// Passes unilaterally between the divided pieces ONLY while Abram sleeps,
    /// binding God alone to the fulfillment of the covenant oath.
    pub fn pass_between_pieces(
        &self,
        offerings: &[SacrificePiece],
        abram: AbramState,
    ) -> Result<(Covenant<AbrahamicPromise>, Prophecy<AbrahamicPromise>), &'static str> {
        if abram != AbramState::DeepSleep {
            return Err("Covenant must be unilateral while Abram is in deep sleep");
        }
        let has_halved = offerings
            .iter()
            .any(|p| matches!(p, SacrificePiece::Halved { .. }));
        let has_birds = offerings
            .iter()
            .any(|p| matches!(p, SacrificePiece::UndividedBird { .. }));
        if !(self.smoking_furnace && self.burning_lamp && has_halved && has_birds) {
            return Err("Sacrificial corridor incomplete for divine passage");
        }
        let covenant = Covenant::establish(
            "Genesis 15:18",
            "Smoking furnace and burning lamp passing alone between halved pieces",
        );
        let prophecy = Prophecy::issue(
            "Genesis 15:13-14",
            "Four hundred years of sojourning, then deliverance with great substance",
        );
        Ok((covenant, prophecy))
    }
}

pub fn execute() -> bool {
    let census = attempt_star_census(1_000_000_000_000_000_000_000_u128, 10_000);
    let righteousness = credit_righteousness("Abram", Faith::confess("So shall thy seed be"));
    let altar_pieces = [
        SacrificePiece::Halved {
            animal: "Heifer",
            left_half: "North",
            right_half: "South",
        },
        SacrificePiece::Halved {
            animal: "She-goat",
            left_half: "North",
            right_half: "South",
        },
        SacrificePiece::Halved {
            animal: "Ram",
            left_half: "North",
            right_half: "South",
        },
        SacrificePiece::UndividedBird {
            species: "Turtledove",
        },
        SacrificePiece::UndividedBird {
            species: "Young pigeon",
        },
    ];
    let theophany = DivineTorchPassage::appear_at_darkness();
    let Ok((covenant, prophecy)) =
        theophany.pass_between_pieces(&altar_pieces, AbramState::DeepSleep)
    else {
        return false;
    };

    matches!(census, StarCensus::BeyondHumanNumbering { .. })
        && righteousness.recipient == "Abram"
        && righteousness.by_faith_alone
        && covenant.reference == "Genesis 15:18"
        && prophecy.issued_at == "Genesis 15:13-14"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unilateral_covenant_and_faith_credit_succeed() {
        assert!(execute());
    }

    #[test]
    fn awake_abram_cannot_co_sign_unilateral_covenant() {
        let pieces = [
            SacrificePiece::Halved {
                animal: "Ram",
                left_half: "Left",
                right_half: "Right",
            },
            SacrificePiece::UndividedBird {
                species: "Turtledove",
            },
        ];
        assert!(
            DivineTorchPassage::appear_at_darkness()
                .pass_between_pieces(&pieces, AbramState::AwakeGuardingCarcasses)
                .is_err()
        );
        assert_eq!(attempt_star_census(42, 1_000), StarCensus::Counted(42));
    }
}
