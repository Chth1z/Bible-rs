//! Genesis Chapter 20: Abimelech's Dream Guard and Restoration of Sarah.
//!
//! Models God's nocturnal dream intervention as a pre-mutation guard that
//! intercepts Abimelech before sin can occur, preserving Sarah untouched,
//! securing full restitution, and healing Abimelech's house through prayer.

use bible_core::Human;

pub const CHAPTER: u8 = 20;
pub const TITLE: &str = "Abimelech's Dream Guard and Sarah's Restoration";
pub const PATTERN: &str = "Pre-Mutation Divine Guard & Zero-Sin Restoration";
pub const SILVER_COVERING_PIECES: u32 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Custody {
    WithAbraham,
    InGerarPalace,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SarahProtection {
    pub custody: Custody,
    touched: bool,
}

impl SarahProtection {
    pub const fn taken_in_gerar() -> Self {
        Self {
            custody: Custody::InGerarPalace,
            touched: false,
        }
    }

    pub const fn is_unharmed(&self) -> bool {
        !self.touched
    }
}

/// Pre-mutation guard issued by God in a dream by night (Genesis 20:3, 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DreamGuard {
    divine_restraint: bool,
    pub warning: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WithheldFromSin {
    pub reason: &'static str,
}

impl DreamGuard {
    pub const fn warn_in_night_dream() -> Self {
        Self {
            divine_restraint: true,
            warning: "I also withheld thee from sinning against me: therefore suffered I thee not to touch her",
        }
    }

    /// Intercepts any attempt to touch Sarah BEFORE mutable state can change.
    pub fn guard_approach(
        &self,
        sarah: &mut SarahProtection,
        abimelech: &mut Human,
    ) -> Result<(), WithheldFromSin> {
        if self.divine_restraint {
            return Err(WithheldFromSin {
                reason: self.warning,
            });
        }
        sarah.touched = true;
        abimelech.commit_sin("Genesis 20:6", "Touched another man's wife");
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Restitution {
    pub silver_pieces: u32,
    pub flocks_and_servants_given: bool,
    pub free_settlement_in_land: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AbimelechHouse {
    pub womb_closed: bool,
    pub healed: bool,
}

/// Abimelech restores Sarah untouched with 1,000 silver pieces, and Abraham prays for healing.
pub fn restore_and_heal(
    sarah: &mut SarahProtection,
    house: &mut AbimelechHouse,
) -> Result<Restitution, &'static str> {
    if !sarah.is_unharmed() {
        return Err("Sarah was not kept untouched");
    }
    sarah.custody = Custody::WithAbraham;
    house.womb_closed = false;
    house.healed = true;
    Ok(Restitution {
        silver_pieces: SILVER_COVERING_PIECES,
        flocks_and_servants_given: true,
        free_settlement_in_land: true,
    })
}

pub fn execute() -> bool {
    let mut abimelech = Human::from_dust("Abimelech");
    let mut sarah = SarahProtection::taken_in_gerar();
    let blocked = DreamGuard::warn_in_night_dream()
        .guard_approach(&mut sarah, &mut abimelech)
        .is_err();
    let mut house = AbimelechHouse {
        womb_closed: true,
        healed: false,
    };
    let Ok(restitution) = restore_and_heal(&mut sarah, &mut house) else {
        return false;
    };

    blocked
        && !abimelech.is_sinful()
        && sarah.is_unharmed()
        && sarah.custody == Custody::WithAbraham
        && restitution.silver_pieces == SILVER_COVERING_PIECES
        && restitution.flocks_and_servants_given
        && restitution.free_settlement_in_land
        && !house.womb_closed
        && house.healed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dream_guard_prevents_sin_and_restores_sarah() {
        assert!(execute());
    }

    #[test]
    fn guard_keeps_abimelech_sin_count_at_zero() {
        let mut abimelech = Human::from_dust("Abimelech");
        let mut sarah = SarahProtection::taken_in_gerar();
        let err = DreamGuard::warn_in_night_dream()
            .guard_approach(&mut sarah, &mut abimelech)
            .unwrap_err();
        assert!(err.reason.contains("withheld"));
        assert_eq!(abimelech.sin_count(), 0);
        assert!(sarah.is_unharmed());
    }
}
