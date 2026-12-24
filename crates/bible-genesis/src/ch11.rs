//! Genesis Chapter 11 — The Tower of Babel and the Lineage of Shem to Abram.
//!
//! Models humanity's unified speech on the plain of Shinar shattered into invalid UTF-8
//! (`core::str::Utf8Error`) when their tower aspires to heaven, paired with the ten-generation
//! line from Shem to Abram in Ur and Haran.

use alloc::string::String;
use alloc::vec;
use core::str::Utf8Error;

pub const CHAPTER: u8 = 11;
pub const TITLE: &str = "The Tower of Babel";
pub const PATTERN: &str =
    "Result<String, core::str::Utf8Error> speech confusion + Shem-to-Abram line";

/// Seven-tier threshold at which human ambition attempts to reach heaven (Genesis 11:4–7).
pub const HEAVEN_THRESHOLD: usize = 7;

/// Genesis 11:3 — Shinar's baked brick and bitumen construction materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShinarMaterial {
    BrickForStone,
    SlimeForMortar,
}

/// Genesis 11:10–26 — Ten generations from Shem to Abram.
pub const SHEM_TO_ABRAM: [&str; 10] = [
    "Shem", "Arphaxad", "Salah", "Eber", "Peleg", "Reu", "Serug", "Nahor", "Terah", "Abram",
];

/// Genesis 11:4–9 — Attempts to build the Tower of Babel to `height`.
///
/// Below [`HEAVEN_THRESHOLD`], the whole earth remains of one language and one speech.
/// Reaching or exceeding [`HEAVEN_THRESHOLD`], the LORD confounds their language, yielding
/// a [`Utf8Error`] that awaits redemption at Pentecost (Acts 2).
pub fn build_tower_of_babel(height: usize) -> Result<String, Utf8Error> {
    if height < HEAVEN_THRESHOLD {
        Ok(String::from("One lip, one speech in the plain of Shinar"))
    } else {
        let confused = vec![0xFFu8, 0xFE, 0x80, 0xC3, 0x28];
        String::from_utf8(confused).map_err(|err| err.utf8_error())
    }
}

/// State of the city-and-tower enterprise on the plain of Shinar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShinarEnterprise {
    pub masonry: ShinarMaterial,
    pub mortar: ShinarMaterial,
    pub city_abandoned: bool,
    pub scattered_abroad: bool,
}

impl ShinarEnterprise {
    pub const fn begin_on_plain() -> Self {
        Self {
            masonry: ShinarMaterial::BrickForStone,
            mortar: ShinarMaterial::SlimeForMortar,
            city_abandoned: false,
            scattered_abroad: false,
        }
    }

    pub fn build_to(&mut self, height: usize) -> Result<String, Utf8Error> {
        let outcome = build_tower_of_babel(height);
        if outcome.is_err() {
            self.city_abandoned = true;
            self.scattered_abroad = true;
        }
        outcome
    }
}

/// Genesis 11:27–32 — Terah's household journeying from Ur of the Chaldees to Haran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HaranSojourn {
    pub origin: &'static str,
    pub current_city: &'static str,
    pub heir: &'static str,
    pub wife: &'static str,
    pub sarai_barren: bool,
}

impl HaranSojourn {
    pub const fn pause_in_haran() -> Self {
        Self {
            origin: "Ur of the Chaldees",
            current_city: "Haran",
            heir: "Abram",
            wife: "Sarai",
            sarai_barren: true,
        }
    }
}

/// Executes Babel's confusion of tongues, scattering abroad, and the Shem-to-Abram lineage.
pub fn execute() -> bool {
    let foundation = build_tower_of_babel(3);
    let mut project = ShinarEnterprise::begin_on_plain();
    let confounded = project.build_to(100);
    let sojourn = HaranSojourn::pause_in_haran();

    foundation.is_ok()
        && confounded.is_err()
        && project.city_abandoned
        && project.scattered_abroad
        && SHEM_TO_ABRAM.len() == 10
        && SHEM_TO_ABRAM[0] == "Shem"
        && SHEM_TO_ABRAM[9] == "Abram"
        && sojourn.current_city == "Haran"
        && sojourn.sarai_barren
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tower_of_babel_confounds_speech_into_utf8_error() {
        assert_eq!(CHAPTER, 11);
        assert!(execute());

        let unified = build_tower_of_babel(0).expect("ground level keeps unified speech");
        assert_eq!(unified, "One lip, one speech in the plain of Shinar");

        let err = build_tower_of_babel(HEAVEN_THRESHOLD)
            .expect_err("tower reaching heaven must confound language into Utf8Error");
        assert_eq!(err.valid_up_to(), 0);
    }
}
