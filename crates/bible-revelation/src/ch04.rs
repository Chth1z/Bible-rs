//! Revelation Chapter 4 — The Heavenly Throne Room.
//!
//! An emerald rainbow encircles the throne, twenty-four elders transfer ownership of
//! their golden crowns before the throne, and four living creatures stream a ceaseless
//! trisagion iterator: "Holy, holy, holy."

use alloc::vec::Vec;
use bible_core::{Covenant, RainbowPromise};

pub const CHAPTER: u8 = 4;
pub const TITLE: &str = "The Heavenly Throne Room";
pub const PATTERN: &str =
    "Emerald Covenant throne / Ownership move of 24 crowns / Infinite Trisagion Iterator";

pub const TRISAGION: &str =
    "Holy, holy, holy, Lord God Almighty, which was, and is, and is to come";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldenCrown {
    pub elder_seat: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Elder {
    pub seat: u8,
    crown: Option<GoldenCrown>,
}

impl Elder {
    pub const fn seated(seat: u8) -> Self {
        Self {
            seat,
            crown: Some(GoldenCrown { elder_seat: seat }),
        }
    }

    pub const fn wears_crown(&self) -> bool {
        self.crown.is_some()
    }

    /// Revelation 4:10 — Transfers ownership of the golden crown before the throne.
    pub fn cast_crown_before_throne(&mut self) -> Option<GoldenCrown> {
        self.crown.take()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatureFace {
    Lion,
    Calf,
    Man,
    FlyingEagle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingCreature {
    pub face: CreatureFace,
    pub wings: u8,
    pub full_of_eyes: bool,
}

/// Ceaseless day-and-night worship iterator that never terminates (Rev 4:8).
#[derive(Debug, Clone, Copy, Default)]
pub struct CeaselessPraise {
    pulses: u64,
}

impl CeaselessPraise {
    pub const fn pulses(&self) -> u64 {
        self.pulses
    }
}

impl Iterator for CeaselessPraise {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        self.pulses = self.pulses.saturating_add(1);
        Some(TRISAGION)
    }
}

#[derive(Debug)]
pub struct ThroneRoom {
    pub emerald_rainbow: Covenant<RainbowPromise>,
    pub sea_of_glass: &'static str,
    pub seven_lamps_of_fire: u8,
    pub elders: [Elder; 24],
    pub creatures: [LivingCreature; 4],
    pub crowns_before_throne: Vec<GoldenCrown>,
}

impl ThroneRoom {
    pub fn open_door_in_heaven() -> Self {
        let elders = core::array::from_fn(|i| Elder::seated((i + 1) as u8));
        let creatures = [
            CreatureFace::Lion,
            CreatureFace::Calf,
            CreatureFace::Man,
            CreatureFace::FlyingEagle,
        ]
        .map(|face| LivingCreature {
            face,
            wings: 6,
            full_of_eyes: true,
        });

        Self {
            emerald_rainbow: Covenant::establish(
                "Revelation 4:3",
                "Emerald rainbow round about the throne",
            ),
            sea_of_glass: "Sea of glass like unto crystal",
            seven_lamps_of_fire: 7,
            elders,
            creatures,
            crowns_before_throne: Vec::new(),
        }
    }

    pub fn cast_all_crowns(&mut self) -> usize {
        for elder in &mut self.elders {
            if let Some(crown) = elder.cast_crown_before_throne() {
                self.crowns_before_throne.push(crown);
            }
        }
        self.crowns_before_throne.len()
    }

    pub const fn trisagion_stream(&self) -> CeaselessPraise {
        CeaselessPraise { pulses: 0 }
    }
}

pub fn execute() -> bool {
    let mut room = ThroneRoom::open_door_in_heaven();
    let cast = room.cast_all_crowns();
    let elders_bare = room.elders.iter().all(|e| !e.wears_crown());
    let creatures_ready = room
        .creatures
        .iter()
        .all(|c| c.wings == 6 && c.full_of_eyes);
    let mut stream = room.trisagion_stream();
    let nonstop_holy = stream
        .by_ref()
        .take(24)
        .all(|hymn| hymn.starts_with("Holy, holy, holy"));

    room.emerald_rainbow.sign.contains("Emerald")
        && room.seven_lamps_of_fire == 7
        && cast == 24
        && elders_bare
        && creatures_ready
        && nonstop_holy
        && stream.pulses() == 24
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throne_room_casts_twenty_four_crowns_and_sings_ceaselessly() {
        assert!(execute());
        let mut room = ThroneRoom::open_door_in_heaven();
        assert_eq!(room.cast_all_crowns(), 24);
        assert_eq!(room.cast_all_crowns(), 24);
        assert_eq!(room.creatures[3].face, CreatureFace::FlyingEagle);
    }
}
