//! # John Chapter 7 — Feast of Tabernacles: Rivers of Living Water & Division
//!
//! Models Christ's call on the last great day of the Feast of Tabernacles
//! ("If any man thirst, let him come unto me, and drink"), the Spirit's rivers of living water,
//! and the sharp division among the crowd and temple officers.

pub const CHAPTER: u8 = 7;
pub const TITLE: &str = "Feast of Tabernacles, Rivers of Living Water & Division";
pub const PATTERN: &str =
    "Thirsty -> Spirit-Filled Rivers of Living Water & Crowd Verdict Division";

pub const GREAT_DAY_PROCLAMATION: &str = "If any man thirst, let him come unto me, and drink.";

/// John 7:37–39 — Believing in Christ transforms a thirsty soul into a spring of living rivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThirstySoul {
    pub name: &'static str,
    pub thirsty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiversOfLivingWater {
    pub believer: &'static str,
    pub spirit_indwelling: bool,
}

impl ThirstySoul {
    pub const fn at_tabernacles(name: &'static str) -> Self {
        Self {
            name,
            thirsty: true,
        }
    }

    pub const fn come_and_drink(
        self,
        believes_as_scripture_said: bool,
    ) -> Option<RiversOfLivingWater> {
        if self.thirsty && believes_as_scripture_said {
            Some(RiversOfLivingWater {
                believer: self.name,
                spirit_indwelling: true,
            })
        } else {
            None
        }
    }
}

/// John 7:24 — "Judge not according to the appearance, but judge righteous judgment."
pub const fn is_righteous_judgment(by_appearance_only: bool, by_truth: bool) -> bool {
    !by_appearance_only && by_truth
}

/// John 7:40–46 — Division among the people and temple officers over Christ's origin and words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrowdVerdict {
    OfATruthTheProphet,
    ThisIsTheChrist,
    DoubtsGalileeOrigin,
    NeverManSpakeLikeThis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivisionTally {
    pub believers: usize,
    pub skeptics: usize,
    pub awestruck_officers: usize,
}

impl DivisionTally {
    pub const fn is_divided(&self) -> bool {
        self.believers > 0 && self.skeptics > 0
    }
}

pub fn tally_crowd_division(verdicts: &[CrowdVerdict]) -> DivisionTally {
    let mut tally = DivisionTally {
        believers: 0,
        skeptics: 0,
        awestruck_officers: 0,
    };
    for verdict in verdicts {
        match verdict {
            CrowdVerdict::OfATruthTheProphet | CrowdVerdict::ThisIsTheChrist => {
                tally.believers += 1
            }
            CrowdVerdict::DoubtsGalileeOrigin => tally.skeptics += 1,
            CrowdVerdict::NeverManSpakeLikeThis => tally.awestruck_officers += 1,
        }
    }
    tally
}

pub fn execute() -> bool {
    let believer_rivers = ThirstySoul::at_tabernacles("Pilgrim").come_and_drink(true);
    let skeptic_rivers = ThirstySoul::at_tabernacles("Scornful").come_and_drink(false);

    let crowd = [
        CrowdVerdict::OfATruthTheProphet,
        CrowdVerdict::ThisIsTheChrist,
        CrowdVerdict::DoubtsGalileeOrigin,
        CrowdVerdict::NeverManSpakeLikeThis,
    ];
    let tally = tally_crowd_division(&crowd);

    believer_rivers.is_some_and(|r| r.spirit_indwelling)
        && skeptic_rivers.is_none()
        && tally.is_divided()
        && tally.believers == 2
        && tally.skeptics == 1
        && tally.awestruck_officers == 1
        && is_righteous_judgment(false, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn living_rivers_and_crowd_division_hold() {
        assert!(execute());
        assert!(!is_righteous_judgment(true, true));
        assert!(GREAT_DAY_PROCLAMATION.contains("drink"));
        let united = tally_crowd_division(&[CrowdVerdict::ThisIsTheChrist; 3]);
        assert!(!united.is_divided());
        assert_eq!(united.believers, 3);
    }
}
