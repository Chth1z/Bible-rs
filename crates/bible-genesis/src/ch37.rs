//! # Genesis Chapter 37 — Joseph's Coat, Prophetic Dreams, and Sale into Egypt
//!
//! Favored with a coat of many colors, young Joseph receives two prophetic dreams:
//! eleven sheaves bowing to his sheaf, and the sun, moon, and eleven stars bowing down.
//! Envious brothers cast him into a dry pit at Dothan, sell him to Ishmaelites for
//! twenty pieces of silver, and transition his `Tunic<ManyColors>` into `Tunic<BloodStained>`
//! with goat's blood to deceive Jacob.

use bible_core::Prophecy;
use core::marker::PhantomData;

pub const CHAPTER: u8 = 37;
pub const TITLE: &str = "Joseph's Coat, Prophetic Dreams, and Sale into Egypt";
pub const PATTERN: &str =
    "Tunic<ManyColors> -> Tunic<BloodStained> typestate, dual Prophecy dreams & 20-silver sale";

pub const SILVER_PRICE: u8 = 20;

#[derive(Debug, PartialEq, Eq)]
pub struct ManyColors;
#[derive(Debug, PartialEq, Eq)]
pub struct BloodStained;

/// Joseph's ornate coat transitioning irreversibly once dipped in goat's blood (Gen 37:3, 31).
#[derive(Debug, PartialEq, Eq)]
pub struct Tunic<State> {
    pub owner: &'static str,
    pub torn: bool,
    _state: PhantomData<State>,
}

impl Tunic<ManyColors> {
    pub const fn gifted_by_israel(owner: &'static str) -> Self {
        Self {
            owner,
            torn: false,
            _state: PhantomData,
        }
    }

    /// Genesis 37:31 — Kill a kid of the goats and dip the stripped coat in the blood.
    pub const fn dip_in_goat_blood(self) -> Tunic<BloodStained> {
        Tunic {
            owner: self.owner,
            torn: true,
            _state: PhantomData,
        }
    }
}

/// Marker for the prophetic ascendancy revealed in Joseph's two dreams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JosephRulership;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DreamVision {
    Sheaves { bowing_sheaves: u8 },
    Celestial { sun: bool, moon: bool, stars: u8 },
}

pub const fn joseph_dreams() -> (Prophecy<JosephRulership>, [DreamVision; 2]) {
    let oracle = Prophecy::issue(
        "Genesis 37:7-9",
        "Sheaves, sun, moon, and 11 stars bowed down",
    );
    let visions = [
        DreamVision::Sheaves { bowing_sheaves: 11 },
        DreamVision::Celestial {
            sun: true,
            moon: true,
            stars: 11,
        },
    ];
    (oracle, visions)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JosephState {
    InHebron,
    DryPit { water_depth: u8 },
    SoldToIshmaelites { silver_pieces: u8 },
    InEgypt,
}

impl JosephState {
    pub const fn cast_into_pit(self) -> Result<Self, &'static str> {
        match self {
            Self::InHebron => Ok(Self::DryPit { water_depth: 0 }),
            _ => Err("Joseph arrives at Dothan from Hebron"),
        }
    }

    pub const fn sell_to_caravan(self) -> Result<Self, &'static str> {
        match self {
            Self::DryPit { water_depth: 0 } => Ok(Self::SoldToIshmaelites {
                silver_pieces: SILVER_PRICE,
            }),
            _ => Err("Joseph must be drawn from the dry pit before sale"),
        }
    }

    pub const fn deliver_to_egypt(self) -> Result<Self, &'static str> {
        match self {
            Self::SoldToIshmaelites { .. } => Ok(Self::InEgypt),
            _ => Err("Requires Ishmaelite caravan transport"),
        }
    }
}

pub fn execute() -> bool {
    let (prophecy, visions) = joseph_dreams();
    let stained_coat = Tunic::gifted_by_israel("Joseph").dip_in_goat_blood();
    let pit = JosephState::InHebron.cast_into_pit();
    let sold = pit.and_then(JosephState::sell_to_caravan);
    let egypt = sold.and_then(JosephState::deliver_to_egypt);

    prophecy.issued_at == "Genesis 37:7-9"
        && visions[0] == DreamVision::Sheaves { bowing_sheaves: 11 }
        && visions[1]
            == DreamVision::Celestial {
                sun: true,
                moon: true,
                stars: 11,
            }
        && stained_coat.torn
        && pit == Ok(JosephState::DryPit { water_depth: 0 })
        && sold == Ok(JosephState::SoldToIshmaelites { silver_pieces: 20 })
        && egypt == Ok(JosephState::InEgypt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joseph_dreams_dry_pit_silver_sale_and_blood_coat() {
        assert_eq!(CHAPTER, 37);
        assert!(execute());
        assert!(JosephState::InHebron.sell_to_caravan().is_err());
        assert_eq!(SILVER_PRICE, 20);
    }
}
