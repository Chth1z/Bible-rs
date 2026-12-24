//! Revelation 17: Mystery Babylon on the Scarlet Beast and the Victory of the Lamb.
//!
//! - Models the scarlet beast (7 heads, 10 horns) and Mystery Babylon seated upon it.
//! - Uses move consumption for the ten horns turning inward to destroy Babylon (Rev 17:16–17).
//! - Proves the Lamb overcomes the coalition as Lord of lords and King of kings (Rev 17:14).

pub const CHAPTER: u8 = 17;
pub const TITLE: &str = "Mystery Babylon and the Lamb Who Overcomes";
pub const PATTERN: &str =
    "Self-destructive coalition move (10 horns consume Babylon) and Sovereign Lamb victory";

pub const LORD_OF_LORDS: &str = "Lord of lords";
pub const KING_OF_KINGS: &str = "King of kings";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScarletBeast {
    pub seven_mountains: u8,
    pub ten_horns: u8,
    pub coalition_hours: u8,
}

impl ScarletBeast {
    pub const fn appear() -> Self {
        Self {
            seven_mountains: 7,
            ten_horns: 10,
            coalition_hours: 1,
        }
    }
}

/// Mystery Babylon — non-`Copy` so destruction by the ten horns consumes her permanently.
#[derive(Debug, PartialEq, Eq)]
pub struct MysteryBabylon {
    pub forehead_title: &'static str,
    pub golden_cup_full: bool,
}

impl MysteryBabylon {
    pub const fn enthrone() -> Self {
        Self {
            forehead_title: "MYSTERY, BABYLON THE GREAT",
            golden_cup_full: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesolateBabylon {
    pub former_title: &'static str,
    pub destroyed_by_horns: u8,
    pub gods_words_fulfilled: bool,
}

/// Ten kings aligned one hour with the beast, turning on Babylon before warring with the Lamb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenHornsCoalition {
    pub kings: u8,
    pub one_mind: bool,
}

impl TenHornsCoalition {
    pub const fn align_with(beast: &ScarletBeast) -> Self {
        Self {
            kings: beast.ten_horns,
            one_mind: true,
        }
    }

    /// Rev 17:16–17: Ten horns consume Babylon by value, fulfilling God's sovereign purpose.
    pub const fn turn_against_babylon(&self, babylon: MysteryBabylon) -> DesolateBabylon {
        let MysteryBabylon { forehead_title, .. } = babylon;
        DesolateBabylon {
            former_title: forehead_title,
            destroyed_by_horns: self.kings,
            gods_words_fulfilled: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LambTriumph {
    pub titles: (&'static str, &'static str),
    pub defeated_kings: u8,
    pub companions: [&'static str; 3],
}

pub struct LambSovereign;

impl LambSovereign {
    pub const fn overcome(coalition: TenHornsCoalition) -> LambTriumph {
        LambTriumph {
            titles: (LORD_OF_LORDS, KING_OF_KINGS),
            defeated_kings: coalition.kings,
            companions: ["called", "chosen", "faithful"],
        }
    }
}

pub fn execute() -> bool {
    let beast = ScarletBeast::appear();
    let coalition = TenHornsCoalition::align_with(&beast);
    let ruins = coalition.turn_against_babylon(MysteryBabylon::enthrone());
    let triumph = LambSovereign::overcome(coalition);

    beast.seven_mountains == 7
        && beast.coalition_hours == 1
        && ruins.destroyed_by_horns == 10
        && ruins.gods_words_fulfilled
        && triumph.titles == (LORD_OF_LORDS, KING_OF_KINGS)
        && triumph.defeated_kings == 10
        && triumph.companions == ["called", "chosen", "faithful"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_horns_destroy_babylon_and_lamb_overcomes() {
        let beast = ScarletBeast::appear();
        let coalition = TenHornsCoalition::align_with(&beast);
        let ruins = coalition.turn_against_babylon(MysteryBabylon::enthrone());

        assert_eq!(ruins.former_title, "MYSTERY, BABYLON THE GREAT");
        assert_eq!(ruins.destroyed_by_horns, 10);
        assert!(ruins.gods_words_fulfilled);

        let triumph = LambSovereign::overcome(coalition);
        assert_eq!(triumph.titles, ("Lord of lords", "King of kings"));
        assert!(execute());
    }
}
