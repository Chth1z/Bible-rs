//! Genesis Chapter 8 — The Waters Recede and Noah's Altar.
//!
//! Models God remembering Noah, the receding floodwaters resting the Ark on Ararat,
//! Raven versus Dove scouting flights returning `Option<OliveLeaf>`, Noah's altar,
//! and the perpetual covenant of the seasons.

pub const CHAPTER: u8 = 8;
pub const TITLE: &str = "The Waters Recede and Noah's Altar";
pub const PATTERN: &str = "Receding FloodWaters + Raven vs Dove Option<OliveLeaf> flights + Altar";

/// Genesis 8:22 — The four paired cycles promised while the earth remains.
pub const SEASONS_PROMISE: [&str; 4] = [
    "seedtime and harvest",
    "cold and heat",
    "summer and winter",
    "day and night",
];

/// Genesis 8:11 — Freshly plucked olive leaf proving waters have abated from the earth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OliveLeaf {
    pub freshly_plucked: bool,
}

/// Birds dispatched through the window of the Ark (Genesis 8:6–12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoutBird {
    Raven,
    Dove { flight_number: u8 },
}

/// Outcome of each avian reconnaissance flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoutOutcome {
    GoingToAndFro,
    ReturnedEmptyHanded,
    ReturnedWith(OliveLeaf),
    DidNotReturnDryLand,
}

impl ScoutOutcome {
    pub const fn olive_leaf(self) -> Option<OliveLeaf> {
        match self {
            Self::ReturnedWith(leaf) => Some(leaf),
            _ => None,
        }
    }
}

/// State of the receding floodwaters over time (Genesis 8:1–14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloodWaters {
    pub depth_cubits: u16,
    pub resting_on_ararat: bool,
    pub ground_dry: bool,
}

impl FloodWaters {
    pub const fn at_peak() -> Self {
        Self {
            depth_cubits: 15,
            resting_on_ararat: false,
            ground_dry: false,
        }
    }

    /// Genesis 8:1–4 — God sends a wind over the earth; waters decrease steadily.
    pub fn pass_wind(&mut self, cubits_abated: u16) {
        self.depth_cubits = self.depth_cubits.saturating_sub(cubits_abated);
        if self.depth_cubits <= 10 {
            self.resting_on_ararat = true;
        }
        if self.depth_cubits == 0 {
            self.ground_dry = true;
        }
    }

    /// Dispatches the Raven or the Dove on flights 1, 2, or 3 (separated by 7-day intervals).
    pub const fn dispatch_scout(&self, bird: ScoutBird) -> ScoutOutcome {
        match bird {
            ScoutBird::Raven => ScoutOutcome::GoingToAndFro,
            ScoutBird::Dove { flight_number: 1 } => ScoutOutcome::ReturnedEmptyHanded,
            ScoutBird::Dove { flight_number: 2 } => ScoutOutcome::ReturnedWith(OliveLeaf {
                freshly_plucked: true,
            }),
            ScoutBird::Dove { .. } if self.ground_dry => ScoutOutcome::DidNotReturnDryLand,
            ScoutBird::Dove { .. } => ScoutOutcome::ReturnedEmptyHanded,
        }
    }
}

/// Genesis 8:20–22 — Altar built after exiting the Ark, producing a sweet savour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostFloodAltar {
    pub clean_offerings: usize,
    pub sweet_savour: bool,
    pub seasons_guaranteed: bool,
}

pub const fn build_altar_after_flood(clean_offerings: usize) -> Option<PostFloodAltar> {
    if clean_offerings == 0 {
        None
    } else {
        Some(PostFloodAltar {
            clean_offerings,
            sweet_savour: true,
            seasons_guaranteed: true,
        })
    }
}

/// Executes receding waters, Raven and three Dove flights, and Noah's post-flood altar.
pub fn execute() -> bool {
    let mut waters = FloodWaters::at_peak();
    waters.pass_wind(5);
    let on_ararat = waters.resting_on_ararat && !waters.ground_dry;

    let raven = waters.dispatch_scout(ScoutBird::Raven);
    let dove_1 = waters.dispatch_scout(ScoutBird::Dove { flight_number: 1 });
    let dove_2 = waters.dispatch_scout(ScoutBird::Dove { flight_number: 2 });

    waters.pass_wind(10);
    let dove_3 = waters.dispatch_scout(ScoutBird::Dove { flight_number: 3 });
    let altar = build_altar_after_flood(7);

    on_ararat
        && waters.ground_dry
        && raven == ScoutOutcome::GoingToAndFro
        && dove_1.olive_leaf().is_none()
        && dove_2.olive_leaf()
            == Some(OliveLeaf {
                freshly_plucked: true,
            })
        && dove_3 == ScoutOutcome::DidNotReturnDryLand
        && matches!(altar, Some(a) if a.sweet_savour && a.seasons_guaranteed)
        && SEASONS_PROMISE.len() == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scout_flights_olive_leaf_and_altar() {
        assert_eq!(CHAPTER, 8);
        assert!(execute());
        assert!(build_altar_after_flood(0).is_none());

        let waters = FloodWaters::at_peak();
        let leaf = waters
            .dispatch_scout(ScoutBird::Dove { flight_number: 2 })
            .olive_leaf();
        assert_eq!(
            leaf,
            Some(OliveLeaf {
                freshly_plucked: true
            })
        );
    }
}
