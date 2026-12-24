//! Revelation Chapter 7 — The 144,000 Sealed and the Uncountable Multitude.
//!
//! Four angels restrain the winds until 12,000 from each of twelve tribes (`144_000`)
//! are sealed on their foreheads, followed by an uncountable multitude from every nation
//! arrayed in white robes washed in the blood of the Lamb.

pub const CHAPTER: u8 = 7;
pub const TITLE: &str = "The 144,000 Sealed and the Great Multitude";
pub const PATTERN: &str =
    "12x12,000 tribal sealing tally / Uncountable Cardinality enum / White-robe cleansing";

pub const SEALED_PER_TRIBE: u32 = 12_000;
pub const TOTAL_SEALED: u32 = 144_000;

/// The twelve sealed tribes enumerated in Revelation 7:5–8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealedTribe {
    Judah,
    Reuben,
    Gad,
    Asher,
    Naphtali,
    Manasseh,
    Simeon,
    Levi,
    Issachar,
    Zebulun,
    Joseph,
    Benjamin,
}

pub const TWELVE_TRIBES: [SealedTribe; 12] = [
    SealedTribe::Judah,
    SealedTribe::Reuben,
    SealedTribe::Gad,
    SealedTribe::Asher,
    SealedTribe::Naphtali,
    SealedTribe::Manasseh,
    SealedTribe::Simeon,
    SealedTribe::Levi,
    SealedTribe::Issachar,
    SealedTribe::Zebulun,
    SealedTribe::Joseph,
    SealedTribe::Benjamin,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribeSeal {
    pub tribe: SealedTribe,
    pub count: u32,
}

/// Restrains the four winds of the earth until the sealing completes (Rev 7:1–3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FourWindsRestraint {
    pub winds_held: bool,
    pub sealing_complete: bool,
}

impl FourWindsRestraint {
    pub const fn hold_earth_and_sea() -> Self {
        Self {
            winds_held: true,
            sealing_complete: false,
        }
    }

    pub fn seal_twelve_tribes(&mut self) -> [TribeSeal; 12] {
        self.sealing_complete = true;
        TWELVE_TRIBES.map(|tribe| TribeSeal {
            tribe,
            count: SEALED_PER_TRIBE,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality {
    Exact(u32),
    Uncountable,
}

/// The great multitude from all nations, kindreds, people, and tongues (Rev 7:9–17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreatMultitude {
    pub size: Cardinality,
    pub origin: &'static str,
    pub white_robes_washed_in_lamb_blood: bool,
    pub palms_in_hands: bool,
    pub hunger_or_thirst: bool,
    pub tears_wiped_away: bool,
}

impl GreatMultitude {
    pub const fn before_the_throne() -> Self {
        Self {
            size: Cardinality::Uncountable,
            origin: "All nations, kindreds, people, and tongues",
            white_robes_washed_in_lamb_blood: true,
            palms_in_hands: true,
            hunger_or_thirst: false,
            tears_wiped_away: true,
        }
    }

    pub const fn anthem(&self) -> &'static str {
        "Salvation to our God which sitteth upon the throne, and unto the Lamb"
    }
}

pub fn execute() -> bool {
    let mut restraint = FourWindsRestraint::hold_earth_and_sea();
    let sealed_tribes = restraint.seal_twelve_tribes();
    let sealed_sum: u32 = sealed_tribes.iter().map(|entry| entry.count).sum();
    let multitude = GreatMultitude::before_the_throne();

    restraint.winds_held
        && restraint.sealing_complete
        && sealed_sum == TOTAL_SEALED
        && multitude.size == Cardinality::Uncountable
        && multitude.white_robes_washed_in_lamb_blood
        && multitude.palms_in_hands
        && !multitude.hunger_or_thirst
        && multitude.tears_wiped_away
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_tribes_sum_to_144000_and_multitude_is_uncountable() {
        assert!(execute());
        let mut r = FourWindsRestraint::hold_earth_and_sea();
        let seals = r.seal_twelve_tribes();
        assert_eq!(seals[0].tribe, SealedTribe::Judah);
        assert_eq!(seals[11].tribe, SealedTribe::Benjamin);
        let total: u32 = seals.iter().map(|s| s.count).sum();
        assert_eq!(Cardinality::Exact(total), Cardinality::Exact(144_000));
        assert!(
            GreatMultitude::before_the_throne()
                .anthem()
                .contains("Salvation")
        );
    }
}
