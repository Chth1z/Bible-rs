//! # Genesis Chapter 27 — The Stolen Paternal Blessing
//!
//! Aging Isaac perceives the sensory paradox: *"The voice is Jacob's voice, but the
//! hands are the hands of Esau."* Once spoken, the patriarchal [`Blessing`] is moved
//! out irrevocably (neither `Copy` nor `Clone`) and bears an immutable `'static` decree
//! that cannot be recalled even when Esau pleads with tears.

pub const CHAPTER: u8 = 27;
pub const TITLE: &str = "The Stolen Paternal Blessing";
pub const PATTERN: &str =
    "Move-only non-Copy Blessing (Option::take) & immutable &'static spoken decree";

pub const FIRSTBORN_DECREE: &str =
    "God give thee of the dew of heaven, and the fatness of the earth";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    Jacob,
    Esau,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hands {
    Smooth,
    Hairy,
}

/// A son approaching blind Isaac with savory meat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Supplicant {
    pub true_identity: &'static str,
    pub voice: Voice,
    pub hands: Hands,
    pub brings_savory_meat: bool,
}

/// An irrevocable spoken blessing: intentionally NOT `Copy` and NOT `Clone`.
#[derive(Debug, PartialEq, Eq)]
pub struct Blessing {
    recipient: &'static str,
    decree: &'static str,
}

impl Blessing {
    pub const fn recipient(&self) -> &'static str {
        self.recipient
    }
    pub const fn decree(&self) -> &'static str {
        self.decree
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlessingError {
    MissingSavoryMeat,
    HandsDidNotMatchEsau,
    AlreadyBestowed { held_by: &'static str },
}

/// Isaac in old age holding a single firstborn blessing inside an `Option`.
#[derive(Debug)]
pub struct AgingIsaac {
    firstborn_blessing: Option<&'static str>,
    blessed_son: Option<&'static str>,
}

impl AgingIsaac {
    pub const fn dim_of_sight() -> Self {
        Self {
            firstborn_blessing: Some(FIRSTBORN_DECREE),
            blessed_son: None,
        }
    }

    /// Genesis 27:22 — Discern the contradiction between voice and tactile hands.
    pub const fn has_sensory_mismatch(supplicant: &Supplicant) -> bool {
        matches!(supplicant.voice, Voice::Jacob) && matches!(supplicant.hands, Hands::Hairy)
    }

    /// Pronounce the singular firstborn blessing, moving the `Option` payload once forever.
    pub fn pronounce_blessing(&mut self, s: &Supplicant) -> Result<Blessing, BlessingError> {
        if let Some(held_by) = self.blessed_son {
            return Err(BlessingError::AlreadyBestowed { held_by });
        }
        if !s.brings_savory_meat {
            return Err(BlessingError::MissingSavoryMeat);
        }
        if !matches!(s.hands, Hands::Hairy) {
            return Err(BlessingError::HandsDidNotMatchEsau);
        }
        let decree = self
            .firstborn_blessing
            .take()
            .ok_or(BlessingError::AlreadyBestowed { held_by: "Unknown" })?;
        self.blessed_son = Some(s.true_identity);
        Ok(Blessing {
            recipient: s.true_identity,
            decree,
        })
    }

    /// Genesis 27:33 — "I have blessed him; yea, and he shall be blessed."
    pub const fn irrevocable_heir(&self) -> Option<&'static str> {
        self.blessed_son
    }
}

pub fn execute() -> bool {
    let jacob = Supplicant {
        true_identity: "Jacob",
        voice: Voice::Jacob,
        hands: Hands::Hairy,
        brings_savory_meat: true,
    };
    let esau = Supplicant {
        true_identity: "Esau",
        voice: Voice::Esau,
        hands: Hands::Hairy,
        brings_savory_meat: true,
    };
    let mut isaac = AgingIsaac::dim_of_sight();
    let mismatch = AgingIsaac::has_sensory_mismatch(&jacob);
    let Ok(blessing) = isaac.pronounce_blessing(&jacob) else {
        return false;
    };
    let esau_plea = isaac.pronounce_blessing(&esau);

    mismatch
        && blessing.recipient() == "Jacob"
        && blessing.decree() == FIRSTBORN_DECREE
        && esau_plea == Err(BlessingError::AlreadyBestowed { held_by: "Jacob" })
        && isaac.irrevocable_heir() == Some("Jacob")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blessing_is_irrevocable_once_spoken() {
        assert_eq!(CHAPTER, 27);
        assert!(execute());
        let mut isaac = AgingIsaac::dim_of_sight();
        let smooth_jacob = Supplicant {
            true_identity: "Jacob",
            voice: Voice::Jacob,
            hands: Hands::Smooth,
            brings_savory_meat: true,
        };
        assert_eq!(
            isaac.pronounce_blessing(&smooth_jacob),
            Err(BlessingError::HandsDidNotMatchEsau)
        );
    }
}
