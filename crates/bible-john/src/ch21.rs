//! # John Chapter 21 — Breakfast by Tiberias, 153 Great Fishes & Peter's Restoration
//!
//! Models breakfast on the shore of Tiberias, casting the net on the right side for
//! exactly `153` great fishes with `net_torn == false`, and the threefold restoration
//! ("Lovest thou me? Feed my sheep") consuming Peter's [`ThreefoldDenial`] from `ch18`.

use crate::ch18::ThreefoldDenial;
use alloc::vec::Vec;

pub const CHAPTER: u8 = 21;
pub const TITLE: &str = "Breakfast by Tiberias, 153 Great Fishes, and Peter's Restoration";
pub const PATTERN: &str =
    "Exact Miraculous Yield (153, Unbroken Net) & Cross-Chapter Cancellation (ch18 -> ch21)";
pub const MIRACULOUS_FISH_COUNT: usize = 153;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoatSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreatFish {
    pub ordinal: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FishingNet {
    pub catch: Vec<GreatFish>,
    pub net_torn: bool,
}

impl FishingNet {
    pub const fn empty() -> Self {
        Self {
            catch: Vec::new(),
            net_torn: false,
        }
    }

    /// John 21:3, 6, 11 — Casting on the right side at Christ's command hauls 153 fishes
    /// without tearing the net.
    pub fn cast(&mut self, side: BoatSide, at_christs_word: bool) {
        self.catch.clear();
        if side == BoatSide::Right && at_christs_word {
            self.catch.reserve(MIRACULOUS_FISH_COUNT);
            for ordinal in 1..=(MIRACULOUS_FISH_COUNT as u16) {
                self.catch.push(GreatFish { ordinal });
            }
            self.net_torn = false;
        }
    }
}

/// John 21:9, 12 — Charcoal fire, fish, and bread awaiting the disciples on shore.
#[derive(Debug, PartialEq, Eq)]
pub struct ShoreBreakfast {
    pub charcoal_fire: bool,
    pub bread_prepared: bool,
    pub fish_on_coals: bool,
    pub invitation: &'static str,
}

pub const fn come_and_dine() -> ShoreBreakfast {
    ShoreBreakfast {
        charcoal_fire: true,
        bread_prepared: true,
        fish_on_coals: true,
        invitation: "Come and dine",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PastoralCharge {
    FeedMyLambs,
    ShepherdMySheep,
    FeedMySheep,
}

/// John 21:15–17 — Proof that Peter's threefold denial from `ch18` has been cancelled.
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct RestoredShepherd {
    pub disciple: &'static str,
    pub denials_cancelled: usize,
    pub charges: [PastoralCharge; 3],
    pub command: &'static str,
}

/// Consumes `ThreefoldDenial` from `ch18` by value: threefold love cancels threefold denial.
pub fn restore_peter(
    denial: ThreefoldDenial,
    affirmations: [&'static str; 3],
) -> Result<RestoredShepherd, &'static str> {
    if affirmations.iter().any(|reply| reply.is_empty()) {
        return Err("Simon, son of Jonas, lovest thou me?");
    }
    Ok(RestoredShepherd {
        disciple: denial.disciple,
        denials_cancelled: denial.count(),
        charges: [
            PastoralCharge::FeedMyLambs,
            PastoralCharge::ShepherdMySheep,
            PastoralCharge::FeedMySheep,
        ],
        command: "Follow me",
    })
}

pub fn execute() -> bool {
    let mut net = FishingNet::empty();
    net.cast(BoatSide::Left, false);
    let empty_night = net.catch.is_empty();
    net.cast(BoatSide::Right, true);

    let breakfast = come_and_dine();
    let restored = restore_peter(
        ThreefoldDenial::before_cockcrow(),
        [
            "Yea, Lord; thou knowest that I love thee",
            "Yea, Lord; thou knowest that I love thee",
            "Lord, thou knowest all things; thou knowest that I love thee",
        ],
    );

    empty_night
        && net.catch.len() == MIRACULOUS_FISH_COUNT
        && !net.net_torn
        && breakfast.charcoal_fire
        && breakfast.bread_prepared
        && breakfast.fish_on_coals
        && matches!(
            restored,
            Ok(RestoredShepherd {
                disciple: "Simon Peter",
                denials_cancelled: 3,
                command: "Follow me",
                ..
            })
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catch_153_unbroken_net_and_restore_peter() {
        let mut net = FishingNet::empty();
        net.cast(BoatSide::Left, false);
        assert!(net.catch.is_empty());
        net.cast(BoatSide::Right, true);
        assert_eq!(net.catch.len(), 153);
        assert!(!net.net_torn);

        let restored = restore_peter(
            ThreefoldDenial::before_cockcrow(),
            [
                "I love thee",
                "I love thee",
                "Thou knowest that I love thee",
            ],
        )
        .expect("threefold love cancels threefold denial");
        assert_eq!(restored.denials_cancelled, 3);
        assert_eq!(restored.charges[2], PastoralCharge::FeedMySheep);
        assert!(execute());
    }
}
