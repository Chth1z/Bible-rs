//! Revelation Chapter 5 — The Seven-Sealed Scroll and the Lamb Slain Yet Standing.
//!
//! Compile-time typestate guarantees that only [`LambOfGod`] can unseal each seal in
//! strict order (`Seal7 -> Seal6 -> ... -> Seal1 -> Unsealed`) and that `Scroll::open`
//! does not exist until all seven seals have been broken.

use bible_core::SinlessLamb;
use core::marker::PhantomData;

pub const CHAPTER: u8 = 5;
pub const TITLE: &str = "The Seven-Sealed Scroll and the Worthy Lamb";
pub const PATTERN: &str =
    "Compile-time 7-step Seal typestate / Zero-sized LambOfGod capability token";

/// The Lion of the tribe of Judah, a Lamb as it had been slain yet standing (Rev 5:5–6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LambOfGod;

impl SinlessLamb for LambOfGod {
    fn is_sinless(&self) -> bool {
        true
    }
}

impl LambOfGod {
    pub const fn slain_yet_standing() -> Self {
        Self
    }

    pub const fn horns_and_eyes(&self) -> (u8, u8) {
        (7, 7)
    }

    pub const fn new_song(&self) -> &'static str {
        "Worthy is the Lamb that was slain to receive power, riches, wisdom, strength, honour, glory, and blessing"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal7;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal6;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal5;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal4;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal3;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal2;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seal1;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsealed;

/// Type-level state transition trait advancing the scroll one seal closer to opening.
pub trait NextSeal {
    type Next;
    const REMAINING: u8;
}

impl NextSeal for Seal7 {
    type Next = Seal6;
    const REMAINING: u8 = 7;
}
impl NextSeal for Seal6 {
    type Next = Seal5;
    const REMAINING: u8 = 6;
}
impl NextSeal for Seal5 {
    type Next = Seal4;
    const REMAINING: u8 = 5;
}
impl NextSeal for Seal4 {
    type Next = Seal3;
    const REMAINING: u8 = 4;
}
impl NextSeal for Seal3 {
    type Next = Seal2;
    const REMAINING: u8 = 3;
}
impl NextSeal for Seal2 {
    type Next = Seal1;
    const REMAINING: u8 = 2;
}
impl NextSeal for Seal1 {
    type Next = Unsealed;
    const REMAINING: u8 = 1;
}

/// The scroll written within and on the backside, sealed with seven seals (Rev 5:1).
///
/// Attempting to open the scroll before all seven seals are unsealed fails to compile:
///
/// ```compile_fail
/// use bible_revelation::ch05::Scroll;
///
/// let _decree = Scroll::sealed().open();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Scroll<State> {
    decree: &'static str,
    seals_broken: u8,
    _state: PhantomData<State>,
}

impl Scroll<Seal7> {
    pub const fn sealed() -> Self {
        Self {
            decree: "The redemptive inheritance of heaven and earth",
            seals_broken: 0,
            _state: PhantomData,
        }
    }
}

impl<S: NextSeal> Scroll<S> {
    pub const fn remaining_seals(&self) -> u8 {
        S::REMAINING
    }

    pub fn unseal(self, _worthy: &LambOfGod) -> Scroll<S::Next> {
        Scroll {
            decree: self.decree,
            seals_broken: self.seals_broken + 1,
            _state: PhantomData,
        }
    }
}

impl Scroll<Unsealed> {
    pub const fn seals_broken(&self) -> u8 {
        self.seals_broken
    }

    pub const fn open(self) -> &'static str {
        self.decree
    }
}

pub fn execute() -> bool {
    let lamb = LambOfGod::slain_yet_standing();
    let s1 = Scroll::sealed()
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb);
    let remaining_before_last = s1.remaining_seals();
    let unsealed = s1.unseal(&lamb);
    let total_broken = unsealed.seals_broken();
    let decree = unsealed.open();

    lamb.horns_and_eyes() == (7, 7)
        && remaining_before_last == 1
        && total_broken == 7
        && decree.contains("inheritance")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamb_unseals_all_seven_seals_in_order() {
        assert!(execute());
        let lamb = LambOfGod;
        let scroll = Scroll::sealed();
        assert_eq!(scroll.remaining_seals(), 7);
        let opened = scroll
            .unseal(&lamb)
            .unseal(&lamb)
            .unseal(&lamb)
            .unseal(&lamb)
            .unseal(&lamb)
            .unseal(&lamb)
            .unseal(&lamb)
            .open();
        assert!(opened.contains("redemptive"));
        assert!(lamb.new_song().contains("Worthy is the Lamb"));
    }
}
