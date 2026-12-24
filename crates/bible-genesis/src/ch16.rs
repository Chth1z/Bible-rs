//! Genesis Chapter 16: Hagar in the Wilderness and El Roi.
//!
//! Models Hagar's flight to the fountain on the way to Shur, her encounter with
//! `ElRoi` ("Thou God seest me"), the naming prophecy of Ishmael ("God hears"),
//! and Ishmael's birth when Abram is eighty-six years old.

use bible_core::{Fulfilled, Prophecy};

pub const CHAPTER: u8 = 16;
pub const TITLE: &str = "Hagar in the Wilderness and El Roi";
pub const PATTERN: &str = "Divine Witness (El Roi) Transforming Wilderness Exile into Promise";
pub const ABRAM_AGE_AT_ISHMAEL_BIRTH: u8 = 86;

/// Marker type for the promise concerning Ishmael (Genesis 16:11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IshmaelBirth;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HagarLocation {
    SaraiHousehold,
    FountainOnWayToShur,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hagar {
    pub name: &'static str,
    pub location: HagarLocation,
    pub afflicted: bool,
    pub son_name: Option<&'static str>,
}

impl Hagar {
    pub const fn flee_into_wilderness() -> Self {
        Self {
            name: "Hagar",
            location: HagarLocation::FountainOnWayToShur,
            afflicted: true,
            son_name: None,
        }
    }
}

/// El Roi — "The God who sees me" (Genesis 16:13).
#[derive(Debug, Clone, Copy, Default)]
pub struct ElRoi;

#[derive(Debug, PartialEq, Eq)]
pub struct WildernessEncounter {
    pub divine_name: &'static str,
    pub well_name: &'static str,
    pub child_name: &'static str,
    pub child_meaning: &'static str,
    pub oracle: Prophecy<IshmaelBirth>,
}

impl ElRoi {
    /// Finds Hagar by the fountain of water in the wilderness and speaks the promise.
    pub fn behold(&self, hagar: &Hagar) -> Option<WildernessEncounter> {
        if hagar.location != HagarLocation::FountainOnWayToShur || !hagar.afflicted {
            return None;
        }
        Some(WildernessEncounter {
            divine_name: "El Roi (Thou God seest me)",
            well_name: "Beer-lahai-roi",
            child_name: "Ishmael",
            child_meaning: "The LORD hath heard thy affliction",
            oracle: Prophecy::issue(
                "Genesis 16:10-11",
                "I will multiply thy seed exceedingly; thou shalt call his name Ishmael",
            ),
        })
    }
}

/// Hagar obeys the Angel of the LORD, returns to Sarai's household, and bears Ishmael.
pub fn return_and_bear_ishmael(
    hagar: &mut Hagar,
    encounter: WildernessEncounter,
    abram_age: u8,
) -> Result<Fulfilled<IshmaelBirth>, &'static str> {
    if abram_age != ABRAM_AGE_AT_ISHMAEL_BIRTH {
        return Err("Ishmael was born when Abram was fourscore and six years old");
    }
    hagar.location = HagarLocation::SaraiHousehold;
    hagar.afflicted = false;
    hagar.son_name = Some(encounter.child_name);
    Ok(encounter.oracle.fulfill("Genesis 16:15-16"))
}

pub fn execute() -> bool {
    let mut hagar = Hagar::flee_into_wilderness();
    let Some(encounter) = ElRoi.behold(&hagar) else {
        return false;
    };
    let (well, divine_title, meaning) = (
        encounter.well_name,
        encounter.divine_name,
        encounter.child_meaning,
    );
    let Ok(fulfilled) = return_and_bear_ishmael(&mut hagar, encounter, ABRAM_AGE_AT_ISHMAEL_BIRTH)
    else {
        return false;
    };

    well == "Beer-lahai-roi"
        && divine_title == "El Roi (Thou God seest me)"
        && meaning == "The LORD hath heard thy affliction"
        && hagar.location == HagarLocation::SaraiHousehold
        && hagar.son_name == Some("Ishmael")
        && !hagar.afflicted
        && fulfilled.fulfilled_at == "Genesis 16:15-16"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_roi_sees_hagar_and_fulfills_ishmael_birth() {
        assert!(execute());
    }

    #[test]
    fn wrong_abram_age_fails_chronology_invariant() {
        let mut hagar = Hagar::flee_into_wilderness();
        let encounter = ElRoi.behold(&hagar).unwrap();
        assert!(return_and_bear_ishmael(&mut hagar, encounter, 75).is_err());
    }
}
