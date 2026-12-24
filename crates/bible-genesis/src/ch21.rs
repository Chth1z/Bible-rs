//! Genesis Chapter 21: Birth of Isaac, the Opened Well, and the Beersheba Treaty.
//!
//! Models the fulfillment of Isaac's promised birth at Abraham's age of 100,
//! God opening Hagar's eyes to a hidden well in the wilderness of Beersheba,
//! and the seven-ewe-lamb covenant oath between Abraham and Abimelech.

use bible_core::{Fulfilled, Prophecy};

pub const CHAPTER: u8 = 21;
pub const TITLE: &str = "Birth of Isaac, the Opened Well, and Beersheba";
pub const PATTERN: &str = "Prophecy Fulfillment, Option-Revealed Well, & Seven-Lamb Treaty";
pub const ABRAHAM_AGE_AT_ISAAC_BIRTH: u8 = 100;
pub const CIRCUMCISION_DAY: u8 = 8;
pub const EWE_LAMB_WITNESSES: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsaacBirth;

#[derive(Debug, PartialEq, Eq)]
pub struct NewbornIsaac {
    pub name: &'static str,
    pub meaning: &'static str,
    pub father_age: u8,
    pub circumcised_day: u8,
}

/// Fulfills the set-time promise of Isaac ("Laughter") when Abraham is 100 years old.
pub fn deliver_promised_son(
    promise: Prophecy<IsaacBirth>,
    abraham_age: u8,
) -> Result<(NewbornIsaac, Fulfilled<IsaacBirth>), &'static str> {
    if abraham_age != ABRAHAM_AGE_AT_ISAAC_BIRTH {
        return Err("Isaac was born at the set time when Abraham was an hundred years old");
    }
    let isaac = NewbornIsaac {
        name: "Isaac",
        meaning: "Laughter",
        father_age: abraham_age,
        circumcised_day: CIRCUMCISION_DAY,
    };
    Ok((isaac, promise.fulfill("Genesis 21:2-5")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildernessWell {
    pub location: &'static str,
    pub water_supply: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HagarInBeersheba {
    pub bottle_water: u32,
    pub eyes_opened: bool,
    pub god_heard_lad: bool,
}

impl HagarInBeersheba {
    pub const fn spent_waterskin() -> Self {
        Self {
            bottle_water: 0,
            eyes_opened: false,
            god_heard_lad: true,
        }
    }

    /// Genesis 21:19: God opens Hagar's eyes to see the well of water in Beersheba.
    pub fn reveal_well(&mut self) -> Option<WildernessWell> {
        if !self.god_heard_lad {
            return None;
        }
        self.eyes_opened = true;
        self.bottle_water = 100;
        Some(WildernessWell {
            location: "Wilderness of Beersheba",
            water_supply: 1_000,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EweLamb {
    pub index: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BeershebaTreaty {
    pub site_name: &'static str,
    pub parties: (&'static str, &'static str),
    pub witness_lambs: [EweLamb; EWE_LAMB_WITNESSES],
    pub well_title_confirmed: bool,
}

/// Genesis 21:27-31: Abraham sets seven ewe lambs apart as legal witness to his well.
pub fn swear_beersheba_treaty(witness_lambs: [EweLamb; EWE_LAMB_WITNESSES]) -> BeershebaTreaty {
    BeershebaTreaty {
        site_name: "Beer-sheba (Well of the Sevenfold Oath)",
        parties: ("Abraham", "Abimelech"),
        witness_lambs,
        well_title_confirmed: true,
    }
}

pub fn execute() -> bool {
    let promise = Prophecy::<IsaacBirth>::issue("Genesis 17:21", "My covenant with Isaac");
    let Ok((isaac, fulfilled)) = deliver_promised_son(promise, ABRAHAM_AGE_AT_ISAAC_BIRTH) else {
        return false;
    };
    let mut hagar = HagarInBeersheba::spent_waterskin();
    let Some(well) = hagar.reveal_well() else {
        return false;
    };
    let lambs = core::array::from_fn(|i| EweLamb {
        index: (i + 1) as u8,
    });
    let treaty = swear_beersheba_treaty(lambs);

    isaac.name == "Isaac"
        && isaac.meaning == "Laughter"
        && isaac.circumcised_day == CIRCUMCISION_DAY
        && fulfilled.fulfilled_at == "Genesis 21:2-5"
        && hagar.eyes_opened
        && hagar.bottle_water > 0
        && well.water_supply > 0
        && treaty.witness_lambs.len() == EWE_LAMB_WITNESSES
        && treaty.witness_lambs[6].index == 7
        && treaty.well_title_confirmed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birth_well_and_seven_lamb_treaty_succeed() {
        assert!(execute());
    }

    #[test]
    fn promise_requires_abraham_age_one_hundred() {
        let p = Prophecy::<IsaacBirth>::issue("Genesis 17:21", "Isaac at set time");
        assert!(deliver_promised_son(p, 99).is_err());
    }
}
