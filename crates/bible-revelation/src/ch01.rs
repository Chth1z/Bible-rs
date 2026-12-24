//! Revelation Chapter 1 — Vision of the Son of Man on Patmos.
//!
//! Exiled on Patmos, John beholds one like unto the Son of Man walking amidst seven
//! golden candlesticks, holding seven stars in his right hand, proclaiming himself
//! Alpha and Omega and keeper of the keys of hell and death.

use bible_core::DIVINE_ESSENCE;

pub const CHAPTER: u8 = 1;
pub const TITLE: &str = "Vision of the Son of Man on Patmos";
pub const PATTERN: &str =
    "Const-generic 7 candlesticks & 7 stars / Alpha-Omega eternity / KeysOfDeathAndHades";

/// The seven churches of Asia addressed by the Revelation (Rev 1:11).
pub const SEVEN_CHURCHES: [&str; 7] = [
    "Ephesus",
    "Smyrna",
    "Pergamos",
    "Thyatira",
    "Sardis",
    "Philadelphia",
    "Laodicea",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldenCandlestick {
    pub church: &'static str,
    pub burning: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Star {
    pub angel_of: &'static str,
}

/// Sovereign authority over both death and hades (Rev 1:18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeysOfDeathAndHades {
    death_authority: bool,
    hades_authority: bool,
}

impl KeysOfDeathAndHades {
    pub const fn sovereign() -> Self {
        Self {
            death_authority: true,
            hades_authority: true,
        }
    }

    pub const fn holds_death(&self) -> bool {
        self.death_authority
    }

    pub const fn holds_hades(&self) -> bool {
        self.hades_authority
    }

    pub const fn proclaim_victory(&self) -> &'static str {
        "I am he that liveth, and was dead; and, behold, I am alive for evermore"
    }
}

/// The Patmos vision parameterized by the exact canonical count of candlesticks and stars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SonOfManVision<const N: usize> {
    pub island: &'static str,
    pub alpha_omega: &'static str,
    pub candlesticks: [GoldenCandlestick; N],
    pub right_hand_stars: [Star; N],
    pub sharp_two_edged_sword: &'static str,
    pub keys: KeysOfDeathAndHades,
    pub alive_forevermore: bool,
}

impl SonOfManVision<7> {
    pub fn on_patmos() -> Self {
        let candlesticks = core::array::from_fn(|i| GoldenCandlestick {
            church: SEVEN_CHURCHES[i],
            burning: true,
        });
        let right_hand_stars = core::array::from_fn(|i| Star {
            angel_of: SEVEN_CHURCHES[i],
        });

        Self {
            island: "Patmos",
            alpha_omega: "I am Alpha and Omega, the beginning and the ending",
            candlesticks,
            right_hand_stars,
            sharp_two_edged_sword: "Word proceeding out of his mouth",
            keys: KeysOfDeathAndHades::sovereign(),
            alive_forevermore: true,
        }
    }
}

impl<const N: usize> SonOfManVision<N> {
    pub const fn church_count(&self) -> usize {
        N
    }

    pub fn all_candlesticks_burning(&self) -> bool {
        self.candlesticks.iter().all(|lamp| lamp.burning)
    }

    pub fn stars_match_churches(&self) -> bool {
        self.candlesticks
            .iter()
            .zip(self.right_hand_stars.iter())
            .all(|(lamp, star)| lamp.church == star.angel_of)
    }

    pub const fn eternal_identity(&self) -> (&'static str, &'static str) {
        (self.alpha_omega, DIVINE_ESSENCE.name)
    }
}

pub fn execute() -> bool {
    let vision = SonOfManVision::on_patmos();
    let (alpha_omega, essence) = vision.eternal_identity();

    vision.island == "Patmos"
        && vision.church_count() == 7
        && vision.all_candlesticks_burning()
        && vision.stars_match_churches()
        && alpha_omega.contains("Alpha and Omega")
        && essence == "I AM THAT I AM"
        && vision.keys.holds_death()
        && vision.keys.holds_hades()
        && vision.alive_forevermore
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patmos_vision_holds_seven_stars_and_keys() {
        assert!(execute());
        let vision = SonOfManVision::on_patmos();
        assert_eq!(vision.candlesticks[0].church, "Ephesus");
        assert_eq!(vision.right_hand_stars[6].angel_of, "Laodicea");
        assert!(
            vision
                .keys
                .proclaim_victory()
                .contains("alive for evermore")
        );
    }
}
