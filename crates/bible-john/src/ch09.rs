//! # John Chapter 9 — Sign #6: The Man Born Blind & Spiritual Sight Inverted
//!
//! Models Sign #6 through the `BlindFromBirth -> AnointedWithClay -> Sighted` typestate
//! at the Pool of Siloam, and the ironic inversion between physical sight and spiritual blindness.

use core::marker::PhantomData;

pub const CHAPTER: u8 = 9;
pub const TITLE: &str = "The Man Born Blind & Spiritual Blindness Inverted";
pub const PATTERN: &str =
    "Sign #6 Typestate BlindFromBirth -> Sighted & Ironic Sight/Blindness Inversion";

/// John 9:1–7, 25 — Typestate markers from congenital blindness to Siloam restoration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlindFromBirth;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnointedWithClay;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sighted;

#[derive(Debug, PartialEq, Eq)]
pub struct SiloamMan<State> {
    pub testimony: &'static str,
    _state: PhantomData<State>,
}

impl SiloamMan<BlindFromBirth> {
    pub const fn born_blind() -> Self {
        Self {
            testimony: "Born blind that the works of God should be made manifest",
            _state: PhantomData,
        }
    }

    pub const fn can_see(&self) -> bool {
        false
    }

    pub const fn anoint_with_clay(self) -> SiloamMan<AnointedWithClay> {
        SiloamMan {
            testimony: "He made clay, and anointed mine eyes",
            _state: PhantomData,
        }
    }
}

impl SiloamMan<AnointedWithClay> {
    /// John 9:7 — "Go, wash in the pool of Siloam (which is by interpretation, Sent)."
    pub const fn wash_in_siloam(self) -> SiloamMan<Sighted> {
        SiloamMan {
            testimony: "One thing I know, that, whereas I was blind, now I see.",
            _state: PhantomData,
        }
    }
}

impl SiloamMan<Sighted> {
    pub const fn can_see(&self) -> bool {
        true
    }

    pub const fn worship_son_of_god(&self) -> &'static str {
        "Lord, I believe."
    }
}

/// John 9:39–41 — Those who admit blindness receive sight; those claiming "We see" remain in sin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeartVision {
    pub physically_sighted: bool,
    pub claims_self_sight: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritualState {
    GivenSight,
    SinRemaineth,
}

impl HeartVision {
    pub const fn judge_inversion(&self) -> SpiritualState {
        if self.claims_self_sight {
            SpiritualState::SinRemaineth
        } else {
            SpiritualState::GivenSight
        }
    }
}

pub fn execute() -> bool {
    let blind = SiloamMan::born_blind();
    let initially_blind = !blind.can_see();
    let sighted = blind.anoint_with_clay().wash_in_siloam();

    let beggar = HeartVision {
        physically_sighted: false,
        claims_self_sight: false,
    };
    let pharisee = HeartVision {
        physically_sighted: true,
        claims_self_sight: true,
    };

    initially_blind
        && sighted.can_see()
        && sighted.testimony.contains("now I see")
        && sighted.worship_son_of_god() == "Lord, I believe."
        && beggar.judge_inversion() == SpiritualState::GivenSight
        && pharisee.judge_inversion() == SpiritualState::SinRemaineth
        && pharisee.physically_sighted
        && !beggar.physically_sighted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siloam_typestate_and_ironic_inversion_hold() {
        assert!(execute());
        let healed = SiloamMan::born_blind().anoint_with_clay().wash_in_siloam();
        assert!(healed.can_see());
        assert_eq!(healed.worship_son_of_god(), "Lord, I believe.");
        let proud = HeartVision {
            physically_sighted: true,
            claims_self_sight: true,
        };
        assert_eq!(proud.judge_inversion(), SpiritualState::SinRemaineth);
    }
}
