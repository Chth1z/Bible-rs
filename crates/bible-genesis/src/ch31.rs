//! # Genesis Chapter 31 — Flight from Laban and the Mizpah Witness
//!
//! After twenty years in Haran (14 for wives, 6 for cattle, wages changed 10 times),
//! Jacob departs for Canaan. Rachel conceals Laban's household `Teraphim` inside a camel
//! saddlebag so Laban's search returns `None`. At Mount Gilead, Jacob and Laban raise the
//! Mizpah heap of witness enforcing a strict non-aggression boundary invariant.

pub const CHAPTER: u8 = 31;
pub const TITLE: &str = "Departure from Laban and the Mizpah Witness";
pub const PATTERN: &str =
    "Encapsulated Option<Teraphim> concealment & MizpahBoundary non-aggression invariant";

/// Laban's stolen household images (`teraphim`, Genesis 31:19).
#[derive(Debug, PartialEq, Eq)]
pub struct Teraphim {
    pub original_owner: &'static str,
}

/// Rachel's camel furniture hiding the idols from Laban's inspection (Genesis 31:34-35).
#[derive(Debug)]
pub struct CamelSaddlebag {
    hidden_idols: Option<Teraphim>,
    rachel_seated: bool,
}

impl CamelSaddlebag {
    pub const fn conceal(idols: Teraphim) -> Self {
        Self {
            hidden_idols: Some(idols),
            rachel_seated: true,
        }
    }

    /// Laban searches every tent; because Rachel remains seated, inspection yields `None`.
    pub fn laban_search(&self) -> Option<&Teraphim> {
        if self.rachel_seated {
            None
        } else {
            self.hidden_idols.as_ref()
        }
    }

    pub const fn idols_present_within(&self) -> bool {
        self.hidden_idols.is_some()
    }
}

/// Summary of Jacob's twenty years serving Laban (Genesis 31:41).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HaranTenure {
    pub years_for_daughters: u8,
    pub years_for_cattle: u8,
    pub wage_changes: u8,
}

impl HaranTenure {
    pub const fn total_years(&self) -> u8 {
        self.years_for_daughters + self.years_for_cattle
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossingIntent {
    Peace,
    Harm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryViolation {
    HostileCrossing { offender: &'static str },
}

/// Genesis 31:48-52 — Galeed / Mizpah: neither party may cross the heap toward the other for harm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MizpahBoundary {
    pub heap_name: &'static str,
    pub watchtower_name: &'static str,
    pub border_marker: i32,
}

impl MizpahBoundary {
    pub const fn raise_at_gilead(border_marker: i32) -> Self {
        Self {
            heap_name: "Galeed",
            watchtower_name: "Mizpah",
            border_marker,
        }
    }

    /// Validate a move from `origin` to `destination` against the Mizpah covenant invariant.
    pub const fn cross(
        &self,
        traveler: &'static str,
        origin: i32,
        destination: i32,
        intent: CrossingIntent,
    ) -> Result<i32, BoundaryViolation> {
        let crosses = (origin < self.border_marker && destination > self.border_marker)
            || (origin > self.border_marker && destination < self.border_marker);
        if crosses && matches!(intent, CrossingIntent::Harm) {
            Err(BoundaryViolation::HostileCrossing { offender: traveler })
        } else {
            Ok(destination)
        }
    }
}

pub fn execute() -> bool {
    let tenure = HaranTenure {
        years_for_daughters: 14,
        years_for_cattle: 6,
        wage_changes: 10,
    };
    let saddlebag = CamelSaddlebag::conceal(Teraphim {
        original_owner: "Laban",
    });
    let mizpah = MizpahBoundary::raise_at_gilead(0);

    tenure.total_years() == 20
        && tenure.wage_changes == 10
        && saddlebag.laban_search().is_none()
        && saddlebag.idols_present_within()
        && mizpah.cross("Laban", 10, -5, CrossingIntent::Harm)
            == Err(BoundaryViolation::HostileCrossing { offender: "Laban" })
        && mizpah.cross("Jacob", -10, 5, CrossingIntent::Peace) == Ok(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_teraphim_and_mizpah_boundary_invariant() {
        assert_eq!(CHAPTER, 31);
        assert!(execute());
        let boundary = MizpahBoundary::raise_at_gilead(100);
        assert_eq!(
            (boundary.heap_name, boundary.watchtower_name),
            ("Galeed", "Mizpah")
        );
        assert!(
            boundary
                .cross("Jacob", 50, 150, CrossingIntent::Harm)
                .is_err()
        );
        assert_eq!(
            boundary.cross("Laban", 150, 120, CrossingIntent::Harm),
            Ok(120)
        );
    }
}
