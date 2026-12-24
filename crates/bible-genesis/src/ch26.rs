//! # Genesis Chapter 26 — Isaac in Gerar: Hundredfold Harvest and Rehoboth
//!
//! During famine, the LORD renews the Abrahamic covenant with Isaac and blesses his
//! sowing with a hundredfold harvest (`* 100`). As Gerar herdsmen contend over re-dug
//! wells, Isaac yields peacefully from `Esek` (Contention) and `Sitnah` (Enmity) until
//! reaching `Rehoboth` ("Room enough").

use bible_core::{AbrahamicPromise, Covenant};

pub const CHAPTER: u8 = 26;
pub const TITLE: &str = "Isaac in Gerar: Hundredfold Harvest and Rehoboth";
pub const PATTERN: &str =
    "Result-driven well progression (Esek -> Sitnah -> Rehoboth) & * 100 famine harvest";

pub const HUNDREDFOLD: u64 = 100;

/// A field sown in Gerar during famine (Genesis 26:12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamineField {
    pub location: &'static str,
    pub seed_sown: u64,
}

impl FamineField {
    pub const fn sow(location: &'static str, seed_sown: u64) -> Self {
        Self {
            location,
            seed_sown,
        }
    }

    /// Genesis 26:12 — "Isaac sowed in that land, and received in the same year an hundredfold."
    pub const fn reap_hundredfold(&self) -> u64 {
        self.seed_sown * HUNDREDFOLD
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WellDispute {
    Esek(&'static str),
    Sitnah(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeacefulWell {
    pub name: &'static str,
    pub meaning: &'static str,
    pub water_found: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WellSite {
    pub name: &'static str,
    pub meaning: &'static str,
    pub dispute: Option<WellDispute>,
}

/// Renew the Abrahamic oath directly to Isaac (Genesis 26:3-5).
pub const fn renew_covenant_to_isaac() -> Covenant<AbrahamicPromise> {
    Covenant::establish("Genesis 26:3-4", "Oath sworn unto Abraham renewed to Isaac")
}

/// Excavate a well site: contested wells return `Err` so Isaac yields without strife.
pub const fn dig_well(site: &WellSite) -> Result<PeacefulWell, WellDispute> {
    match site.dispute {
        Some(dispute) => Err(dispute),
        None => Ok(PeacefulWell {
            name: site.name,
            meaning: site.meaning,
            water_found: true,
        }),
    }
}

/// Walk through candidate well sites, yielding contested ones until reaching room enough.
pub fn seek_room_enough(sites: &[WellSite]) -> (usize, Option<PeacefulWell>) {
    let mut yielded = 0usize;
    for site in sites {
        match dig_well(site) {
            Ok(well) => return (yielded, Some(well)),
            Err(_) => yielded += 1,
        }
    }
    (yielded, None)
}

/// Canonical three-well sequence in Genesis 26:20-22.
pub const GERAR_WELLS: [WellSite; 3] = [
    WellSite {
        name: "Esek",
        meaning: "Contention",
        dispute: Some(WellDispute::Esek("Herdsmen strove")),
    },
    WellSite {
        name: "Sitnah",
        meaning: "Enmity",
        dispute: Some(WellDispute::Sitnah("Hostile accusation")),
    },
    WellSite {
        name: "Rehoboth",
        meaning: "Room enough",
        dispute: None,
    },
];

pub fn execute() -> bool {
    let covenant = renew_covenant_to_isaac();
    let harvest = FamineField::sow("Gerar", 12).reap_hundredfold();
    let (disputes_yielded, final_well) = seek_room_enough(&GERAR_WELLS);

    covenant.reference == "Genesis 26:3-4"
        && harvest == 1_200
        && disputes_yielded == 2
        && final_well
            == Some(PeacefulWell {
                name: "Rehoboth",
                meaning: "Room enough",
                water_found: true,
            })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hundredfold_famine_harvest_and_rehoboth() {
        assert_eq!(CHAPTER, 26);
        assert!(execute());
        assert_eq!(FamineField::sow("Gerar", 7).reap_hundredfold(), 700);
        assert!(matches!(
            dig_well(&GERAR_WELLS[0]),
            Err(WellDispute::Esek(_))
        ));
        assert!(matches!(
            dig_well(&GERAR_WELLS[1]),
            Err(WellDispute::Sitnah(_))
        ));
        assert_eq!(dig_well(&GERAR_WELLS[2]).map(|w| w.name), Ok("Rehoboth"));
    }
}
