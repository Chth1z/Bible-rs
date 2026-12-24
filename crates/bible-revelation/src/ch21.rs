//! Revelation 21: New Heaven, New Earth, and the New Jerusalem.
//!
//! - Defines `Death`, `Tear`, `Sorrow`, and `Pain` as `core::convert::Infallible`, proving
//!   at the type level that none of them can ever exist in the New Creation (Rev 21:4).
//! - Models eternal dwelling with the diverging Never Type (`-> !`).
//! - Encodes the New Jerusalem's `12_000`-furlong cube, 12 pearl gates, and 12 foundations.

use crate::ch05::LambOfGod;
use alloc::vec;
use bible_core::{Salvation, Sin};

pub const CHAPTER: u8 = 21;
pub const TITLE: &str = "New Heaven, New Earth, and the New Jerusalem";
pub const PATTERN: &str =
    "Uninhabited Infallible (Death/Tear/Sorrow/Pain), Never Type (-> !), 12,000-furlong cube";

pub const CITY_FURLONGS: u32 = 12_000;
pub const WALL_CUBITS: u16 = 144;

/// Twelve pearl gates inscribed with the names of the twelve tribes of Israel (Rev 21:12, 21).
pub const TWELVE_PEARL_GATES: [&str; 12] = [
    "Judah", "Reuben", "Gad", "Asher", "Naphtali", "Manasseh", "Simeon", "Levi", "Issachar",
    "Zebulun", "Joseph", "Benjamin",
];

/// Twelve precious-stone foundations bearing the twelve apostles of the Lamb (Rev 21:14, 19–20).
pub const TWELVE_FOUNDATION_STONES: [&str; 12] = [
    "Jasper",
    "Sapphire",
    "Chalcedony",
    "Emerald",
    "Sardonyx",
    "Sardius",
    "Chrysolite",
    "Beryl",
    "Topaz",
    "Chrysoprasus",
    "Jacinth",
    "Amethyst",
];

/// Revelation 21:4 — Zero-variant uninhabited types statically guaranteeing their absence.
pub type Death = core::convert::Infallible;
pub type Tear = core::convert::Infallible;
pub type Sorrow = core::convert::Infallible;
pub type Pain = core::convert::Infallible;

/// Compile-time proof that `Death` can never be constructed in the New Creation.
pub fn prove_no_death(d: Death) -> ! {
    match d {}
}

/// Finite glimpse of the New Jerusalem guarded by [`Salvation`].
pub fn preview_new_jerusalem(salvation: &Salvation, cycles: usize) -> &'static str {
    assert!(salvation.by_grace_through_faith());
    for _ in 0..cycles {
        core::hint::spin_loop();
    }
    "New Jerusalem: zero tears, zero sorrow, zero pain, Death = Infallible"
}

/// Eternal dwelling with God — diverges (`-> !`) because eternal life has no termination.
pub fn new_heaven_and_new_earth(salvation: Salvation) -> ! {
    assert!(salvation.by_grace_through_faith());
    loop {
        core::hint::spin_loop();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewJerusalem {
    pub length_furlongs: u32,
    pub breadth_furlongs: u32,
    pub height_furlongs: u32,
    pub wall_cubits: u16,
    pub pearl_gates: usize,
    pub foundation_stones: usize,
}

impl NewJerusalem {
    pub const fn descend_from_heaven() -> Self {
        Self {
            length_furlongs: CITY_FURLONGS,
            breadth_furlongs: CITY_FURLONGS,
            height_furlongs: CITY_FURLONGS,
            wall_cubits: WALL_CUBITS,
            pearl_gates: TWELVE_PEARL_GATES.len(),
            foundation_stones: TWELVE_FOUNDATION_STONES.len(),
        }
    }

    pub const fn is_perfect_cube(&self) -> bool {
        self.length_furlongs == CITY_FURLONGS
            && self.breadth_furlongs == CITY_FURLONGS
            && self.height_furlongs == CITY_FURLONGS
    }

    pub const fn has_night(&self) -> bool {
        false
    }

    pub const fn dwell(&self) -> Result<&'static str, Death> {
        Ok("Behold, I make all things new.")
    }
}

pub fn execute() -> bool {
    let city = NewJerusalem::descend_from_heaven();
    let salvation = Salvation::from_atonement(
        LambOfGod::slain_yet_standing(),
        vec![Sin::new("Genesis 3:6", "Original Sin")],
    );
    let preview = preview_new_jerusalem(&salvation, 3);
    let promise = match city.dwell() {
        Ok(msg) => msg,
        Err(never) => match never {},
    };

    city.is_perfect_cube()
        && city.pearl_gates == 12
        && city.foundation_stones == 12
        && !city.has_night()
        && promise == "Behold, I make all things new."
        && preview.contains("Death = Infallible")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uninhabited_types_and_new_jerusalem_cube() {
        let _no_death: fn(Death) -> ! = prove_no_death;
        let _eternity: fn(Salvation) -> ! = new_heaven_and_new_earth;
        assert_eq!(core::mem::size_of::<Death>(), 0);
        assert_eq!(core::mem::size_of::<Tear>(), 0);
        assert_eq!(core::mem::size_of::<Sorrow>(), 0);
        assert_eq!(core::mem::size_of::<Pain>(), 0);

        let city = NewJerusalem::descend_from_heaven();
        assert!(city.is_perfect_cube());
        assert_eq!(city.wall_cubits, 144);
        assert_eq!(city.pearl_gates, 12);
        assert_eq!(city.foundation_stones, 12);
        assert!(!city.has_night());
        assert!(execute());
    }
}
