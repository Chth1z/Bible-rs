//! Revelation Chapter 9 — The Fifth and Sixth Trumpets (First Two Woes).
//!
//! A fallen star unlocks the bottomless pit with its key, releasing locusts constrained
//! to five months of torment without harming those sealed by God; the sixth trumpet
//! looses four angels at the Euphrates leading two hundred million horsemen.

pub const CHAPTER: u8 = 9;
pub const TITLE: &str = "The Fifth and Sixth Trumpets";
pub const PATTERN: &str =
    "Key-gated Abyss unlock / Sealed-believer immunity guard / 200M cavalry tally";

pub const LOCUST_MONTHS: u8 = 5;
pub const EUPHRATES_HORSEMEN: u64 = 200_000_000;

/// Single-use key given to open the shaft of the bottomless pit (Rev 9:1).
#[derive(Debug, PartialEq, Eq)]
pub struct AbyssKey;

/// Locusts rising out of the smoke of the abyss under Abaddon / Apollyon (Rev 9:3–11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbyssLocusts {
    pub torment_months: u8,
    pub king_hebrew: &'static str,
    pub king_greek: &'static str,
    pub permitted_to_kill: bool,
}

impl AbyssLocusts {
    /// Revelation 9:4 — Forbidden to hurt any person bearing the seal of God.
    pub const fn may_torment(&self, has_seal_of_god: bool) -> bool {
        !has_seal_of_god
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct BottomlessPit {
    opened: bool,
}

impl BottomlessPit {
    pub const fn closed() -> Self {
        Self { opened: false }
    }

    pub const fn is_open(&self) -> bool {
        self.opened
    }

    /// Consumes the [`AbyssKey`] to open the pit and unleash the fifth-trumpet locusts.
    pub fn open_with_key(mut self, _key: AbyssKey) -> (Self, AbyssLocusts) {
        self.opened = true;
        (
            self,
            AbyssLocusts {
                torment_months: LOCUST_MONTHS,
                king_hebrew: "Abaddon",
                king_greek: "Apollyon",
                permitted_to_kill: false,
            },
        )
    }
}

/// The sixth trumpet army loosed from the great river Euphrates (Rev 9:14–19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EuphratesCavalry {
    pub bound_angels_loosed: u8,
    pub horsemen_count: u64,
    pub plagues: [&'static str; 3],
    pub survivors_repented: bool,
}

impl EuphratesCavalry {
    pub const fn release_at_appointed_hour() -> Self {
        Self {
            bound_angels_loosed: 4,
            horsemen_count: EUPHRATES_HORSEMEN,
            plagues: ["Fire", "Smoke", "Brimstone"],
            survivors_repented: false,
        }
    }
}

pub fn execute() -> bool {
    let closed_pit = BottomlessPit::closed();
    let was_closed = !closed_pit.is_open();
    let (open_pit, locusts) = closed_pit.open_with_key(AbyssKey);
    let cavalry = EuphratesCavalry::release_at_appointed_hour();

    was_closed
        && open_pit.is_open()
        && locusts.torment_months == 5
        && locusts.king_hebrew == "Abaddon"
        && locusts.king_greek == "Apollyon"
        && !locusts.permitted_to_kill
        && !locusts.may_torment(true)
        && locusts.may_torment(false)
        && cavalry.bound_angels_loosed == 4
        && cavalry.horsemen_count == 200_000_000
        && !cavalry.survivors_repented
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifth_and_sixth_trumpets_obey_limits_and_counts() {
        assert!(execute());
        let (_pit, locusts) = BottomlessPit::closed().open_with_key(AbyssKey);
        assert!(!locusts.may_torment(true));
        assert!(locusts.may_torment(false));

        let army = EuphratesCavalry::release_at_appointed_hour();
        assert_eq!(army.horsemen_count, 200_000_000);
        assert_eq!(army.plagues, ["Fire", "Smoke", "Brimstone"]);
    }
}
