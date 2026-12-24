//! Revelation 14: The Lamb on Mount Zion, Three Angels' Messages, and the Earth's Harvest.
//!
//! - Models the 144,000 redeemed standing on Mount Zion learning the new song (Rev 14:1–5).
//! - Encodes the Three Angels' Messages as a fixed ordered proclamation sequence (Rev 14:6–11).
//! - Partitions the harvest of the earth into ripe grain and vintage clusters (Rev 14:14–20).

pub const CHAPTER: u8 = 14;
pub const TITLE: &str = "The Lamb on Mount Zion, Three Angels' Messages, and the Harvest";
pub const PATTERN: &str =
    "Mount Zion assembly invariant, ordered 3-angel dispatch, and dual harvest partition";

pub const REDEEMED_ON_ZION: u32 = 144_000;
pub const WINEPRESS_FURLONGS: u16 = 1_600;

/// The Lamb on Mount Zion with 144,000 bearing the Father's name on their foreheads (Rev 14:1–5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountZionAssembly {
    pub redeemed_count: u32,
    pub fathers_name_sealed: bool,
    pub guile_in_mouth: bool,
}

impl MountZionAssembly {
    pub const fn gather() -> Self {
        Self {
            redeemed_count: REDEEMED_ON_ZION,
            fathers_name_sealed: true,
            guile_in_mouth: false,
        }
    }

    pub const fn can_learn_new_song(&self) -> bool {
        self.redeemed_count == REDEEMED_ON_ZION && self.fathers_name_sealed && !self.guile_in_mouth
    }
}

/// Ordered mid-heaven proclamations of the Three Angels (Rev 14:6–11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngelProclamation {
    EverlastingGospel,
    BabylonHasFallen,
    WarningAgainstBeastMark,
}

impl AngelProclamation {
    pub const fn decree(self) -> &'static str {
        match self {
            Self::EverlastingGospel => {
                "Fear God, and give glory to him; for the hour of his judgment is come"
            }
            Self::BabylonHasFallen => "Babylon is fallen, is fallen, that great city",
            Self::WarningAgainstBeastMark => {
                "Warning against worshipping the beast or receiving his mark"
            }
        }
    }
}

pub const THREE_ANGELS_MESSAGES: [AngelProclamation; 3] = [
    AngelProclamation::EverlastingGospel,
    AngelProclamation::BabylonHasFallen,
    AngelProclamation::WarningAgainstBeastMark,
];

/// Dual harvest of the earth: grain reaped by the Son of Man vs. clusters of the vine of earth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarthCrop {
    RipeGrain(&'static str),
    VineCluster(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarvestOutcome {
    pub grain_gathered: usize,
    pub clusters_in_winepress: usize,
    pub winepress_span_furlongs: u16,
}

pub fn reap_earth_harvest(crops: &[EarthCrop]) -> HarvestOutcome {
    let mut grain_gathered = 0;
    let mut clusters_in_winepress = 0;

    for crop in crops {
        match crop {
            EarthCrop::RipeGrain(_) => grain_gathered += 1,
            EarthCrop::VineCluster(_) => clusters_in_winepress += 1,
        }
    }

    HarvestOutcome {
        grain_gathered,
        clusters_in_winepress,
        winepress_span_furlongs: if clusters_in_winepress > 0 {
            WINEPRESS_FURLONGS
        } else {
            0
        },
    }
}

pub fn execute() -> bool {
    let zion = MountZionAssembly::gather();
    let messages_valid = THREE_ANGELS_MESSAGES.iter().all(|m| !m.decree().is_empty());
    let field = [
        EarthCrop::RipeGrain("Keepers of God's commandments"),
        EarthCrop::RipeGrain("Faith of Jesus"),
        EarthCrop::VineCluster("Worshippers of the beast"),
    ];
    let harvest = reap_earth_harvest(&field);

    zion.can_learn_new_song()
        && messages_valid
        && harvest.grain_gathered == 2
        && harvest.clusters_in_winepress == 1
        && harvest.winepress_span_furlongs == WINEPRESS_FURLONGS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_zion_three_angels_and_dual_harvest() {
        let zion = MountZionAssembly::gather();
        assert_eq!(zion.redeemed_count, 144_000);
        assert!(zion.can_learn_new_song());
        assert_eq!(
            THREE_ANGELS_MESSAGES[0],
            AngelProclamation::EverlastingGospel
        );
        assert_eq!(
            THREE_ANGELS_MESSAGES[1],
            AngelProclamation::BabylonHasFallen
        );

        let outcome = reap_earth_harvest(&[
            EarthCrop::RipeGrain("Firstfruits"),
            EarthCrop::VineCluster("Rebellious nations"),
            EarthCrop::VineCluster("Unrepentant kings"),
        ]);
        assert_eq!(outcome.grain_gathered, 1);
        assert_eq!(outcome.clusters_in_winepress, 2);
        assert_eq!(outcome.winepress_span_furlongs, 1_600);
        assert!(execute());
    }
}
