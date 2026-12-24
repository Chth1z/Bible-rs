//! Genesis Chapter 1 — The Seven Days of Creation.
//!
//! Models creation *ex nihilo* from an uninitialized [`Void`] (`MaybeUninit`) through a
//! 7-day compile-time typestate machine, strongly-typed [`CreationVerdict`]s, and humanity
//! inherently bearing [`ImagoDei`].

use bible_core::{Human, Word};
use core::marker::PhantomData;
use core::mem::MaybeUninit;

pub const CHAPTER: u8 = 1;
pub const TITLE: &str = "The Seven Days of Creation";
pub const PATTERN: &str =
    "MaybeUninit ex nihilo + 7-day compile-time typestate + typed CreationVerdict + ImagoDei";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day1Light;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day2Firmament;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day3LandAndFlora;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day4Luminaries;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day5SeaAndSky;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day6Humanity;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day7Sabbath;

/// Strongly-typed divine appraisal across the creation week (Genesis 1:4–2:3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationVerdict {
    Good,
    VeryGood,
    BlessedAndSanctified,
}

/// Genesis 1:26–27 — Humanity inherently bears the Image of God with dominion stewardship.
pub trait ImagoDei {
    fn reflects_creator(&self) -> bool;
    fn dominion_domains(&self) -> &'static [&'static str];
}

impl ImagoDei for Human {
    fn reflects_creator(&self) -> bool {
        true
    }

    fn dominion_domains(&self) -> &'static [&'static str] {
        &[
            "fish of the sea",
            "fowl of the air",
            "cattle",
            "all the earth",
        ]
    }
}

/// The created cosmos parameterized by its compile-time creation day.
///
/// Attempting to create humanity out of order (before Days 1–5) fails to compile:
/// ```compile_fail
/// use bible_core::Word;
/// use bible_genesis::ch01::Void;
///
/// let _out_of_order = Void::tohu_wa_bohu()
///     .speak_light(Word::LOGOS)
///     .create_humanity("Adam"); // Compile error: Day1Light has no `create_humanity`!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Cosmos<Day = Day1Light> {
    pub days_completed: u8,
    pub verdict: CreationVerdict,
    pub work_spoken: &'static str,
    _day: PhantomData<Day>,
}

/// Genesis 1:2 — The earth was without form, and void (*tohu wa-bohu*): uninitialized memory.
pub struct Void(MaybeUninit<Cosmos>);

impl Void {
    pub const fn tohu_wa_bohu() -> Self {
        Self(MaybeUninit::uninit())
    }

    /// Genesis 1:3–5 — Day 1: Creation *ex nihilo* by the spoken [`Word`].
    pub fn speak_light(mut self, fiat: Word) -> Cosmos<Day1Light> {
        self.0.write(Cosmos {
            days_completed: 1,
            verdict: CreationVerdict::Good,
            work_spoken: fiat.0,
            _day: PhantomData,
        });
        // SAFETY: `self.0` was just initialized in full by `MaybeUninit::write`.
        unsafe { self.0.assume_init() }
    }
}

impl Cosmos<Day1Light> {
    pub const fn divide_firmament(self) -> Cosmos<Day2Firmament> {
        Cosmos {
            days_completed: 2,
            verdict: CreationVerdict::Good,
            work_spoken: "Firmament called Heaven",
            _day: PhantomData,
        }
    }
}

impl Cosmos<Day2Firmament> {
    pub const fn gather_land_and_flora(self) -> Cosmos<Day3LandAndFlora> {
        Cosmos {
            days_completed: 3,
            verdict: CreationVerdict::Good,
            work_spoken: "Dry land, seas, and flora",
            _day: PhantomData,
        }
    }
}

impl Cosmos<Day3LandAndFlora> {
    pub const fn set_luminaries(self) -> Cosmos<Day4Luminaries> {
        Cosmos {
            days_completed: 4,
            verdict: CreationVerdict::Good,
            work_spoken: "Sun, moon, and stars",
            _day: PhantomData,
        }
    }
}

impl Cosmos<Day4Luminaries> {
    pub const fn fill_sea_and_sky(self) -> Cosmos<Day5SeaAndSky> {
        Cosmos {
            days_completed: 5,
            verdict: CreationVerdict::Good,
            work_spoken: "Sea creatures and winged fowl",
            _day: PhantomData,
        }
    }
}

impl Cosmos<Day5SeaAndSky> {
    pub fn create_humanity(self, name: &'static str) -> (Cosmos<Day6Humanity>, Human) {
        let cosmos = Cosmos {
            days_completed: 6,
            verdict: CreationVerdict::VeryGood,
            work_spoken: "Humanity in Imago Dei",
            _day: PhantomData,
        };
        (cosmos, Human::from_dust(name))
    }
}

impl Cosmos<Day6Humanity> {
    pub const fn rest_on_sabbath(self) -> Cosmos<Day7Sabbath> {
        Cosmos {
            days_completed: 7,
            verdict: CreationVerdict::BlessedAndSanctified,
            work_spoken: "Sabbath rest",
            _day: PhantomData,
        }
    }
}

impl Cosmos<Day7Sabbath> {
    pub const fn is_complete(&self) -> bool {
        self.days_completed == 7 && matches!(self.verdict, CreationVerdict::BlessedAndSanctified)
    }
}

/// Runs the 7-day creation sequence and verifies `ImagoDei` and Sabbath invariants.
pub fn execute() -> bool {
    let (day6, adam) = Void::tohu_wa_bohu()
        .speak_light(Word("Let there be light"))
        .divide_firmament()
        .gather_land_and_flora()
        .set_luminaries()
        .fill_sea_and_sky()
        .create_humanity("Adam");
    let very_good = day6.verdict == CreationVerdict::VeryGood;
    let sabbath = day6.rest_on_sabbath();

    sabbath.is_complete()
        && very_good
        && adam.reflects_creator()
        && adam.dominion_domains().len() == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_day_typestate_completes_on_sabbath() {
        assert_eq!(CHAPTER, 1);
        assert!(execute());

        let (day6, humanity) = Void::tohu_wa_bohu()
            .speak_light(Word::LOGOS)
            .divide_firmament()
            .gather_land_and_flora()
            .set_luminaries()
            .fill_sea_and_sky()
            .create_humanity("Adam");
        assert_eq!(day6.days_completed, 6);
        assert_eq!(day6.verdict, CreationVerdict::VeryGood);
        assert!(humanity.reflects_creator());
        assert!(!humanity.mortal);

        let sabbath = day6.rest_on_sabbath();
        assert!(sabbath.is_complete());
        assert_eq!(sabbath.verdict, CreationVerdict::BlessedAndSanctified);
    }
}
