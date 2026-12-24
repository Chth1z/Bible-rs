//! Revelation 18: The Fall of Babylon the Great and the Merchants' Lament.
//!
//! - Models Babylon's sudden one-hour economic collapse by wiping its cargo inventory.
//! - Uses a non-`Copy` `Millstone` consumed by value to guarantee Babylon is found no more.
//! - Encodes the heavenly call for God's people to come out before judgment falls.

use alloc::vec;
use alloc::vec::Vec;

pub const CHAPTER: u8 = 18;
pub const TITLE: &str = "The Fall of Babylon the Great and the Merchants' Lament";
pub const PATTERN: &str =
    "One-hour cargo wipe (Vec::clear), linear Millstone sink, and Come Out separation";

pub const FALL_PROCLAMATION: &str = "Babylon the great is fallen, is fallen";
pub const SEPARATION_CALL: &str = "Come out of her, my people";

/// Representative merchandise traded in Babylon before her downfall (Rev 18:12–13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cargo {
    Gold,
    Silver,
    PreciousStones,
    FineLinen,
    PurpleAndSilk,
    CinnamonAndSpices,
    SoulsOfMen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MerchantLament {
    pub lost_commodities: usize,
    pub remaining_buyers: usize,
    pub cry: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BabylonMarket {
    pub cargo: Vec<Cargo>,
    pub standing: bool,
}

impl BabylonMarket {
    pub fn at_height_of_luxury() -> Self {
        Self {
            cargo: vec![
                Cargo::Gold,
                Cargo::Silver,
                Cargo::PreciousStones,
                Cargo::FineLinen,
                Cargo::PurpleAndSilk,
                Cargo::CinnamonAndSpices,
                Cargo::SoulsOfMen,
            ],
            standing: true,
        }
    }

    pub const fn call_to_saints(&self) -> &'static str {
        SEPARATION_CALL
    }

    /// Rev 18:17: "For in one hour so great riches is come to nought."
    pub fn collapse_in_one_hour(&mut self) -> MerchantLament {
        let lost_commodities = self.cargo.len();
        self.cargo.clear();
        self.standing = false;
        MerchantLament {
            lost_commodities,
            remaining_buyers: 0,
            cry: "Alas, alas, that great city",
        }
    }
}

/// Linear token for the great millstone cast into the sea (Rev 18:21).
#[derive(Debug, PartialEq, Eq)]
pub struct Millstone {
    pub inscription: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunkenCity {
    pub decree: &'static str,
    pub found_again: bool,
}

pub const fn cast_millstone_into_sea(stone: Millstone) -> SunkenCity {
    let Millstone { inscription } = stone;
    SunkenCity {
        decree: inscription,
        found_again: false,
    }
}

pub fn execute() -> bool {
    let mut market = BabylonMarket::at_height_of_luxury();
    let warning = market.call_to_saints();
    let lament = market.collapse_in_one_hour();
    let sunken = cast_millstone_into_sea(Millstone {
        inscription: FALL_PROCLAMATION,
    });

    warning == SEPARATION_CALL
        && !market.standing
        && market.cargo.is_empty()
        && lament.lost_commodities == 7
        && lament.remaining_buyers == 0
        && !sunken.found_again
        && sunken.decree == FALL_PROCLAMATION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_hour_collapse_wipes_cargo_and_millstone_sinks_babylon() {
        let mut market = BabylonMarket::at_height_of_luxury();
        assert_eq!(market.call_to_saints(), "Come out of her, my people");
        let lament = market.collapse_in_one_hour();
        assert!(!market.standing);
        assert!(market.cargo.is_empty());
        assert_eq!(lament.lost_commodities, 7);
        assert_eq!(lament.remaining_buyers, 0);

        let sunken = cast_millstone_into_sea(Millstone {
            inscription: "Shall be found no more at all",
        });
        assert!(!sunken.found_again);
        assert!(execute());
    }
}
