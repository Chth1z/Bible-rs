//! Genesis Chapter 5 — The Generations from Adam to Noah.
//!
//! Models the ten antediluvian patriarchs from Adam to Noah, computing creation-to-Noah
//! chronology at compile time and wrapping Enoch in [`ManuallyDrop<Human>`] so that his
//! translation ("God took him", Genesis 5:24) bypasses mortal [`Drop`].

use bible_core::Human;
use core::mem::{ManuallyDrop, needs_drop};

pub const CHAPTER: u8 = 5;
pub const TITLE: &str = "The Generations from Adam to Noah";
pub const PATTERN: &str =
    "Const 10-generation lineage + ManuallyDrop<Human> bypassing Drop for Enoch";

/// A single entry in the ten-generation book of the generations of Adam (Genesis 5:1–32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patriarch {
    pub generation: u8,
    pub name: &'static str,
    pub age_at_heir: u16,
    pub total_years: u16,
    pub returned_to_dust: bool,
}

/// Complete ten-generation Adam-to-Noah Masoretic genealogy.
pub const LINEAGE: [Patriarch; 10] = [
    Patriarch {
        generation: 1,
        name: "Adam",
        age_at_heir: 130,
        total_years: 930,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 2,
        name: "Seth",
        age_at_heir: 105,
        total_years: 912,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 3,
        name: "Enos",
        age_at_heir: 90,
        total_years: 905,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 4,
        name: "Cainan",
        age_at_heir: 70,
        total_years: 910,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 5,
        name: "Mahalaleel",
        age_at_heir: 65,
        total_years: 895,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 6,
        name: "Jared",
        age_at_heir: 162,
        total_years: 962,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 7,
        name: "Enoch",
        age_at_heir: 65,
        total_years: 365,
        returned_to_dust: false,
    },
    Patriarch {
        generation: 8,
        name: "Methuselah",
        age_at_heir: 187,
        total_years: 969,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 9,
        name: "Lamech",
        age_at_heir: 182,
        total_years: 777,
        returned_to_dust: true,
    },
    Patriarch {
        generation: 10,
        name: "Noah",
        age_at_heir: 500,
        total_years: 950,
        returned_to_dust: true,
    },
];

/// Sums years from Adam's creation to Noah's birth (generations 1 through 9 = 1,056 years).
pub const fn years_to_noah_birth() -> u16 {
    let mut sum = 0u16;
    let mut i = 0;
    while i < 9 {
        sum += LINEAGE[i].age_at_heir;
        i += 1;
    }
    sum
}

/// Finds the longest-lived patriarch in Genesis 5 (Methuselah, 969 years).
pub const fn longest_lived() -> Patriarch {
    let mut oldest = LINEAGE[0];
    let mut i = 1;
    while i < LINEAGE.len() {
        if LINEAGE[i].total_years > oldest.total_years {
            oldest = LINEAGE[i];
        }
        i += 1;
    }
    oldest
}

/// Genesis 5:24 — "And Enoch walked with God: and he was not; for God took him."
///
/// Wrapping [`Human`] inside [`ManuallyDrop`] guarantees mortal [`Drop`] never runs,
/// modeling Enoch's translation without seeing death (Hebrews 11:5).
#[derive(Debug)]
pub struct TranslatedEnoch {
    inner: ManuallyDrop<Human>,
    pub years_walked_with_god: u16,
}

impl TranslatedEnoch {
    pub fn walk_with_god() -> Self {
        let mut enoch = Human::from_dust("Enoch");
        enoch.mortal = true;
        Self {
            inner: ManuallyDrop::new(enoch),
            years_walked_with_god: 300,
        }
    }

    pub fn name(&self) -> &'static str {
        self.inner.name
    }

    pub fn is_mortal_lineage(&self) -> bool {
        self.inner.mortal
    }

    /// Compile-time guarantee that `ManuallyDrop<Human>` suppresses `Human::drop`.
    pub const fn bypasses_mortal_drop() -> bool {
        needs_drop::<Human>() && !needs_drop::<ManuallyDrop<Human>>()
    }
}

/// Verifies the 10-generation chronology, Methuselah's record, and Enoch's `ManuallyDrop`.
pub fn execute() -> bool {
    let enoch_valid = {
        let enoch = TranslatedEnoch::walk_with_god();
        enoch.name() == "Enoch" && enoch.is_mortal_lineage() && enoch.years_walked_with_god == 300
    };
    let translated_count = LINEAGE.iter().filter(|p| !p.returned_to_dust).count();
    let oldest = longest_lived();

    LINEAGE.len() == 10
        && years_to_noah_birth() == 1056
        && oldest.name == "Methuselah"
        && oldest.total_years == 969
        && translated_count == 1
        && enoch_valid
        && TranslatedEnoch::bypasses_mortal_drop()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lineage_chronology_and_enoch_manually_drop() {
        assert_eq!(CHAPTER, 5);
        assert!(execute());
        assert_eq!(years_to_noah_birth(), 1056);
        assert_eq!(longest_lived().name, "Methuselah");
        assert_eq!(longest_lived().total_years, 969);
        assert!(TranslatedEnoch::bypasses_mortal_drop());
        let enoch_entry = LINEAGE[6];
        assert!(!enoch_entry.returned_to_dust);
        assert_eq!(enoch_entry.name, "Enoch");
        assert_eq!(enoch_entry.total_years, 365);
    }
}
