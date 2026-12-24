//! Genesis Chapter 25: Abraham's Death, the Twins, and the Sold Birthright.
//!
//! Models Abraham's passing at 175, the oracle over the twin nations ("the
//! elder shall serve the younger"), and Esau trading his `Birthright` for
//! Jacob's `RedPottage` via `core::mem::swap`.

use core::mem;

use bible_core::Prophecy;

pub const CHAPTER: u8 = 25;
pub const TITLE: &str = "Abraham's Passing, the Twins, and the Birthright Trade";
pub const PATTERN: &str = "Prophetic Twin Reversal & Ownership Exchange via core::mem::swap";
pub const ABRAHAM_LIFESPAN_YEARS: u8 = 175;

/// Marker for the oracle spoken to Rebekah (Genesis 25:23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElderServesYounger;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbrahamLegacy {
    pub age_at_death: u8,
    pub sole_estate_heir: &'static str,
    pub buried_by: (&'static str, &'static str),
    pub tomb: &'static str,
}

impl AbrahamLegacy {
    pub const fn close_pilgrimage() -> Self {
        Self {
            age_at_death: ABRAHAM_LIFESPAN_YEARS,
            sole_estate_heir: "Isaac",
            buried_by: ("Isaac", "Ishmael"),
            tomb: "Cave of Machpelah",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthOrder {
    Elder,
    Younger,
}

/// Non-`Copy` possessions so neither birthright nor lentil pottage can be duplicated.
#[derive(Debug, PartialEq, Eq)]
pub enum Possession {
    Birthright {
        double_portion: bool,
        covenant_headship: bool,
    },
    RedPottage {
        lentils: bool,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Twin {
    pub name: &'static str,
    pub order: BirthOrder,
    pub holding: Possession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwornOath {
    pub sworn: bool,
}

/// Genesis 25:23: Issues the divine oracle concerning the two nations in Rebekah's womb.
pub const fn twin_nations_oracle() -> Prophecy<ElderServesYounger> {
    Prophecy::issue(
        "Genesis 25:23",
        "Two nations are in thy womb; and the elder shall serve the younger",
    )
}

/// Genesis 25:31-34: Exchanges Esau's `Birthright` for Jacob's `RedPottage` under sworn oath
/// via `core::mem::swap`, preserving linear ownership with zero duplication.
pub fn trade_birthright_for_pottage(
    esau: &mut Twin,
    jacob: &mut Twin,
    oath: SwornOath,
) -> Result<(), &'static str> {
    if !oath.sworn {
        return Err("Jacob required Esau to swear to him this day");
    }
    if !matches!(esau.holding, Possession::Birthright { .. }) {
        return Err("Elder twin must currently hold the birthright");
    }
    if !matches!(jacob.holding, Possession::RedPottage { .. }) {
        return Err("Younger twin must offer the red lentil pottage");
    }
    mem::swap(&mut esau.holding, &mut jacob.holding);
    Ok(())
}

pub fn execute() -> bool {
    let legacy = AbrahamLegacy::close_pilgrimage();
    let oracle = twin_nations_oracle();
    let mut esau = Twin {
        name: "Esau",
        order: BirthOrder::Elder,
        holding: Possession::Birthright {
            double_portion: true,
            covenant_headship: true,
        },
    };
    let mut jacob = Twin {
        name: "Jacob",
        order: BirthOrder::Younger,
        holding: Possession::RedPottage { lentils: true },
    };
    let traded =
        trade_birthright_for_pottage(&mut esau, &mut jacob, SwornOath { sworn: true }).is_ok();

    traded
        && legacy.age_at_death == ABRAHAM_LIFESPAN_YEARS
        && legacy.sole_estate_heir == "Isaac"
        && legacy.buried_by == ("Isaac", "Ishmael")
        && legacy.tomb == "Cave of Machpelah"
        && oracle.issued_at == "Genesis 25:23"
        && esau.name == "Esau"
        && jacob.name == "Jacob"
        && esau.order == BirthOrder::Elder
        && jacob.order == BirthOrder::Younger
        && esau.holding == Possession::RedPottage { lentils: true }
        && jacob.holding
            == Possession::Birthright {
                double_portion: true,
                covenant_headship: true,
            }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birthright_swaps_to_jacob_and_pottage_to_esau() {
        assert!(execute());
    }

    #[test]
    fn trade_rejected_without_sworn_oath() {
        let mut esau = Twin {
            name: "Esau",
            order: BirthOrder::Elder,
            holding: Possession::Birthright {
                double_portion: true,
                covenant_headship: true,
            },
        };
        let mut jacob = Twin {
            name: "Jacob",
            order: BirthOrder::Younger,
            holding: Possession::RedPottage { lentils: true },
        };
        assert!(
            trade_birthright_for_pottage(&mut esau, &mut jacob, SwornOath { sworn: false })
                .is_err()
        );
        assert!(matches!(esau.holding, Possession::Birthright { .. }));
    }
}
