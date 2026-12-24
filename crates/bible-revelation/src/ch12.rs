//! Revelation 12: The Woman Clothed with the Sun, the Great Red Dragon, and War in Heaven.
//!
//! - Connects the Great Red Dragon directly to the ancient serpent of Genesis 3.
//! - Uses a realm typestate (`HeavenlyRealm` -> `EarthlyExile`) so Michael's victory removes
//!   the dragon's heavenly accusing standing at compile time.
//! - Models overcoming by the blood of the Lamb and the word of testimony (Rev 12:11).

use core::marker::PhantomData;

pub const CHAPTER: u8 = 12;
pub const TITLE: &str = "The Woman Clothed with the Sun and the Great Red Dragon";
pub const PATTERN: &str =
    "Realm typestate (HeavenlyRealm -> EarthlyExile), Genesis 3 serpent link, and Lamb victory";

pub const CROWN_STARS: u8 = 12;
pub const WILDERNESS_DAYS: u16 = 1_260;
pub const ANCIENT_SERPENT_ORIGIN: &str = "Genesis 3:1";

pub struct HeavenlyRealm;
pub struct EarthlyExile;

/// Woman clothed with the sun, moon under her feet, and crown of 12 stars (Rev 12:1, 5–6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunClothedWoman {
    pub crown_stars: u8,
    pub sheltered_days: u16,
}

impl SunClothedWoman {
    pub const fn appear() -> Self {
        Self {
            crown_stars: CROWN_STARS,
            sheltered_days: 0,
        }
    }

    pub const fn bear_male_child(&self) -> MaleChild {
        MaleChild {
            rule_scepter: "Rod of iron",
            caught_up_to_throne: true,
        }
    }

    pub fn flee_to_wilderness(&mut self) -> u16 {
        self.sheltered_days = WILDERNESS_DAYS;
        self.sheltered_days
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaleChild {
    pub rule_scepter: &'static str,
    pub caught_up_to_throne: bool,
}

/// The Great Red Dragon — identified as that old serpent from Genesis 3 (Rev 12:3, 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreatRedDragon<Realm> {
    pub heads: u8,
    pub horns: u8,
    pub serpent_origin: &'static str,
    _realm: PhantomData<Realm>,
}

impl GreatRedDragon<HeavenlyRealm> {
    pub const fn rise_as_accuser() -> Self {
        Self {
            heads: 7,
            horns: 10,
            serpent_origin: ANCIENT_SERPENT_ORIGIN,
            _realm: PhantomData,
        }
    }

    pub const fn accuse_brethren(&self) -> &'static str {
        "Accusing them before our God day and night"
    }
}

impl GreatRedDragon<EarthlyExile> {
    pub const fn has_short_time(&self) -> bool {
        true
    }
}

/// Michael and his angels cast the dragon down; heavenly standing is consumed by move (Rev 12:7–9).
pub struct ArchangelMichael;

impl ArchangelMichael {
    pub const fn cast_down(dragon: GreatRedDragon<HeavenlyRealm>) -> GreatRedDragon<EarthlyExile> {
        GreatRedDragon {
            heads: dragon.heads,
            horns: dragon.horns,
            serpent_origin: dragon.serpent_origin,
            _realm: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaintWitness {
    pub blood_of_the_lamb: bool,
    pub word_of_testimony: &'static str,
    pub loved_own_life: bool,
}

impl SaintWitness {
    pub fn overcome(
        &self,
        _dragon: &GreatRedDragon<EarthlyExile>,
    ) -> Result<&'static str, &'static str> {
        if self.blood_of_the_lamb && !self.word_of_testimony.is_empty() && !self.loved_own_life {
            Ok("Overcame by the blood of the Lamb and the word of their testimony")
        } else {
            Err("Human strength alone cannot overcome the dragon")
        }
    }
}

pub fn execute() -> bool {
    let mut woman = SunClothedWoman::appear();
    let child = woman.bear_male_child();
    let accuser = GreatRedDragon::rise_as_accuser();
    let accusation = accuser.accuse_brethren();
    let exiled = ArchangelMichael::cast_down(accuser);
    let sheltered = woman.flee_to_wilderness();
    let witness = SaintWitness {
        blood_of_the_lamb: true,
        word_of_testimony: "Jesus Christ is Lord",
        loved_own_life: false,
    };

    child.caught_up_to_throne
        && accusation.contains("day and night")
        && exiled.serpent_origin == ANCIENT_SERPENT_ORIGIN
        && exiled.has_short_time()
        && sheltered == WILDERNESS_DAYS
        && witness.overcome(&exiled).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn michael_casts_genesis_serpent_down_and_saints_overcome() {
        let accuser = GreatRedDragon::rise_as_accuser();
        assert_eq!((accuser.heads, accuser.horns), (7, 10));
        let exiled = ArchangelMichael::cast_down(accuser);
        assert_eq!(exiled.serpent_origin, "Genesis 3:1");
        assert!(exiled.has_short_time());

        let weak = SaintWitness {
            blood_of_the_lamb: false,
            word_of_testimony: "Pride",
            loved_own_life: true,
        };
        assert!(weak.overcome(&exiled).is_err());
        assert!(execute());
    }
}
