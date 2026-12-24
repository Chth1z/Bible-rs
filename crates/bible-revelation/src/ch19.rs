//! Revelation 19: The Hallelujah Chorus, Marriage Supper, and Rider on the White Horse.
//!
//! - Encodes the fourfold Hallelujah litany celebrating the reign of the Lord God omnipotent.
//! - Uses a typestate Bride (`Betrothed` -> `FineLinen`) to prepare for the Marriage Supper.
//! - Models `FaithfulAndTrue`, KING OF KINGS AND LORD OF LORDS, vanquishing the Beast and
//!   False Prophet by consuming both adversaries by value.

use core::marker::PhantomData;

pub const CHAPTER: u8 = 19;
pub const TITLE: &str = "Hallelujah Chorus, Marriage Supper, and Rider on the White Horse";
pub const PATTERN: &str =
    "Fourfold Hallelujah litany, typestate Bride linen, and FaithfulAndTrue conquest";

pub const HALLELUJAH_CHORUS: [&str; 4] = [
    "Alleluia; Salvation, and glory, and honour, and power, unto the Lord our God",
    "Alleluia; Her smoke rose up for ever and ever",
    "Amen; Alleluia",
    "Alleluia: for the Lord God omnipotent reigneth",
];

pub struct Betrothed;
pub struct FineLinen;

#[derive(Debug, PartialEq, Eq)]
pub struct Bride<State> {
    pub garment: &'static str,
    _state: PhantomData<State>,
}

impl Bride<Betrothed> {
    pub const fn await_bridegroom() -> Self {
        Self {
            garment: "Awaiting preparation",
            _state: PhantomData,
        }
    }

    pub const fn array_in_fine_linen(self) -> Bride<FineLinen> {
        Bride {
            garment: "Fine linen, clean and white: the righteousness of saints",
            _state: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarriageSupper {
    pub blessed_invitation: &'static str,
    pub bride_garment: &'static str,
}

impl Bride<FineLinen> {
    pub const fn enter_marriage_supper(self) -> MarriageSupper {
        MarriageSupper {
            blessed_invitation: "Blessed are they which are called unto the marriage supper of the Lamb",
            bride_garment: self.garment,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Beast {
    pub defied_heaven: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FalseProphet {
    pub wrought_deceptive_miracles: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LakeOfFireOutcome {
    pub victor_title: &'static str,
    pub adversaries_cast_alive: u8,
}

/// Rider on the White Horse: Faithful and True, The Word of God (Rev 19:11–16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulAndTrue {
    pub name: &'static str,
    pub word_title: &'static str,
    pub supreme_title: &'static str,
}

impl FaithfulAndTrue {
    pub const fn ride_forth() -> Self {
        Self {
            name: "Faithful and True",
            word_title: "The Word of God",
            supreme_title: "KING OF KINGS, AND LORD OF LORDS",
        }
    }

    /// Captures and casts both the Beast and False Prophet alive into the lake of fire (Rev 19:20).
    pub fn defeat_beast_and_prophet(
        &self,
        beast: Beast,
        prophet: FalseProphet,
    ) -> LakeOfFireOutcome {
        let count = u8::from(beast.defied_heaven) + u8::from(prophet.wrought_deceptive_miracles);
        LakeOfFireOutcome {
            victor_title: self.supreme_title,
            adversaries_cast_alive: count,
        }
    }
}

pub fn execute() -> bool {
    let supper = Bride::await_bridegroom()
        .array_in_fine_linen()
        .enter_marriage_supper();
    let rider = FaithfulAndTrue::ride_forth();
    let outcome = rider.defeat_beast_and_prophet(
        Beast {
            defied_heaven: true,
        },
        FalseProphet {
            wrought_deceptive_miracles: true,
        },
    );

    HALLELUJAH_CHORUS[3].contains("omnipotent reigneth")
        && supper.bride_garment.contains("righteousness of saints")
        && rider.name == "Faithful and True"
        && rider.supreme_title == "KING OF KINGS, AND LORD OF LORDS"
        && outcome.adversaries_cast_alive == 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marriage_supper_and_white_horse_conquest() {
        let supper = Bride::await_bridegroom()
            .array_in_fine_linen()
            .enter_marriage_supper();
        assert!(supper.blessed_invitation.contains("marriage supper"));

        let rider = FaithfulAndTrue::ride_forth();
        let verdict = rider.defeat_beast_and_prophet(
            Beast {
                defied_heaven: true,
            },
            FalseProphet {
                wrought_deceptive_miracles: true,
            },
        );
        assert_eq!(verdict.victor_title, "KING OF KINGS, AND LORD OF LORDS");
        assert_eq!(verdict.adversaries_cast_alive, 2);
        assert!(execute());
    }
}
