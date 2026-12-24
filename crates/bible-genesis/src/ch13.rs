//! Genesis Chapter 13: Abram and Lot Separate.
//!
//! Models non-overlapping pasture allocation with `slice::split_at`, ensuring
//! Abram's Canaan inheritance and Lot's Jordan plain choice remain strictly disjoint.

use bible_core::{AbrahamicPromise, Prophecy};

pub const CHAPTER: u8 = 13;
pub const TITLE: &str = "Abram and Lot Separate";
pub const PATTERN: &str = "Disjoint Slice Partition (split_at) & Non-Overlapping Land Ownership";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Territory {
    BethelAndAi,
    HebronMamre,
    JordanPlain,
    TowardSodom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandParcel {
    pub name: &'static str,
    pub territory: Territory,
    pub water_abundance: u8,
}

impl LandParcel {
    pub const fn new(name: &'static str, territory: Territory, water_abundance: u8) -> Self {
        Self {
            name,
            territory,
            water_abundance,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LotChoice {
    EastToJordan,
    WestToCanaan,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GrazingAllotment<'a> {
    pub patriarch: &'static str,
    pub parcels: &'a [LandParcel],
}

impl GrazingAllotment<'_> {
    pub fn contains_territory(&self, target: Territory) -> bool {
        self.parcels.iter().any(|p| p.territory == target)
    }

    pub fn total_water(&self) -> u32 {
        self.parcels
            .iter()
            .map(|p| u32::from(p.water_abundance))
            .sum()
    }
}

/// Partitions a land survey into two strictly disjoint slices via `split_at`.
/// Whichever direction Lot chooses, Abram takes the opposite non-overlapping share.
pub fn separate_pastures(
    survey: &[LandParcel],
    boundary: usize,
    lot_choice: LotChoice,
) -> (GrazingAllotment<'_>, GrazingAllotment<'_>) {
    let (west_canaan, east_jordan) = survey.split_at(boundary);
    match lot_choice {
        LotChoice::EastToJordan => (
            GrazingAllotment {
                patriarch: "Abram",
                parcels: west_canaan,
            },
            GrazingAllotment {
                patriarch: "Lot",
                parcels: east_jordan,
            },
        ),
        LotChoice::WestToCanaan => (
            GrazingAllotment {
                patriarch: "Abram",
                parcels: east_jordan,
            },
            GrazingAllotment {
                patriarch: "Lot",
                parcels: west_canaan,
            },
        ),
    }
}

/// Verifies two allotments share no parcel names and occupy disjoint memory ranges.
pub fn are_disjoint(first: &GrazingAllotment<'_>, second: &GrazingAllotment<'_>) -> bool {
    let distinct_names = first
        .parcels
        .iter()
        .all(|a| second.parcels.iter().all(|b| a.name != b.name));
    let r1 = first.parcels.as_ptr_range();
    let r2 = second.parcels.as_ptr_range();
    distinct_names && (r1.end <= r2.start || r2.end <= r1.start)
}

/// Genesis 13:14-15: After Lot departs, the LORD grants Abram all land in four directions.
pub const fn lift_eyes_and_inherit() -> ([&'static str; 4], Prophecy<AbrahamicPromise>) {
    (
        ["North", "South", "East", "West"],
        Prophecy::issue(
            "Genesis 13:14-15",
            "All the land which thou seest, to thee will I give it, and to thy seed for ever",
        ),
    )
}

pub fn execute() -> bool {
    let survey = [
        LandParcel::new("Bethel Hills", Territory::BethelAndAi, 5),
        LandParcel::new("Plain of Mamre in Hebron", Territory::HebronMamre, 6),
        LandParcel::new("Well-Watered Jordan Plain", Territory::JordanPlain, 10),
        LandParcel::new("Cities of the Plain near Sodom", Territory::TowardSodom, 9),
    ];
    let (abram, lot) = separate_pastures(&survey, 2, LotChoice::EastToJordan);
    let (horizons, promise) = lift_eyes_and_inherit();

    are_disjoint(&abram, &lot)
        && abram.contains_territory(Territory::HebronMamre)
        && !abram.contains_territory(Territory::TowardSodom)
        && lot.contains_territory(Territory::JordanPlain)
        && lot.contains_territory(Territory::TowardSodom)
        && lot.total_water() > abram.total_water()
        && horizons.len() == 4
        && promise.issued_at == "Genesis 13:14-15"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separation_yields_disjoint_territories() {
        assert!(execute());
    }

    #[test]
    fn abram_yields_first_choice_in_either_direction() {
        let survey = [
            LandParcel::new("Canaan West", Territory::HebronMamre, 4),
            LandParcel::new("Jordan East", Territory::JordanPlain, 9),
        ];
        let (abram, lot) = separate_pastures(&survey, 1, LotChoice::WestToCanaan);
        assert!(are_disjoint(&abram, &lot));
        assert!(lot.contains_territory(Territory::HebronMamre));
        assert!(abram.contains_territory(Territory::JordanPlain));
    }
}
