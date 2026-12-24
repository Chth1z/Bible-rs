//! Revelation 13: The Two Beasts and the Mark of the Beast Commerce Gate (666).
//!
//! - Models the Beast out of the Sea (7 heads, 10 horns) and the Beast out of the Earth.
//! - Implements the `666` commerce gate (`buy_or_sell`) returning `Err` to non-compliant saints.
//! - Demonstrates faithful endurance refusing the mark even when commerce is denied (Rev 13:10).

pub const CHAPTER: u8 = 13;
pub const TITLE: &str = "The Two Beasts and the Mark of the Beast (666)";
pub const PATTERN: &str =
    "Mark-gated commerce Result<(), CommerceError>, beast regime modeling, and faithful refusal";

pub const NUMBER_OF_THE_BEAST: u16 = 666;
pub const AUTHORITY_MONTHS: u8 = 42;

/// First beast rising out of the sea with 7 heads, 10 horns, and 10 crowns (Rev 13:1–5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaBeast {
    pub heads: u8,
    pub horns: u8,
    pub crowns: u8,
    pub mortal_wound_healed: bool,
    pub authority_months: u8,
}

impl SeaBeast {
    pub const fn rise() -> Self {
        Self {
            heads: 7,
            horns: 10,
            crowns: 10,
            mortal_wound_healed: true,
            authority_months: AUTHORITY_MONTHS,
        }
    }
}

/// Second beast rising out of the earth: two lamb-like horns, dragon voice, enforcing `666`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarthBeast {
    pub lamb_like_horns: u8,
    pub voice: &'static str,
    pub enforced_number: u16,
}

impl EarthBeast {
    pub const fn rise() -> Self {
        Self {
            lamb_like_horns: 2,
            voice: "Spake as a dragon",
            enforced_number: NUMBER_OF_THE_BEAST,
        }
    }

    pub const fn commerce_gate(&self) -> BeastMarketplace {
        BeastMarketplace {
            required_mark: self.enforced_number,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommerceCredential {
    BeastMark(u16),
    LambsBookOfLife,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommerceError {
    RefusedMarkOfBeast,
    CounterfeitNumber(u16),
}

/// Economic checkpoint denying buying or selling to all who refuse the mark `666` (Rev 13:17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeastMarketplace {
    pub required_mark: u16,
}

impl BeastMarketplace {
    pub fn buy_or_sell(&self, cred: CommerceCredential) -> Result<&'static str, CommerceError> {
        match cred {
            CommerceCredential::BeastMark(n) if n == self.required_mark => {
                Ok("Transaction allowed under beast authority")
            }
            CommerceCredential::BeastMark(other) => Err(CommerceError::CounterfeitNumber(other)),
            CommerceCredential::LambsBookOfLife => Err(CommerceError::RefusedMarkOfBeast),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaintEndurance {
    pub saint_name: &'static str,
    pub refused_mark: bool,
    pub market_result: Result<&'static str, CommerceError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulSaint {
    pub name: &'static str,
    pub written_in_lambs_book: bool,
}

impl FaithfulSaint {
    pub fn stand_before_gate(&self, market: &BeastMarketplace) -> SaintEndurance {
        let market_result = market.buy_or_sell(CommerceCredential::LambsBookOfLife);
        SaintEndurance {
            saint_name: self.name,
            refused_mark: self.written_in_lambs_book && market_result.is_err(),
            market_result,
        }
    }
}

pub fn execute() -> bool {
    let sea = SeaBeast::rise();
    let earth = EarthBeast::rise();
    let market = earth.commerce_gate();
    let saint = FaithfulSaint {
        name: "Faithful Remnant",
        written_in_lambs_book: true,
    };
    let endurance = saint.stand_before_gate(&market);

    sea.heads == 7
        && sea.horns == 10
        && sea.mortal_wound_healed
        && earth.enforced_number == NUMBER_OF_THE_BEAST
        && market
            .buy_or_sell(CommerceCredential::BeastMark(NUMBER_OF_THE_BEAST))
            .is_ok()
        && endurance.refused_mark
        && endurance.market_result == Err(CommerceError::RefusedMarkOfBeast)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commerce_gate_rejects_saints_who_refuse_666() {
        let market = EarthBeast::rise().commerce_gate();
        assert_eq!(
            market.buy_or_sell(CommerceCredential::LambsBookOfLife),
            Err(CommerceError::RefusedMarkOfBeast)
        );
        assert_eq!(
            market.buy_or_sell(CommerceCredential::BeastMark(616)),
            Err(CommerceError::CounterfeitNumber(616))
        );
        assert!(
            market
                .buy_or_sell(CommerceCredential::BeastMark(666))
                .is_ok()
        );

        let saint = FaithfulSaint {
            name: "Antipas",
            written_in_lambs_book: true,
        };
        let verdict = saint.stand_before_gate(&market);
        assert_eq!(verdict.saint_name, "Antipas");
        assert!(verdict.refused_mark);
        assert!(execute());
    }
}
