//! # Genesis Chapter 33 — Reconciliation of Jacob and Esau
//!
//! After twenty years of estrangement, Esau approaches with four hundred armed men.
//! Jacob bows seven times in humility, Esau's `Option<Hostility>` is cleared to `None`
//! in a weeping embrace, the peace offering of livestock is accepted, and Jacob raises
//! the altar `El-Elohe-Israel` at Shechem.

pub const CHAPTER: u8 = 33;
pub const TITLE: &str = "Reconciliation of Jacob and Esau";
pub const PATTERN: &str =
    "Option<Hostility>::take() clearance, sevenfold humility, and peace-offering transfer";

/// Twenty-year grudge held by Esau approaching with 400 men (Genesis 33:1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hostility {
    pub years_estranged: u8,
    pub armed_men: u16,
}

/// Droves sent ahead by Jacob as a peace offering (`minchah`, Genesis 32:14-15, 33:10-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeaceOffering {
    pub goats: u16,
    pub sheep: u16,
    pub camels: u16,
    pub cattle: u16,
    pub donkeys: u16,
}

impl PeaceOffering {
    pub const fn jacobs_droves() -> Self {
        Self {
            goats: 220,
            sheep: 220,
            camels: 30,
            cattle: 50,
            donkeys: 30,
        }
    }

    pub const fn total_animals(&self) -> u16 {
        self.goats + self.sheep + self.camels + self.cattle + self.donkeys
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReunionOutcome {
    EmbracedAndWept,
    StillEstranged,
}

/// Esau advancing toward Jacob, carrying hostility until cleared by reconciliation.
#[derive(Debug, PartialEq, Eq)]
pub struct Esau {
    pub hostility: Option<Hostility>,
    pub accepted_offering: Option<PeaceOffering>,
}

impl Esau {
    pub const fn advancing_after_twenty_years() -> Self {
        Self {
            hostility: Some(Hostility {
                years_estranged: 20,
                armed_men: 400,
            }),
            accepted_offering: None,
        }
    }

    /// Genesis 33:3-4 — Jacob bows seven times; Esau runs, embraces him, and hostility clears.
    pub fn encounter_brother(&mut self, humility_bows: u8) -> ReunionOutcome {
        if humility_bows >= 7 {
            self.hostility.take();
            ReunionOutcome::EmbracedAndWept
        } else {
            ReunionOutcome::StillEstranged
        }
    }

    /// Genesis 33:11 — Esau accepts the blessing present once brotherhood is restored.
    pub fn receive_peace_offering(&mut self, offering: PeaceOffering) -> bool {
        if self.hostility.is_some() {
            return false;
        }
        self.accepted_offering = Some(offering);
        true
    }
}

/// Genesis 33:19-20 — Parcel of land purchased for 100 pieces of money and consecrated altar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShechemAltar {
    pub name: &'static str,
    pub land_price_kesitah: u16,
}

pub fn execute() -> bool {
    let mut esau = Esau::advancing_after_twenty_years();
    let outcome = esau.encounter_brother(7);
    let gift = PeaceOffering::jacobs_droves();
    let accepted = esau.receive_peace_offering(gift);
    let altar = ShechemAltar {
        name: "El-Elohe-Israel",
        land_price_kesitah: 100,
    };

    outcome == ReunionOutcome::EmbracedAndWept
        && esau.hostility.is_none()
        && accepted
        && gift.total_animals() == 550
        && altar.name == "El-Elohe-Israel"
        && altar.land_price_kesitah == 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_year_hostility_clears_to_none_on_reunion() {
        assert_eq!(CHAPTER, 33);
        assert!(execute());
        let mut esau = Esau::advancing_after_twenty_years();
        assert!(esau.hostility.is_some());
        assert_eq!(esau.encounter_brother(3), ReunionOutcome::StillEstranged);
        assert!(!esau.receive_peace_offering(PeaceOffering::jacobs_droves()));
        assert_eq!(esau.encounter_brother(7), ReunionOutcome::EmbracedAndWept);
        assert!(esau.hostility.is_none());
        assert!(esau.receive_peace_offering(PeaceOffering::jacobs_droves()));
    }
}
