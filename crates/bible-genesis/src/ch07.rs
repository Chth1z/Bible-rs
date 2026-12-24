//! Genesis Chapter 7 — The Great Flood.
//!
//! Models boarding clean animals by seven pairs versus unclean animals by one pair,
//! the LORD shutting Noah inside the Ark, and the 40-day deluge filtering all living
//! creatures via [`Vec::retain`].

use alloc::vec::Vec;

pub const CHAPTER: u8 = 7;
pub const TITLE: &str = "The Great Flood";
pub const PATTERN: &str = "Clean (7 pairs) vs Unclean (1 pair) boarding + Vec::retain deluge";

pub const NOAH_AGE_AT_FLOOD: u16 = 600;
pub const RAIN_DAYS: u16 = 40;
pub const RAIN_NIGHTS: u16 = 40;
pub const WATERS_ABOVE_MOUNTAINS_CUBITS: u16 = 15;
pub const WATERS_PREVAILED_DAYS: u16 = 150;

/// Genesis 7:2 — Ritual distinction determining how many pairs enter the Ark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purity {
    Clean,
    Unclean,
}

impl Purity {
    /// Clean beasts enter by seven pairs (14 individuals); unclean by one pair (2 individuals).
    pub const fn required_pairs(self) -> usize {
        match self {
            Self::Clean => 7,
            Self::Unclean => 1,
        }
    }
}

/// A living creature either sheltered inside the Ark or left outside in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Creature {
    pub species: &'static str,
    pub purity: Purity,
    pub inside_ark: bool,
}

/// Genesis 7:2–16 — Boarding manifest for the Ark prior to the LORD shutting the door.
#[derive(Debug)]
pub struct ArkManifest {
    pub creatures: Vec<Creature>,
    pub door_shut_by_lord: bool,
}

impl ArkManifest {
    pub const fn open_for_boarding() -> Self {
        Self {
            creatures: Vec::new(),
            door_shut_by_lord: false,
        }
    }

    /// Boards the exact biblically mandated pairs (male and female) if the door is still open.
    pub fn board_kind(&mut self, species: &'static str, purity: Purity) -> bool {
        if self.door_shut_by_lord {
            return false;
        }
        let individuals = purity.required_pairs() * 2;
        for _ in 0..individuals {
            self.creatures.push(Creature {
                species,
                purity,
                inside_ark: true,
            });
        }
        true
    }

    /// Genesis 7:16 — "And the LORD shut him in."
    pub fn lord_shut_him_in(&mut self) {
        self.door_shut_by_lord = true;
    }

    pub fn count_by_purity(&self, purity: Purity) -> usize {
        self.creatures.iter().filter(|c| c.purity == purity).count()
    }
}

/// Genesis 7:17–23 — Forty days and forty nights of rain; only those in the Ark remain alive.
pub fn unleash_deluge(world: &mut Vec<Creature>, days: u16, nights: u16) -> usize {
    if days >= RAIN_DAYS && nights >= RAIN_NIGHTS {
        let before = world.len();
        world.retain(|creature| creature.inside_ark);
        before - world.len()
    } else {
        0
    }
}

/// Executes boarding, shutting of the door, and the 40-day/40-night flood judgment.
pub fn execute() -> bool {
    let mut ark = ArkManifest::open_for_boarding();
    let boarded_sheep = ark.board_kind("Sheep", Purity::Clean);
    let boarded_dove = ark.board_kind("Dove", Purity::Clean);
    let boarded_raven = ark.board_kind("Raven", Purity::Unclean);
    let boarded_lion = ark.board_kind("Lion", Purity::Unclean);
    ark.lord_shut_him_in();
    let late_entry_denied = !ark.board_kind("Latecomer", Purity::Unclean);

    let clean_count = ark.count_by_purity(Purity::Clean);
    let unclean_count = ark.count_by_purity(Purity::Unclean);

    let mut world = ark.creatures;
    world.push(Creature {
        species: "Wild Beast",
        purity: Purity::Unclean,
        inside_ark: false,
    });
    world.push(Creature {
        species: "Stray Herd",
        purity: Purity::Clean,
        inside_ark: false,
    });
    let perished = unleash_deluge(&mut world, RAIN_DAYS, RAIN_NIGHTS);

    boarded_sheep
        && boarded_dove
        && boarded_raven
        && boarded_lion
        && late_entry_denied
        && clean_count == 28
        && unclean_count == 4
        && perished == 2
        && world.len() == 32
        && world.iter().all(|c| c.inside_ark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boarding_pairs_and_deluge_retain_survivors() {
        assert_eq!(CHAPTER, 7);
        assert!(execute());
        assert_eq!(Purity::Clean.required_pairs(), 7);
        assert_eq!(Purity::Unclean.required_pairs(), 1);
        assert_eq!(NOAH_AGE_AT_FLOOD, 600);
        assert_eq!(WATERS_ABOVE_MOUNTAINS_CUBITS, 15);
        assert_eq!(WATERS_PREVAILED_DAYS, 150);
    }
}
