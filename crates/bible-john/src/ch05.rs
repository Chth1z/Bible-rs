//! # John Chapter 5 — Sign #3: Healing at the Pool of Bethesda & The Four Witnesses
//!
//! Models the healing of the 38-year paralytic at the Pool of Bethesda on the Sabbath day,
//! alongside the four independent witnesses affirming the Son's divine authority.

pub const CHAPTER: u8 = 5;
pub const TITLE: &str = "Pool of Bethesda & The Four Witnesses";
pub const PATTERN: &str =
    "Sign #3 38-Year Paralytic Restoration on Sabbath & 4-Witness Trait Verification";

pub const YEARS_OF_INFIRMITY: u8 = 38;

/// John 5:5–9 — Immediately the man was made whole, took up his bed, and walked on the Sabbath.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParalyticState {
    WaitingByPool { years: u8 },
    MadeWholeAndWalking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SabbathHealing {
    pub healed_on_sabbath: bool,
    pub immediate: bool,
    pub father_and_son_working: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BethesdaMan {
    pub state: ParalyticState,
    pub warned_sin_no_more: bool,
}

impl BethesdaMan {
    pub const fn at_five_porches() -> Self {
        Self {
            state: ParalyticState::WaitingByPool {
                years: YEARS_OF_INFIRMITY,
            },
            warned_sin_no_more: false,
        }
    }

    /// John 5:8, 14, 17 — "Rise, take up thy bed, and walk."
    pub fn rise_and_walk(&mut self, is_sabbath: bool) -> SabbathHealing {
        self.state = ParalyticState::MadeWholeAndWalking;
        self.warned_sin_no_more = true;
        SabbathHealing {
            healed_on_sabbath: is_sabbath,
            immediate: true,
            father_and_son_working: true,
        }
    }
}

/// John 5:31–47 — Four independent witnesses testify to the Son, surpassing the Law's threshold.
pub trait WitnessOfSon {
    fn witness_name(&self) -> &'static str;
    fn affirms_son(&self) -> bool;
}

#[derive(Debug, Clone, Copy)]
pub struct JohnTheBaptistWitness;
#[derive(Debug, Clone, Copy)]
pub struct WorksOfTheFatherWitness;
#[derive(Debug, Clone, Copy)]
pub struct FatherHimselfWitness;
#[derive(Debug, Clone, Copy)]
pub struct ScripturesAndMosesWitness;

impl WitnessOfSon for JohnTheBaptistWitness {
    fn witness_name(&self) -> &'static str {
        "John the Baptist (John 5:33)"
    }
    fn affirms_son(&self) -> bool {
        true
    }
}

impl WitnessOfSon for WorksOfTheFatherWitness {
    fn witness_name(&self) -> &'static str {
        "The works given by the Father (John 5:36)"
    }
    fn affirms_son(&self) -> bool {
        true
    }
}

impl WitnessOfSon for FatherHimselfWitness {
    fn witness_name(&self) -> &'static str {
        "The Father Himself (John 5:37)"
    }
    fn affirms_son(&self) -> bool {
        true
    }
}

impl WitnessOfSon for ScripturesAndMosesWitness {
    fn witness_name(&self) -> &'static str {
        "The Scriptures & Moses (John 5:39, 46)"
    }
    fn affirms_son(&self) -> bool {
        true
    }
}

pub fn verify_four_witnesses(witnesses: &[&dyn WitnessOfSon]) -> bool {
    witnesses.len() >= 4
        && witnesses
            .iter()
            .all(|w| w.affirms_son() && !w.witness_name().is_empty())
}

pub fn execute() -> bool {
    let mut man = BethesdaMan::at_five_porches();
    let was_infirm_38 = man.state == ParalyticState::WaitingByPool { years: 38 };
    let record = man.rise_and_walk(true);

    let witnesses: [&dyn WitnessOfSon; 4] = [
        &JohnTheBaptistWitness,
        &WorksOfTheFatherWitness,
        &FatherHimselfWitness,
        &ScripturesAndMosesWitness,
    ];

    was_infirm_38
        && man.state == ParalyticState::MadeWholeAndWalking
        && man.warned_sin_no_more
        && record.healed_on_sabbath
        && record.immediate
        && record.father_and_son_working
        && verify_four_witnesses(&witnesses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bethesda_healing_and_four_witnesses_hold() {
        assert!(execute());
        let partial: [&dyn WitnessOfSon; 2] = [&JohnTheBaptistWitness, &FatherHimselfWitness];
        assert!(!verify_four_witnesses(&partial));
        let mut man = BethesdaMan::at_five_porches();
        assert!(man.rise_and_walk(true).healed_on_sabbath);
    }
}
