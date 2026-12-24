//! # John Chapter 18 — Gethsemane Arrest, Threefold Denial & Trial Before Pilate
//!
//! Models the arresting cohort falling backward at Christ's `I AM` utterance, Peter
//! sheathing his sword so Christ may drink the Father's cup, Peter's linear non-`Copy`
//! [`ThreefoldDenial`] before cockcrow (cancelled by value in `ch21`), and Pilate's trial.

pub const CHAPTER: u8 = 18;
pub const TITLE: &str = "Gethsemane Arrest, Peter's Threefold Denial, and Pilate's Trial";
pub const PATTERN: &str =
    "Divine Self-Declaration Recoil, Linear Denial Token (Cancelled in ch21) & Truth Trial";
pub const PILATE_QUESTION: &str = "What is truth?";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoldierPosture {
    AdvancingWithTorches,
    FallenBackward,
}

/// John 18:5–6 — At "I am he," the arresting soldiers went backward and fell to the ground.
pub fn declare_i_am(cohort: &mut [SoldierPosture]) -> &'static str {
    for soldier in cohort {
        *soldier = SoldierPosture::FallenBackward;
    }
    "I am he"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwordState {
    Drawn,
    Sheathed,
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct FathersCup {
    pub accepted_willingly: bool,
}

/// John 18:11 — "Put up thy sword into the sheath: the cup which my Father hath given me,
/// shall I not drink it?"
pub fn sheath_sword(sword: &mut SwordState) -> FathersCup {
    *sword = SwordState::Sheathed;
    FathersCup {
        accepted_willingly: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenialWitness {
    DoorKeeper,
    CharcoalFire,
    KinsmanOfMalchus,
}

/// John 18:17, 25–27 — Non-`Copy` denial record consumed and cancelled in `ch21`.
#[must_use = "Peter's threefold denial awaits threefold restoration in ch21"]
#[derive(Debug, PartialEq, Eq)]
pub struct ThreefoldDenial {
    pub disciple: &'static str,
    pub witnesses: [DenialWitness; 3],
    pub cock_crowed: bool,
}

impl ThreefoldDenial {
    pub const fn before_cockcrow() -> Self {
        Self {
            disciple: "Simon Peter",
            witnesses: [
                DenialWitness::DoorKeeper,
                DenialWitness::CharcoalFire,
                DenialWitness::KinsmanOfMalchus,
            ],
            cock_crowed: true,
        }
    }

    pub const fn count(&self) -> usize {
        self.witnesses.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KingdomClaim {
    pub of_this_world: bool,
    pub bears_witness_to_truth: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PilateVerdict {
    NoFaultFound,
    UnansweredSkepticism,
}

/// John 18:36–38 — Christ's kingdom is not of this world; Pilate finds no fault in Him.
pub const fn examine_before_pilate(claim: KingdomClaim) -> PilateVerdict {
    if !claim.of_this_world && claim.bears_witness_to_truth {
        PilateVerdict::NoFaultFound
    } else {
        PilateVerdict::UnansweredSkepticism
    }
}

pub fn execute() -> bool {
    let mut cohort = [SoldierPosture::AdvancingWithTorches; 4];
    let utterance = declare_i_am(&mut cohort);
    let mut sword = SwordState::Drawn;
    let cup = sheath_sword(&mut sword);
    let denial = ThreefoldDenial::before_cockcrow();
    let verdict = examine_before_pilate(KingdomClaim {
        of_this_world: false,
        bears_witness_to_truth: true,
    });

    utterance == "I am he"
        && cohort.iter().all(|s| *s == SoldierPosture::FallenBackward)
        && sword == SwordState::Sheathed
        && cup.accepted_willingly
        && denial.count() == 3
        && denial.cock_crowed
        && verdict == PilateVerdict::NoFaultFound
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gethsemane_denial_and_pilate_trial() {
        let mut guards = [SoldierPosture::AdvancingWithTorches; 3];
        assert_eq!(declare_i_am(&mut guards), "I am he");
        assert!(guards.iter().all(|g| *g == SoldierPosture::FallenBackward));

        let mut sword = SwordState::Drawn;
        assert!(sheath_sword(&mut sword).accepted_willingly);
        assert_eq!(sword, SwordState::Sheathed);

        let denial = ThreefoldDenial::before_cockcrow();
        assert_eq!(denial.count(), 3);
        assert_eq!(PILATE_QUESTION, "What is truth?");
        assert!(execute());
    }
}
