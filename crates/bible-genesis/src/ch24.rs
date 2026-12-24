//! Genesis Chapter 24: Rebekah at the Well — A Bride for Isaac.
//!
//! Models the eldest servant's prayed sign as a strict predicate closure
//! matching kinship, offering water to the servant, and voluntarily watering
//! all ten camels, followed by Rebekah's free consent and betrothal to Isaac.

pub const CHAPTER: u8 = 24;
pub const TITLE: &str = "Rebekah at the Well — A Bride for Isaac";
pub const PATTERN: &str = "Strict Well-Sign Predicate Matching & Consensual Betrothal";
pub const CAMEL_CARAVAN_COUNT: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lineage {
    Canaanite,
    NahorKindred,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WellCandidate {
    pub name: &'static str,
    pub lineage: Lineage,
    pub gives_drink_to_servant: bool,
    pub camels_watered: usize,
    pub willing_to_go: bool,
}

impl WellCandidate {
    pub const fn new(
        name: &'static str,
        lineage: Lineage,
        gives_drink_to_servant: bool,
        camels_watered: usize,
        willing_to_go: bool,
    ) -> Self {
        Self {
            name,
            lineage,
            gives_drink_to_servant,
            camels_watered,
            willing_to_go,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BetrothalGifts {
    pub golden_earring_half_shekel: bool,
    pub two_bracelets_ten_shekels: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Betrothal {
    pub groom: &'static str,
    pub bride: &'static str,
    pub gifts: BetrothalGifts,
    pub isaac_comforted: bool,
}

/// Evaluates the servant's prayed sign against candidates arriving at the well (Genesis 24:14).
pub fn find_appointed_bride<F>(
    candidates: &[WellCandidate],
    sign_predicate: F,
) -> Option<&WellCandidate>
where
    F: Fn(&WellCandidate) -> bool,
{
    candidates
        .iter()
        .find(|candidate| sign_predicate(candidate))
}

/// Strict predicate prayed by Abraham's eldest servant at the well of Nahor's city.
pub fn servant_prayer_predicate(candidate: &WellCandidate) -> bool {
    candidate.lineage == Lineage::NahorKindred
        && candidate.gives_drink_to_servant
        && candidate.camels_watered >= CAMEL_CARAVAN_COUNT
}

/// Completes the betrothal only after Rebekah freely consents ("I will go", Genesis 24:58).
pub fn seal_betrothal(candidate: &WellCandidate) -> Result<Betrothal, &'static str> {
    if !servant_prayer_predicate(candidate) {
        return Err("Candidate did not fulfill the prayed sign at the well");
    }
    if !candidate.willing_to_go {
        return Err("Servant is released from oath if the woman is not willing to follow");
    }
    Ok(Betrothal {
        groom: "Isaac",
        bride: candidate.name,
        gifts: BetrothalGifts {
            golden_earring_half_shekel: true,
            two_bracelets_ten_shekels: true,
        },
        isaac_comforted: true,
    })
}

pub fn execute() -> bool {
    let visitors = [
        WellCandidate::new("Local Maiden", Lineage::Canaanite, true, 10, true),
        WellCandidate::new(
            "Kinswoman Without Camel Offer",
            Lineage::NahorKindred,
            true,
            0,
            true,
        ),
        WellCandidate::new(
            "Rebekah",
            Lineage::NahorKindred,
            true,
            CAMEL_CARAVAN_COUNT,
            true,
        ),
    ];
    let Some(matched) = find_appointed_bride(&visitors, servant_prayer_predicate) else {
        return false;
    };
    let Ok(betrothal) = seal_betrothal(matched) else {
        return false;
    };

    matched.name == "Rebekah"
        && betrothal.groom == "Isaac"
        && betrothal.bride == "Rebekah"
        && betrothal.gifts.golden_earring_half_shekel
        && betrothal.gifts.two_bracelets_ten_shekels
        && betrothal.isaac_comforted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebekah_uniquely_matches_well_sign_and_betroths_isaac() {
        assert!(execute());
    }

    #[test]
    fn unwilling_candidate_releases_servant_from_oath() {
        let hesitant = WellCandidate::new("Kinswoman", Lineage::NahorKindred, true, 10, false);
        assert!(seal_betrothal(&hesitant).is_err());
    }
}
