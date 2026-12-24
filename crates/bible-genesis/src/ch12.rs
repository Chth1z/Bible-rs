//! Genesis Chapter 12 — The Call of Abram and the Abrahamic Covenant.
//!
//! Models Abram's irreversible ownership move out of Ur and Haran by faith, the establishment
//! of [`Covenant<AbrahamicPromise>`], the sevenfold promise of Genesis 12:2–3, altars built in
//! Canaan, and God's preservation of Sarai during the famine descent into Egypt.

use alloc::vec::Vec;
use bible_core::{AbrahamicPromise, Covenant, Faith, WithoutWorks};
use core::marker::PhantomData;

pub const CHAPTER: u8 = 12;
pub const TITLE: &str = "The Call of Abram and the Abrahamic Covenant";
pub const PATTERN: &str =
    "Ownership move out of Haran + Covenant<AbrahamicPromise> + Faith<WithWorks>";

/// Genesis 12:2–3 — The sevenfold blessing spoken to Abram.
pub const SEVENFOLD_PROMISE: [&str; 7] = [
    "I will make of thee a great nation",
    "I will bless thee",
    "I will make thy name great",
    "Thou shalt be a blessing",
    "I will bless them that bless thee",
    "I will curse him that curseth thee",
    "In thee shall all families of the earth be blessed",
];

/// Typestate markers for Abram's geographical journey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InHaran;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InCanaan;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InEgypt;

/// Establishes the universal blessing covenant of Genesis 12:2–3.
pub const fn establish_abrahamic_covenant() -> Covenant<AbrahamicPromise> {
    Covenant::<AbrahamicPromise>::establish(
        "Genesis 12:2-3",
        "All families of the earth shall be blessed",
    )
}

/// Abram's pilgrim household parameterized by its current land.
#[derive(Debug)]
pub struct Pilgrim<Land> {
    pub patriarch: &'static str,
    pub wife: &'static str,
    pub nephew: &'static str,
    pub age_at_departure: u8,
    pub altars: Vec<&'static str>,
    _land: PhantomData<Land>,
}

impl Pilgrim<InHaran> {
    /// Genesis 12:4–5 — Abram at 75 years old in Haran prior to departure.
    pub const fn in_haran() -> Self {
        Self {
            patriarch: "Abram",
            wife: "Sarai",
            nephew: "Lot",
            age_at_departure: 75,
            altars: Vec::new(),
            _land: PhantomData,
        }
    }

    /// Genesis 12:1–5 — Consumes `InHaran` by ownership move, leaving kindred and father's house
    /// and receiving the [`Covenant<AbrahamicPromise>`].
    pub fn depart_by_faith(self) -> (Pilgrim<InCanaan>, Covenant<AbrahamicPromise>) {
        let pilgrim = Pilgrim {
            patriarch: self.patriarch,
            wife: self.wife,
            nephew: self.nephew,
            age_at_departure: self.age_at_departure,
            altars: self.altars,
            _land: PhantomData,
        };
        (pilgrim, establish_abrahamic_covenant())
    }
}

impl Pilgrim<InCanaan> {
    /// Genesis 12:7–8 — Builds an altar unto the LORD and calls upon His name.
    pub fn build_altar(&mut self, site: &'static str) {
        self.altars.push(site);
    }

    /// Genesis 12:10 — Severe famine drives Abram south into Egypt.
    pub fn descend_in_famine(self) -> Pilgrim<InEgypt> {
        Pilgrim {
            patriarch: self.patriarch,
            wife: self.wife,
            nephew: self.nephew,
            age_at_departure: self.age_at_departure,
            altars: self.altars,
            _land: PhantomData,
        }
    }
}

impl Pilgrim<InEgypt> {
    /// Genesis 12:17–20 — The LORD plagues Pharaoh's house, preserving Sarai and sending Abram back.
    pub fn preserved_and_sent_north(self) -> (Pilgrim<InCanaan>, &'static str) {
        let restored = Pilgrim {
            patriarch: self.patriarch,
            wife: self.wife,
            nephew: self.nephew,
            age_at_departure: self.age_at_departure,
            altars: self.altars,
            _land: PhantomData,
        };
        (
            restored,
            "Pharaoh's house plagued; Sarai restored untouched",
        )
    }
}

/// Runs Abram's departure from Haran, covenant sealing, Canaan altars, and Egypt deliverance.
pub fn execute() -> bool {
    let dead_faith = Faith::<WithoutWorks>::confess("The LORD hath spoken unto Abram");
    let living_faith = dead_faith.act_in_love("Departed out of Haran unto the land of Canaan");

    let (mut in_canaan, covenant) = Pilgrim::in_haran().depart_by_faith();
    in_canaan.build_altar("Shechem (Plain of Moreh)");
    in_canaan.build_altar("Bethel and Hai");

    let in_egypt = in_canaan.descend_in_famine();
    let (returned, verdict) = in_egypt.preserved_and_sent_north();

    living_faith.is_alive()
        && covenant.reference == "Genesis 12:2-3"
        && covenant.sign == "All families of the earth shall be blessed"
        && returned.age_at_departure == 75
        && returned.altars.len() == 2
        && verdict.starts_with("Pharaoh")
        && SEVENFOLD_PROMISE.len() == 7
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abram_move_out_of_haran_and_abrahamic_covenant() {
        assert_eq!(CHAPTER, 12);
        assert!(execute());

        let cov = establish_abrahamic_covenant();
        assert_eq!(cov.reference, "Genesis 12:2-3");
        assert_eq!(cov.sign, "All families of the earth shall be blessed");

        let (canaan, sealed) = Pilgrim::in_haran().depart_by_faith();
        assert_eq!(sealed, cov);
        assert_eq!(canaan.patriarch, "Abram");
        assert_eq!(canaan.wife, "Sarai");
        assert_eq!(canaan.nephew, "Lot");
    }
}
