//! Genesis Chapter 9 — The Noahic Covenant and the Rainbow.
//!
//! Models the post-flood sanctity of human life rooted in the image of God, dietary
//! prohibition against lifeblood, the everlasting [`Covenant<RainbowPromise>`], and Noah's
//! prophetic words over Shem, Japheth, and Canaan.

use bible_core::{Covenant, Human, RainbowPromise};

pub const CHAPTER: u8 = 9;
pub const TITLE: &str = "The Noahic Covenant and the Rainbow";
pub const PATTERN: &str = "Covenant<RainbowPromise> sign + Sanctity of blood & Imago Dei law";

/// Genesis 9:3–4 — Dietary grant expanded to living creatures, strictly excluding lifeblood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DietaryPortion {
    GreenHerb,
    FleshWithoutBlood,
    FleshWithLifeblood,
}

/// Evaluates whether a portion is lawful under the Noahic charter (Genesis 9:3–4).
pub const fn evaluate_diet(portion: DietaryPortion) -> Result<&'static str, &'static str> {
    match portion {
        DietaryPortion::GreenHerb => Ok("Given from the beginning"),
        DietaryPortion::FleshWithoutBlood => {
            Ok("Every moving thing that liveth shall be meat for you")
        }
        DietaryPortion::FleshWithLifeblood => {
            Err("Flesh with the life thereof, which is the blood thereof, shall ye not eat")
        }
    }
}

/// Genesis 9:5–6 — Judicial mandate protecting every human life made in the image of God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SanctityVerdict {
    pub victim_name: &'static str,
    pub grounded_in_imago_dei: bool,
    pub blood_required: bool,
}

pub const fn judge_bloodshed(victim: &Human) -> SanctityVerdict {
    SanctityVerdict {
        victim_name: victim.name,
        grounded_in_imago_dei: true,
        blood_required: true,
    }
}

/// Genesis 9:12–17 — The everlasting covenant sealed with the rainbow in the cloud.
pub const fn establish_rainbow_covenant() -> Covenant<RainbowPromise> {
    Covenant::<RainbowPromise>::establish("Genesis 9:13", "Bow in the cloud")
}

/// Complete Noahic covenant token guaranteeing no future global flood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoahicCharter {
    pub covenant: Covenant<RainbowPromise>,
    pub covers_all_flesh: bool,
    pub never_again_global_flood: bool,
}

impl NoahicCharter {
    pub const fn seal() -> Self {
        Self {
            covenant: establish_rainbow_covenant(),
            covers_all_flesh: true,
            never_again_global_flood: true,
        }
    }
}

/// Genesis 9:25–27 — Noah's prophetic oracle concerning his descendants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoahOracle {
    BlessedBeLordGodOfShem,
    GodShallEnlargeJapheth,
    ServantOfServantsCanaan,
}

pub const fn oracle_for_son(son: &str) -> Option<NoahOracle> {
    match son.as_bytes() {
        b"Shem" => Some(NoahOracle::BlessedBeLordGodOfShem),
        b"Japheth" => Some(NoahOracle::GodShallEnlargeJapheth),
        b"Canaan" => Some(NoahOracle::ServantOfServantsCanaan),
        _ => None,
    }
}

/// Verifies the rainbow covenant, dietary blood boundary, sanctity of life, and Noah's oracles.
pub fn execute() -> bool {
    let charter = NoahicCharter::seal();
    let human = Human::from_dust("ImageBearer");
    let sanctity = judge_bloodshed(&human);

    charter.covenant.reference == "Genesis 9:13"
        && charter.covenant.sign == "Bow in the cloud"
        && charter.covers_all_flesh
        && charter.never_again_global_flood
        && evaluate_diet(DietaryPortion::GreenHerb).is_ok()
        && evaluate_diet(DietaryPortion::FleshWithoutBlood).is_ok()
        && evaluate_diet(DietaryPortion::FleshWithLifeblood).is_err()
        && sanctity.grounded_in_imago_dei
        && sanctity.blood_required
        && oracle_for_son("Shem") == Some(NoahOracle::BlessedBeLordGodOfShem)
        && oracle_for_son("Japheth") == Some(NoahOracle::GodShallEnlargeJapheth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rainbow_covenant_and_sanctity_of_life() {
        assert_eq!(CHAPTER, 9);
        assert!(execute());

        let cov = establish_rainbow_covenant();
        assert_eq!(cov.reference, "Genesis 9:13");
        assert_eq!(cov.sign, "Bow in the cloud");
        assert_eq!(
            oracle_for_son("Canaan"),
            Some(NoahOracle::ServantOfServantsCanaan)
        );
        assert_eq!(oracle_for_son("Unknown"), None);
    }
}
