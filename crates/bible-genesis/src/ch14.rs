//! Genesis Chapter 14: Rescue of Lot and the Blessing of Melchizedek.
//!
//! Models Abram's rescue campaign, Melchizedek's dual office as King of Salem
//! and Priest of the Most High God, exact one-tenth tithing, and complete
//! refusal of Sodom's spoils.

pub const CHAPTER: u8 = 14;
pub const TITLE: &str = "Rescue of Lot and the Blessing of Melchizedek";
pub const PATTERN: &str = "Dual-Office Trait Composition, Exact Tithe (1/10), & Spoil Refusal";
pub const TRAINED_SERVANTS: usize = 318;

pub trait Sovereign {
    fn title(&self) -> &'static str;
    fn realm(&self) -> &'static str;
}

pub trait PriestOfMostHigh {
    fn serve_provisions(&self) -> Provisions;
    fn pronounce_blessing(&self, recipient: &'static str) -> Blessing;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provisions {
    BreadAndWine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blessing {
    pub recipient: &'static str,
    pub proclamation: &'static str,
}

/// Melchizedek unites royal and priestly traits in one person (Genesis 14:18; Hebrews 7:1-3).
#[derive(Debug, Clone, Copy, Default)]
pub struct Melchizedek;

impl Sovereign for Melchizedek {
    fn title(&self) -> &'static str {
        "King of Righteousness and Peace"
    }
    fn realm(&self) -> &'static str {
        "Salem"
    }
}

impl PriestOfMostHigh for Melchizedek {
    fn serve_provisions(&self) -> Provisions {
        Provisions::BreadAndWine
    }
    fn pronounce_blessing(&self, recipient: &'static str) -> Blessing {
        Blessing {
            recipient,
            proclamation: "Blessed be Abram of the most high God, possessor of heaven and earth",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecoveredSpoils {
    pub lot_rescued: bool,
    pub total_goods_value: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactTithe {
    pub amount: u64,
    pub original_total: u64,
}

impl ExactTithe {
    pub const fn is_exact_tenth(&self) -> bool {
        self.amount.saturating_mul(10) == self.original_total
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SodomRefusal {
    pub abram_kept: u64,
    pub returned_to_sodom: u64,
    pub allies_portion_preserved: bool,
    pub oath_reason: &'static str,
}

/// Abram pursues the four kings with 318 trained servants and recovers Lot and all goods.
pub fn rescue_lot(warriors: usize, enemy_plunder: u64) -> Result<RecoveredSpoils, &'static str> {
    if warriors < TRAINED_SERVANTS {
        return Err("Insufficient trained household servants for night pursuit");
    }
    Ok(RecoveredSpoils {
        lot_rescued: true,
        total_goods_value: enemy_plunder,
    })
}

/// Computes an exact one-tenth tithe of all recovered goods for Melchizedek.
pub fn give_tithe<P: Sovereign + PriestOfMostHigh>(
    priest_king: &P,
    spoils: &RecoveredSpoils,
) -> Result<(ExactTithe, Blessing, Provisions), &'static str> {
    let tenth = spoils.total_goods_value / 10;
    if tenth.saturating_mul(10) != spoils.total_goods_value {
        return Err("Total value must divide cleanly into an exact tenth");
    }
    let tithe = ExactTithe {
        amount: tenth,
        original_total: spoils.total_goods_value,
    };
    Ok((
        tithe,
        priest_king.pronounce_blessing("Abram"),
        priest_king.serve_provisions(),
    ))
}

/// Genesis 14:22-24: Abram refuses even a thread or a shoelatchet from the king of Sodom.
pub fn refuse_sodom_spoils(spoils: RecoveredSpoils) -> SodomRefusal {
    SodomRefusal {
        abram_kept: 0,
        returned_to_sodom: spoils.total_goods_value,
        allies_portion_preserved: true,
        oath_reason: "Lest thou shouldest say, I have made Abram rich",
    }
}

pub fn execute() -> bool {
    let Ok(spoils) = rescue_lot(TRAINED_SERVANTS, 10_000) else {
        return false;
    };
    let melchizedek = Melchizedek;
    let Ok((tithe, blessing, provisions)) = give_tithe(&melchizedek, &spoils) else {
        return false;
    };
    let lot_safe = spoils.lot_rescued;
    let refusal = refuse_sodom_spoils(spoils);

    lot_safe
        && melchizedek.realm() == "Salem"
        && melchizedek.title() == "King of Righteousness and Peace"
        && provisions == Provisions::BreadAndWine
        && blessing.recipient == "Abram"
        && tithe.amount == 1_000
        && tithe.is_exact_tenth()
        && refusal.abram_kept == 0
        && refusal.returned_to_sodom == 10_000
        && refusal.allies_portion_preserved
        && refusal.oath_reason.starts_with("Lest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rescue_tithe_and_refusal_succeed() {
        assert!(execute());
    }

    #[test]
    fn inexact_tithe_and_short_army_rejected() {
        assert!(rescue_lot(300, 1_000).is_err());
        let spoils = rescue_lot(TRAINED_SERVANTS, 105).unwrap();
        assert!(give_tithe(&Melchizedek, &spoils).is_err());
    }
}
