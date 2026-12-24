//! # John Chapter 12 — Anointing at Bethany, Triumphal Entry & Dying Grain of Wheat
//!
//! Models costly spikenard (300 pence) consumed irreparably upon Jesus's feet, the humble
//! Triumphal Entry on a young colt, and move semantics in John 12:24 (`WheatGrain` moved
//! into death yields `Vec<HarvestGrain>`, whereas borrowing it leaves it abiding alone).

use alloc::vec::Vec;

pub const CHAPTER: u8 = 12;
pub const TITLE: &str = "Anointing at Bethany, Triumphal Entry, and the Dying Grain";
pub const PATTERN: &str =
    "Linear Consumption (Spikenard) & Move Multiplication (WheatGrain -> Vec<HarvestGrain>)";

/// Pure spikenard worth 300 pence — non-`Copy` so once poured out it cannot be reclaimed.
#[derive(Debug, PartialEq, Eq)]
pub struct SpikenardOintment {
    pub value_pence: u16,
    pub pure_spikenard: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FragranceFilledHouse {
    pub value_poured_pence: u16,
    pub prepared_for_burial: bool,
}

impl SpikenardOintment {
    pub const fn costly_pound() -> Self {
        Self {
            value_pence: 300,
            pure_spikenard: true,
        }
    }

    /// John 12:3, 7 — Consumes the ointment by move to anoint Jesus's feet for burial.
    #[must_use]
    pub const fn anoint_feet(self) -> FragranceFilledHouse {
        FragranceFilledHouse {
            value_poured_pence: self.value_pence,
            prepared_for_burial: self.pure_spikenard,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct YoungColt {
    pub ridden_by_king: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TriumphalEntry {
    pub acclamation: &'static str,
    pub mount: YoungColt,
    pub palm_branches: usize,
}

/// John 12:13–15 — Fulfilling Zechariah 9:9 as the King of Israel rides a young colt.
#[must_use]
pub const fn enter_jerusalem(mut colt: YoungColt, palm_branches: usize) -> TriumphalEntry {
    colt.ridden_by_king = true;
    TriumphalEntry {
        acclamation: "Hosanna: Blessed is the King of Israel",
        mount: colt,
        palm_branches,
    }
}

/// John 12:24 — A single grain of wheat (non-`Copy`): dying consumes it into much fruit.
#[derive(Debug, PartialEq, Eq)]
pub struct WheatGrain {
    pub intact: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct HarvestGrain {
    pub generation: u8,
    pub reference: &'static str,
}

impl WheatGrain {
    pub const fn single() -> Self {
        Self { intact: true }
    }

    /// Borrowing preserves the single grain, yet it abides alone.
    pub const fn abide_alone(&self) -> usize {
        if self.intact { 1 } else { 0 }
    }

    /// Falling into the ground and dying moves `self` into an abundant harvest.
    #[must_use]
    pub fn fall_and_die(self, yield_count: usize) -> Vec<HarvestGrain> {
        let mut harvest = Vec::with_capacity(yield_count);
        for _ in 0..yield_count {
            harvest.push(HarvestGrain {
                generation: 2,
                reference: "John 12:24",
            });
        }
        harvest
    }
}

pub fn execute() -> bool {
    let house = SpikenardOintment::costly_pound().anoint_feet();
    let entry = enter_jerusalem(YoungColt::default(), 12);
    let grain = WheatGrain::single();
    let alone_count = grain.abide_alone();
    let harvest = grain.fall_and_die(30);

    house.value_poured_pence == 300
        && house.prepared_for_burial
        && entry.mount.ridden_by_king
        && entry.palm_branches == 12
        && alone_count == 1
        && harvest.len() == 30
        && harvest.iter().all(|g| g.generation == 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anointing_and_triumphal_entry() {
        let house = SpikenardOintment::costly_pound().anoint_feet();
        assert_eq!(house.value_poured_pence, 300);
        assert!(house.prepared_for_burial);

        let entry = enter_jerusalem(YoungColt::default(), 7);
        assert!(entry.mount.ridden_by_king);
        assert_eq!(entry.acclamation, "Hosanna: Blessed is the King of Israel");
    }

    #[test]
    fn dying_wheat_grain_yields_harvest_and_executes() {
        let grain = WheatGrain::single();
        assert_eq!(grain.abide_alone(), 1);
        let harvest = grain.fall_and_die(60);
        assert_eq!(harvest.len(), 60);
        assert!(harvest.iter().all(|g| g.reference == "John 12:24"));
        assert!(execute());
    }
}
