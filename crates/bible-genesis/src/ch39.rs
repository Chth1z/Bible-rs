//! Genesis 39 — Joseph in Potiphar's House and the King's Prison.
//!
//! Encapsulates `integrity: bool` as a strictly private invariant: Joseph drops
//! `Option<Garment>` by value to flee temptation and prospers even in unjust prison.

pub const CHAPTER: u8 = 39;
pub const TITLE: &str = "Joseph in Potiphar's House: Garment Dropped, Integrity Kept";
pub const PATTERN: &str = "Private Invariant Encapsulation, Option::take Drop, and Stewardship";

/// Linear, non-`Copy` garment left in the accuser's hand when Joseph flees (Genesis 39:12).
#[derive(Debug, PartialEq, Eq)]
pub struct Garment {
    pub owner: &'static str,
}

/// Joseph's earthly station, from chief house steward to unjust prisoner (Genesis 39:1-23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    PotipharHouse,
    KingsPrison,
}

/// Outcome of fleeing daily temptation (Genesis 39:9-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemptationOutcome {
    FledWithIntegrity,
    NoGarmentToSeize,
}

/// Joseph's household and moral state: `integrity` is private and cannot be externally corrupted.
#[derive(Debug)]
pub struct Joseph {
    garment: Option<Garment>,
    integrity: bool,
    pub station: Station,
    pub entrusted_affairs: u32,
}

impl Joseph {
    pub const fn arrive_in_potiphar_house() -> Self {
        Self {
            garment: Some(Garment { owner: "Joseph" }),
            integrity: true,
            station: Station::PotipharHouse,
            entrusted_affairs: 0,
        }
    }

    /// Relinquishes ownership of the garment via `Option::take` to preserve integrity (Gen 39:12).
    pub fn flee_temptation(&mut self) -> (Option<Garment>, TemptationOutcome) {
        match self.garment.take() {
            Some(dropped) => (Some(dropped), TemptationOutcome::FledWithIntegrity),
            None => (None, TemptationOutcome::NoGarmentToSeize),
        }
    }

    /// False accusation transfers Joseph to prison without touching his integrity (Genesis 39:20).
    pub fn cast_into_prison(&mut self) {
        self.station = Station::KingsPrison;
    }

    /// "The LORD was with Joseph, and he was a prosperous man" (Genesis 39:2, 21-23).
    pub fn prosper_under_lord(&mut self, responsibilities: u32) -> bool {
        if self.integrity {
            self.entrusted_affairs = self.entrusted_affairs.saturating_add(responsibilities);
            true
        } else {
            false
        }
    }

    pub const fn has_integrity(&self) -> bool {
        self.integrity
    }

    pub const fn holds_garment(&self) -> bool {
        self.garment.is_some()
    }
}

pub fn execute() -> bool {
    let mut joseph = Joseph::arrive_in_potiphar_house();
    let house_ok = joseph.prosper_under_lord(10);
    let (seized, outcome) = joseph.flee_temptation();
    joseph.cast_into_prison();
    let prison_ok = joseph.prosper_under_lord(12);

    house_ok
        && prison_ok
        && outcome == TemptationOutcome::FledWithIntegrity
        && matches!(seized, Some(Garment { owner: "Joseph" }))
        && !joseph.holds_garment()
        && joseph.has_integrity()
        && joseph.station == Station::KingsPrison
        && joseph.entrusted_affairs == 22
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn integrity_endures_loss_of_garment_and_imprisonment() {
        amen!(CHAPTER, 39);
        amen!(execute());
        let mut joseph = Joseph::arrive_in_potiphar_house();
        let (garment, outcome) = joseph.flee_temptation();
        amen!(garment.is_some());
        amen!(outcome, TemptationOutcome::FledWithIntegrity);
        amen!(!joseph.holds_garment());
        amen!(joseph.has_integrity());
    }
}
