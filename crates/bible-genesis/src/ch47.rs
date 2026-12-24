//! Genesis 47 — Settlement in Goshen, Blessing Pharaoh, and Famine Stewardship.
//!
//! Models aged Jacob blessing Pharaoh going in and going out, the ordered three-phase
//! famine stewardship culminating in the 20%/80% statute, and Jacob's burial oath.

pub const CHAPTER: u8 = 47;
pub const TITLE: &str = "Goshen and Stewardship: Aged Jacob Blesses Pharaoh";
pub const PATTERN: &str = "Blessing Hierarchy, Three-Phase Famine Economy, and Burial Oath";

/// Jacob's pilgrimage years before Pharaoh and Pharaoh's grant of Goshen (Genesis 47:6-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgedJacob {
    pub pilgrimage_years: u16,
    pub total_lifespan: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pharaoh {
    pub blessings_received: u8,
    pub land_granted: &'static str,
}

impl AgedJacob {
    pub const fn standing_before_pharaoh() -> Self {
        Self {
            pilgrimage_years: 130,
            total_lifespan: 147,
        }
    }

    /// Jacob blesses Pharaoh both upon entering (Gen 47:7) and upon departing (Gen 47:10).
    pub fn bless(&self, pharaoh: &mut Pharaoh) {
        if self.pilgrimage_years > 0 {
            pharaoh.blessings_received = pharaoh.blessings_received.saturating_add(1);
        }
    }
}

/// Ordered progression of Egypt's famine relief under Joseph (Genesis 47:14-26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaminePhase {
    MoneyGathered,
    CattleExchanged,
    LandAndSeedStatute,
}

/// Joseph's stewardship preserving Egypt alive under a perpetual fifth-part law (Gen 47:24-26).
#[derive(Debug, PartialEq, Eq)]
pub struct FamineStewardship {
    pub phase: FaminePhase,
    pub pharaoh_fifth_percent: u8,
    pub people_keep_percent: u8,
    pub egypt_preserved: bool,
}

impl FamineStewardship {
    pub const fn begin() -> Self {
        Self {
            phase: FaminePhase::MoneyGathered,
            pharaoh_fifth_percent: 0,
            people_keep_percent: 100,
            egypt_preserved: false,
        }
    }

    pub fn advance_phase(&mut self) {
        self.phase = match self.phase {
            FaminePhase::MoneyGathered => FaminePhase::CattleExchanged,
            FaminePhase::CattleExchanged | FaminePhase::LandAndSeedStatute => {
                self.pharaoh_fifth_percent = 20;
                self.people_keep_percent = 80;
                self.egypt_preserved = true;
                FaminePhase::LandAndSeedStatute
            }
        };
    }

    pub const fn has_fifth_part_law(&self) -> bool {
        matches!(self.phase, FaminePhase::LandAndSeedStatute)
            && self.pharaoh_fifth_percent == 20
            && self.people_keep_percent == 80
    }
}

/// Jacob's oath binding Joseph not to bury him in Egypt (Genesis 47:29-31).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurialOath {
    pub bury_in_egypt: bool,
    pub resting_place: &'static str,
}

pub fn execute() -> bool {
    let jacob = AgedJacob::standing_before_pharaoh();
    let mut pharaoh = Pharaoh {
        blessings_received: 0,
        land_granted: "Goshen",
    };
    jacob.bless(&mut pharaoh);
    jacob.bless(&mut pharaoh);

    let mut stewardship = FamineStewardship::begin();
    stewardship.advance_phase();
    stewardship.advance_phase();
    let oath = BurialOath {
        bury_in_egypt: false,
        resting_place: "Canaan",
    };

    jacob.pilgrimage_years == 130
        && jacob.total_lifespan == 147
        && pharaoh.blessings_received == 2
        && pharaoh.land_granted == "Goshen"
        && stewardship.has_fifth_part_law()
        && stewardship.egypt_preserved
        && !oath.bury_in_egypt
        && oath.resting_place == "Canaan"
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn jacob_blesses_pharaoh_twice_and_stewardship_preserves_egypt() {
        amen!(CHAPTER, 47);
        amen!(execute());
        let mut stewardship = FamineStewardship::begin();
        stewardship.advance_phase();
        amen!(stewardship.phase, FaminePhase::CattleExchanged);
        stewardship.advance_phase();
        amen!(stewardship.has_fifth_part_law());
    }
}
