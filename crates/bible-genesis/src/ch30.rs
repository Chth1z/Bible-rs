//! # Genesis Chapter 30 — Birth of the Tribes and the Speckled Flock
//!
//! Seven additional sons (Dan through Joseph) are born in Padan-aram, bringing the
//! household to eleven sons before Benjamin. Jacob negotiates wages with Laban by coat
//! pattern, modeled via `Iterator::partition` splitting speckled, spotted, and ringstraked
//! livestock from Laban's solid-colored stock.

use alloc::vec::Vec;

pub const CHAPTER: u8 = 30;
pub const TITLE: &str = "Birth of the Tribes and the Speckled Flock";
pub const PATTERN: &str =
    "Iterator::partition flock wage filter (Speckled/Spotted vs Solid) & selective breeding";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mother {
    Leah,
    Bilhah,
    Zilpah,
    Rachel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribalBirth {
    pub name: &'static str,
    pub mother: Mother,
}

/// Seven sons born in Genesis 30 (following Reuben, Simeon, Levi, and Judah in ch. 29).
pub const CHAPTER_30_SONS: [TribalBirth; 7] = [
    TribalBirth {
        name: "Dan",
        mother: Mother::Bilhah,
    },
    TribalBirth {
        name: "Naphtali",
        mother: Mother::Bilhah,
    },
    TribalBirth {
        name: "Gad",
        mother: Mother::Zilpah,
    },
    TribalBirth {
        name: "Asher",
        mother: Mother::Zilpah,
    },
    TribalBirth {
        name: "Issachar",
        mother: Mother::Leah,
    },
    TribalBirth {
        name: "Zebulun",
        mother: Mother::Leah,
    },
    TribalBirth {
        name: "Joseph",
        mother: Mother::Rachel,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoatPattern {
    SolidWhite,
    SolidBlack,
    Speckled,
    Spotted,
    Ringstraked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vigor {
    Feeble,
    Strong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Animal {
    pub tag: u16,
    pub pattern: CoatPattern,
    pub vigor: Vigor,
}

impl Animal {
    /// Genesis 30:32 — Every speckled, spotted, or ringstraked animal becomes Jacob's hire.
    pub const fn is_jacobs_wage(&self) -> bool {
        matches!(
            self.pattern,
            CoatPattern::Speckled | CoatPattern::Spotted | CoatPattern::Ringstraked
        )
    }
}

/// Partition a mixed flock into `(jacobs_flock, labans_flock)` using `Iterator::partition`.
pub fn partition_flock(flock: &[Animal]) -> (Vec<Animal>, Vec<Animal>) {
    flock.iter().copied().partition(Animal::is_jacobs_wage)
}

/// Genesis 30:41-42 — Peeled rods before stronger stock yield patterned offspring for Jacob,
/// while the feeble remain solid for Laban.
pub fn breed_generation(parents: &[Animal]) -> Vec<Animal> {
    parents
        .iter()
        .map(|parent| {
            let pattern = match (parent.vigor, parent.pattern) {
                (Vigor::Strong, CoatPattern::SolidWhite) => CoatPattern::Ringstraked,
                (Vigor::Strong, CoatPattern::SolidBlack) => CoatPattern::Speckled,
                (Vigor::Strong, _) => CoatPattern::Spotted,
                (Vigor::Feeble, _) => CoatPattern::SolidWhite,
            };
            Animal {
                tag: parent.tag + 100,
                pattern,
                vigor: parent.vigor,
            }
        })
        .collect()
}

pub fn count_sons_of(births: &[TribalBirth], mother: Mother) -> usize {
    births.iter().filter(|b| b.mother == mother).count()
}

pub fn execute() -> bool {
    let herd = [
        Animal {
            tag: 1,
            pattern: CoatPattern::SolidWhite,
            vigor: Vigor::Strong,
        },
        Animal {
            tag: 2,
            pattern: CoatPattern::SolidBlack,
            vigor: Vigor::Strong,
        },
        Animal {
            tag: 3,
            pattern: CoatPattern::Spotted,
            vigor: Vigor::Strong,
        },
        Animal {
            tag: 4,
            pattern: CoatPattern::SolidWhite,
            vigor: Vigor::Feeble,
        },
        Animal {
            tag: 5,
            pattern: CoatPattern::Speckled,
            vigor: Vigor::Strong,
        },
    ];
    let offspring = breed_generation(&herd);
    let (jacobs, labans) = partition_flock(&offspring);

    jacobs.len() == 4
        && labans.len() == 1
        && jacobs.iter().all(|a| a.vigor == Vigor::Strong)
        && 4 + CHAPTER_30_SONS.len() == 11
        && count_sons_of(&CHAPTER_30_SONS, Mother::Rachel) == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selective_breeding_partitions_strong_flock_to_jacob() {
        assert_eq!(CHAPTER, 30);
        assert!(execute());
        let sample = [
            Animal {
                tag: 10,
                pattern: CoatPattern::Speckled,
                vigor: Vigor::Strong,
            },
            Animal {
                tag: 11,
                pattern: CoatPattern::SolidWhite,
                vigor: Vigor::Feeble,
            },
            Animal {
                tag: 12,
                pattern: CoatPattern::Ringstraked,
                vigor: Vigor::Strong,
            },
        ];
        let (jacobs, labans) = partition_flock(&sample);
        assert_eq!((jacobs.len(), labans.len()), (2, 1));
        assert_eq!(count_sons_of(&CHAPTER_30_SONS, Mother::Bilhah), 2);
        assert_eq!(count_sons_of(&CHAPTER_30_SONS, Mother::Zilpah), 2);
    }
}
