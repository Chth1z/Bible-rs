//! Genesis Chapter 17: Name Renewal and the Sign of Circumcision.
//!
//! Models linear typestate renaming (`Abram -> Abraham`, `Sarai -> Sarah`),
//! sealing `Covenant<AbrahamicPromise>` with the eighth-day sign of
//! circumcision, and issuing the set-time promise of Isaac.

use core::marker::PhantomData;

use bible_core::{AbrahamicPromise, Covenant, Prophecy};

pub const CHAPTER: u8 = 17;
pub const TITLE: &str = "Abraham, Sarah, and the Sign of Circumcision";
pub const PATTERN: &str = "Linear Typestate Renaming & Sealed Covenant<AbrahamicPromise>";
pub const ABRAM_AGE_AT_COVENANT: u8 = 99;
pub const ISHMAEL_AGE_AT_SIGN: u8 = 13;
pub const CIRCUMCISION_DAY: u8 = 8;

/// Marker for the promised birth of Isaac (Genesis 17:19, 21).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsaacPromise;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abram;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abraham;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sarai;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sarah;

#[derive(Debug, PartialEq, Eq)]
pub struct Patriarch<NameState> {
    pub name: &'static str,
    pub age: u8,
    pub sealed: bool,
    _state: PhantomData<NameState>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Matriarch<NameState> {
    pub name: &'static str,
    pub age: u8,
    _state: PhantomData<NameState>,
}

impl Patriarch<Abram> {
    pub const fn at_ninety_nine() -> Self {
        Self {
            name: "Abram",
            age: ABRAM_AGE_AT_COVENANT,
            sealed: false,
            _state: PhantomData,
        }
    }

    /// Consumes `Abram` so the former name can never be reused after the covenant rename.
    pub const fn rename_to_abraham(self) -> Patriarch<Abraham> {
        Patriarch {
            name: "Abraham",
            age: self.age,
            sealed: self.sealed,
            _state: PhantomData,
        }
    }
}

impl Patriarch<Abraham> {
    pub fn receive_covenant_sign(&mut self, covenant: &Covenant<AbrahamicPromise>) {
        if covenant.sign == "Circumcision on the eighth day" {
            self.sealed = true;
        }
    }
}

impl Matriarch<Sarai> {
    pub const fn at_ninety() -> Self {
        Self {
            name: "Sarai",
            age: 90,
            _state: PhantomData,
        }
    }

    /// Consumes `Sarai` and transitions linearly into `Sarah`, mother of nations.
    pub const fn rename_to_sarah(self) -> Matriarch<Sarah> {
        Matriarch {
            name: "Sarah",
            age: self.age,
            _state: PhantomData,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct HouseholdMale {
    pub name: &'static str,
    pub age_days: u32,
    pub circumcised: bool,
}

impl HouseholdMale {
    pub fn apply_sign(
        &mut self,
        covenant: &Covenant<AbrahamicPromise>,
    ) -> Result<(), &'static str> {
        if self.age_days < u32::from(CIRCUMCISION_DAY) {
            return Err("Newborn males receive the covenant sign on the eighth day");
        }
        if covenant.reference != "Genesis 17:10-12" {
            return Err("Unexpected covenant reference");
        }
        self.circumcised = true;
        Ok(())
    }
}

/// El Shaddai establishes the everlasting covenant and promises Isaac by Sarah.
pub const fn establish_everlasting_covenant() -> (Covenant<AbrahamicPromise>, Prophecy<IsaacPromise>)
{
    (
        Covenant::establish("Genesis 17:10-12", "Circumcision on the eighth day"),
        Prophecy::issue(
            "Genesis 17:19-21",
            "Sarah thy wife shall bear thee a son indeed; and thou shalt call his name Isaac",
        ),
    )
}

pub fn execute() -> bool {
    let (covenant, isaac_promise) = establish_everlasting_covenant();
    let mut abraham = Patriarch::at_ninety_nine().rename_to_abraham();
    let sarah = Matriarch::at_ninety().rename_to_sarah();
    abraham.receive_covenant_sign(&covenant);

    let mut ishmael = HouseholdMale {
        name: "Ishmael",
        age_days: u32::from(ISHMAEL_AGE_AT_SIGN) * 365,
        circumcised: false,
    };
    let mut newborn = HouseholdMale {
        name: "Isaac",
        age_days: u32::from(CIRCUMCISION_DAY),
        circumcised: false,
    };

    ishmael.apply_sign(&covenant).is_ok()
        && newborn.apply_sign(&covenant).is_ok()
        && abraham.name == "Abraham"
        && abraham.sealed
        && sarah.name == "Sarah"
        && sarah.age == 90
        && ishmael.circumcised
        && newborn.circumcised
        && isaac_promise.issued_at == "Genesis 17:19-21"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renaming_and_covenant_sealing_succeed() {
        assert!(execute());
    }

    #[test]
    fn infant_under_eight_days_waits_for_eighth_day() {
        let (covenant, promise) = establish_everlasting_covenant();
        let mut infant = HouseholdMale {
            name: "Newborn",
            age_days: 7,
            circumcised: false,
        };
        assert_eq!(promise.issued_at, "Genesis 17:19-21");
        assert!(infant.apply_sign(&covenant).is_err());
        assert!(!infant.circumcised);
    }
}
