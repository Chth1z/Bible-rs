//! Genesis 42 — Ten Brothers Journey to Egypt for Corn.
//!
//! Models asymmetric recognition ("Joseph knew his brethren, but they knew not him"),
//! Simeon bound as hostage surety, and every brother's silver secretly returned in his sack.

pub const CHAPTER: u8 = 42;
pub const TITLE: &str = "Ten Brothers in Egypt: Asymmetric Recognition and Returned Silver";
pub const PATTERN: &str = "Asymmetric State Machine, Hostage Surety Option, and Hidden Silver";

/// The ten sons of Jacob sent to Egypt while Benjamin remained with Jacob (Genesis 42:3-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brother {
    Reuben,
    Simeon,
    Levi,
    Judah,
    Dan,
    Naphtali,
    Gad,
    Asher,
    Issachar,
    Zebulun,
}

/// Each brother's sack carrying bought corn and secretly restored silver (Genesis 42:25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvisionSack {
    pub corn_bushels: u16,
    pub silver_in_mouth: u16,
}

/// Asymmetric knowledge during the first encounter (Genesis 42:8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecognitionState {
    pub joseph_knows_brothers: bool,
    pub brothers_know_joseph: bool,
}

impl RecognitionState {
    pub const fn first_encounter() -> Self {
        Self {
            joseph_knows_brothers: true,
            brothers_know_joseph: false,
        }
    }

    pub const fn is_asymmetric(&self) -> bool {
        self.joseph_knows_brothers && !self.brothers_know_joseph
    }
}

/// State of the ten-brother expedition to Egypt.
#[derive(Debug)]
pub struct EgyptCaravan {
    pub travelers: [Option<Brother>; 10],
    pub sacks: [ProvisionSack; 10],
    pub bound_surety: Option<Brother>,
    pub recognition: RecognitionState,
}

impl EgyptCaravan {
    pub const fn arrive_in_egypt() -> Self {
        Self {
            travelers: [
                Some(Brother::Reuben),
                Some(Brother::Simeon),
                Some(Brother::Levi),
                Some(Brother::Judah),
                Some(Brother::Dan),
                Some(Brother::Naphtali),
                Some(Brother::Gad),
                Some(Brother::Asher),
                Some(Brother::Issachar),
                Some(Brother::Zebulun),
            ],
            sacks: [ProvisionSack {
                corn_bushels: 0,
                silver_in_mouth: 0,
            }; 10],
            bound_surety: None,
            recognition: RecognitionState::first_encounter(),
        }
    }

    /// Take one brother from the caravan and bind him as surety (Genesis 42:24).
    pub fn bind_as_surety(&mut self, target: Brother) -> bool {
        for slot in &mut self.travelers {
            if *slot == Some(target) {
                self.bound_surety = slot.take();
                return true;
            }
        }
        false
    }

    /// Fill sacks with corn and quietly restore every man's money into his sack (Genesis 42:25).
    pub fn fill_corn_and_restore_silver(&mut self, bushels_each: u16, silver_each: u16) {
        for sack in &mut self.sacks {
            sack.corn_bushels = bushels_each;
            sack.silver_in_mouth = silver_each;
        }
    }

    pub fn returning_count(&self) -> usize {
        self.travelers.iter().filter(|b| b.is_some()).count()
    }

    pub fn total_restored_silver(&self) -> u32 {
        self.sacks
            .iter()
            .map(|s| u32::from(s.silver_in_mouth))
            .sum()
    }
}

pub fn execute() -> bool {
    let mut caravan = EgyptCaravan::arrive_in_egypt();
    let simeon_bound = caravan.bind_as_surety(Brother::Simeon);
    caravan.fill_corn_and_restore_silver(20, 10);

    caravan.recognition.is_asymmetric()
        && simeon_bound
        && caravan.bound_surety == Some(Brother::Simeon)
        && caravan.returning_count() == 9
        && caravan.total_restored_silver() == 100
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn asymmetric_recognition_simeon_bound_and_silver_returned() {
        amen!(CHAPTER, 42);
        amen!(execute());
        let mut caravan = EgyptCaravan::arrive_in_egypt();
        amen!(caravan.bind_as_surety(Brother::Simeon));
        amen!(!caravan.bind_as_surety(Brother::Simeon));
        amen!(caravan.returning_count(), 9);
    }
}
