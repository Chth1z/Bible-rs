//! Genesis Chapter 4 — Cain and Abel.
//!
//! Models offerings judged via `Result`, sin crouching at the door requiring mastery,
//! the cry of innocent blood from the ground, the sevenfold Mark of Cain, and Seth's birth.

use bible_core::Human;

pub const CHAPTER: u8 = 4;
pub const TITLE: &str = "Cain and Abel";
pub const PATTERN: &str = "Result<AcceptedOffering, OfferingError> + SinAtTheDoor + MarkOfCain";

/// Genesis 4:3–4 — The two offerings brought unto the LORD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offering {
    FirstlingsOfFlock { with_fat_portions: bool },
    FruitOfTheGround,
}

/// Proof that the LORD had respect unto an offering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptedOffering {
    pub offerer: &'static str,
    pub witness: &'static str,
}

/// Reasons an offering is not respected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferingError {
    NotFirstlingsBest,
    SinCrouchingAtTheDoor,
}

/// Evaluates an offering according to Genesis 4:4–7.
pub const fn present_offering(
    offerer: &'static str,
    offering: Offering,
) -> Result<AcceptedOffering, OfferingError> {
    match offering {
        Offering::FirstlingsOfFlock {
            with_fat_portions: true,
        } => Ok(AcceptedOffering {
            offerer,
            witness: "The LORD had respect unto Abel and to his offering",
        }),
        Offering::FirstlingsOfFlock {
            with_fat_portions: false,
        } => Err(OfferingError::NotFirstlingsBest),
        Offering::FruitOfTheGround => Err(OfferingError::SinCrouchingAtTheDoor),
    }
}

/// Genesis 4:7 — "Sin lieth at the door. And unto thee shall be his desire, and thou shalt rule over him."
#[derive(Debug)]
pub struct SinAtTheDoor {
    pub desire_towards_bearer: bool,
}

/// Genesis 4:10–11 — The voice of Abel's blood crying from the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BloodCry {
    pub victim: &'static str,
    pub ground_cursed: bool,
}

impl SinAtTheDoor {
    pub const fn crouching() -> Self {
        Self {
            desire_towards_bearer: true,
        }
    }

    /// Faithful obedience: mastering temptation before it acts.
    pub const fn rule_over(self) -> &'static str {
        "Well done: thou shalt be accepted"
    }

    /// Genesis 4:8–10 — Yielding to anger results in the first murder.
    pub fn yield_to_fratricide(self, killer: &mut Human, victim: &'static str) -> BloodCry {
        killer.commit_sin(
            "Genesis 4:8",
            "Rose up against Abel his brother, and slew him",
        );
        BloodCry {
            victim,
            ground_cursed: self.desire_towards_bearer,
        }
    }
}

/// Genesis 4:15 — Protective mark set upon Cain lest any finding him should kill him.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkOfCain {
    pub bearer: &'static str,
    pub vengeance_multiplier: u8,
}

impl MarkOfCain {
    pub const fn set_upon(bearer: &'static str) -> Self {
        Self {
            bearer,
            vengeance_multiplier: 7,
        }
    }

    pub const fn attempt_slaying(&self) -> Result<(), &'static str> {
        Err("Whosoever slayeth Cain, vengeance shall be taken on him sevenfold")
    }
}

/// Runs the offerings, Cain's refusal to master sin, the protective mark, and Seth's appointment.
pub fn execute() -> bool {
    let abel_res = present_offering(
        "Abel",
        Offering::FirstlingsOfFlock {
            with_fat_portions: true,
        },
    );
    let cain_res = present_offering("Cain", Offering::FruitOfTheGround);

    let mut cain = Human::from_dust("Cain");
    let cry = SinAtTheDoor::crouching().yield_to_fratricide(&mut cain, "Abel");
    let mark = MarkOfCain::set_upon(cain.name);
    let seth = Human::from_dust("Seth");

    abel_res.is_ok()
        && matches!(cain_res, Err(OfferingError::SinCrouchingAtTheDoor))
        && cain.is_sinful()
        && cry.victim == "Abel"
        && cry.ground_cursed
        && mark.vengeance_multiplier == 7
        && mark.attempt_slaying().is_err()
        && seth.name == "Seth"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offerings_sin_crouching_and_mark_of_cain() {
        assert_eq!(CHAPTER, 4);
        assert!(execute());

        let mastered = SinAtTheDoor::crouching().rule_over();
        assert_eq!(mastered, "Well done: thou shalt be accepted");

        let partial = present_offering(
            "Offerer",
            Offering::FirstlingsOfFlock {
                with_fat_portions: false,
            },
        );
        assert_eq!(partial, Err(OfferingError::NotFirstlingsBest));

        let mark = MarkOfCain::set_upon("Cain");
        assert_eq!(mark.bearer, "Cain");
        assert!(mark.attempt_slaying().is_err());
    }
}
