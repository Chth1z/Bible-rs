//! Genesis Chapter 19: Deliverance of Lot and the Destruction of Sodom.
//!
//! Models angelic rescue, the irreversible consuming transition between
//! `Escaped` and `SaltPillar`, and the type-enforced invariant that judgment
//! cannot fall on Sodom until Lot has safely entered Zoar (Genesis 19:22).

pub const CHAPTER: u8 = 19;
pub const TITLE: &str = "Deliverance of Lot and the Pillar of Salt";
pub const PATTERN: &str = "Irreversible Consuming Typestate (Escaped vs SaltPillar)";

#[derive(Debug, PartialEq, Eq)]
pub struct FleeingPerson {
    pub name: &'static str,
    led_by_angels: bool,
}

/// Terminal safe state: reached Zoar without looking back.
#[derive(Debug, PartialEq, Eq)]
pub struct Escaped {
    pub name: &'static str,
    pub refuge: &'static str,
}

/// Irreversible terminal state: Genesis 19:26 ("she became a pillar of salt").
/// Intentionally defines no transition back to `FleeingPerson` or `Escaped`.
#[derive(Debug, PartialEq, Eq)]
pub struct SaltPillar {
    pub former_name: &'static str,
}

impl FleeingPerson {
    pub const fn seize_by_hand(name: &'static str) -> Self {
        Self {
            name,
            led_by_angels: true,
        }
    }

    pub const fn is_angel_led(&self) -> bool {
        self.led_by_angels
    }

    /// Obeys the angelic command ("look not behind thee") and arrives in Zoar.
    pub const fn enter_zoar(self) -> Escaped {
        Escaped {
            name: self.name,
            refuge: "Zoar",
        }
    }

    /// Disobeys by looking back from behind Lot, irreversibly becoming a pillar of salt.
    pub const fn look_back(self) -> SaltPillar {
        SaltPillar {
            former_name: self.name,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CitiesOfThePlain {
    pub sodom_standing: bool,
    pub gomorrah_standing: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OverthrownPlain {
    pub smoke_like_furnace: bool,
    pub spared_refuge: &'static str,
}

impl CitiesOfThePlain {
    pub const fn at_dawn() -> Self {
        Self {
            sodom_standing: true,
            gomorrah_standing: true,
        }
    }

    /// Genesis 19:22-24: Requires proof (`&Escaped`) that Lot is safely inside Zoar
    /// before brimstone and fire can fall from heaven.
    pub fn rain_brimstone_and_fire(
        self,
        lot_in_zoar: &Escaped,
    ) -> Result<OverthrownPlain, &'static str> {
        if !(self.sodom_standing && self.gomorrah_standing) {
            return Err("Cities were already overthrown");
        }
        if lot_in_zoar.refuge != "Zoar" {
            return Err("Judgment withheld until Lot arrives in Zoar");
        }
        Ok(OverthrownPlain {
            smoke_like_furnace: true,
            spared_refuge: lot_in_zoar.refuge,
        })
    }
}

pub fn execute() -> bool {
    let lot = FleeingPerson::seize_by_hand("Lot");
    let wife = FleeingPerson::seize_by_hand("Lot's Wife");
    let elder = FleeingPerson::seize_by_hand("Elder Daughter");
    let younger = FleeingPerson::seize_by_hand("Younger Daughter");

    let all_led =
        lot.is_angel_led() && wife.is_angel_led() && elder.is_angel_led() && younger.is_angel_led();
    let (lot_safe, d1_safe, d2_safe) = (lot.enter_zoar(), elder.enter_zoar(), younger.enter_zoar());
    let pillar = wife.look_back();

    let Ok(overthrown) = CitiesOfThePlain::at_dawn().rain_brimstone_and_fire(&lot_safe) else {
        return false;
    };

    all_led
        && lot_safe.refuge == "Zoar"
        && d1_safe.refuge == "Zoar"
        && d2_safe.refuge == "Zoar"
        && pillar.former_name == "Lot's Wife"
        && overthrown.smoke_like_furnace
        && overthrown.spared_refuge == "Zoar"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rescue_judgment_and_salt_pillar_invariants_hold() {
        assert!(execute());
    }

    #[test]
    fn judgment_requires_zoar_refuge() {
        let wrong_refuge = Escaped {
            name: "Lot",
            refuge: "Plain",
        };
        assert!(
            CitiesOfThePlain::at_dawn()
                .rain_brimstone_and_fire(&wrong_refuge)
                .is_err()
        );
    }
}
