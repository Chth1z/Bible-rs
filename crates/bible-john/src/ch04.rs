//! # John Chapter 4 — Woman at Jacob's Well & Sign #2: Healing the Nobleman's Son
//!
//! Contrasts finite `WellWater` (which leaves the drinker thirsty again) with `LivingWater`
//! (an infinite `Iterator` springing up into everlasting life), and models Sign #2:
//! zero-copy distant healing of the nobleman's son from Cana to Capernaum.

use bible_core::Word;

pub const CHAPTER: u8 = 4;
pub const TITLE: &str = "Living Water in Samaria & The Nobleman's Son";
pub const PATTERN: &str =
    "Finite WellWater vs Infinite LivingWater Iterator & Sign #2 Zero-Copy Remote Healing";

/// John 4:13 — "Whosoever drinketh of this water shall thirst again."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WellWater {
    draws_remaining: u8,
}

impl WellWater {
    pub const fn from_jacobs_well(draws: u8) -> Self {
        Self {
            draws_remaining: draws,
        }
    }

    pub fn draw(&mut self) -> Option<u8> {
        if self.draws_remaining > 0 {
            self.draws_remaining -= 1;
            Some(self.draws_remaining)
        } else {
            None
        }
    }

    pub const fn thirsts_again(&self) -> bool {
        true
    }
}

/// John 4:14 — An infinite fountain springing up into everlasting life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingDrop {
    pub sequence: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingWater {
    next_drop: usize,
}

impl LivingWater {
    pub const fn gift_of_god() -> Self {
        Self { next_drop: 0 }
    }
    pub const fn thirsts_again(&self) -> bool {
        false
    }
}

impl Iterator for LivingWater {
    type Item = LivingDrop;

    fn next(&mut self) -> Option<Self::Item> {
        let spring_drop = LivingDrop {
            sequence: self.next_drop,
        };
        self.next_drop = self.next_drop.wrapping_add(1);
        Some(spring_drop)
    }
}

/// John 4:24 — True worshippers worship the Father in spirit and in truth.
pub const fn true_worship(in_spirit: bool, in_truth: bool) -> bool {
    in_spirit && in_truth
}

/// John 4:46–54 — Sign #2: Distant, zero-copy healing spoken from Cana to Capernaum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeverStatus {
    AtPointOfDeath,
    HealedAtSeventhHour,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NoblemanSon {
    pub city: &'static str,
    pub fever: FeverStatus,
}

pub fn heal_remotely_by_word<'a>(
    speaker_city: &str,
    spoken: Word,
    son: &'a mut NoblemanSon,
) -> Option<&'a NoblemanSon> {
    if speaker_city != son.city && spoken.0 == "Go thy way; thy son liveth." {
        son.fever = FeverStatus::HealedAtSeventhHour;
        Some(son)
    } else {
        None
    }
}

pub fn execute() -> bool {
    let mut well = WellWater::from_jacobs_well(2);
    let well_exhausted = well.draw().is_some()
        && well.draw().is_some()
        && well.draw().is_none()
        && well.thirsts_again();

    let living = LivingWater::gift_of_god();
    let unending = !living.thirsts_again() && living.take(1_000).count() == 1_000;

    let mut son = NoblemanSon {
        city: "Capernaum",
        fever: FeverStatus::AtPointOfDeath,
    };
    let original_addr = core::ptr::from_ref(&son);
    let healed_ok = heal_remotely_by_word("Cana", Word("Go thy way; thy son liveth."), &mut son)
        .is_some_and(|healed| {
            core::ptr::eq(original_addr, core::ptr::from_ref(healed))
                && healed.fever == FeverStatus::HealedAtSeventhHour
        });

    well_exhausted && unending && true_worship(true, true) && healed_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn living_water_and_distant_healing_hold() {
        assert!(execute());
        assert_eq!(LivingWater::gift_of_god().take(77).count(), 77);
        assert!(!true_worship(true, false));
        let mut son = NoblemanSon {
            city: "Capernaum",
            fever: FeverStatus::AtPointOfDeath,
        };
        assert!(
            heal_remotely_by_word("Capernaum", Word("Go thy way; thy son liveth."), &mut son)
                .is_none()
        );
    }
}
