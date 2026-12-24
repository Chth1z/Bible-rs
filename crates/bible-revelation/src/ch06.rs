//! Revelation Chapter 6 — Opening the First Six Seals.
//!
//! Breaking seals 1 through 6 dispatches the Four Horsemen (White, Red, Black, Pale),
//! reveals the martyrs crying "How long, O Lord?" under the altar, and shakes heaven
//! and earth with a cosmic earthquake.

pub const CHAPTER: u8 = 6;
pub const TITLE: &str = "Opening the First Six Seals";
pub const PATTERN: &str =
    "Algebraic SealEvent enum / Four Horsemen dispatch / Cosmic earthquake record";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorseColor {
    White,
    Red,
    Black,
    Pale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Horseman {
    pub seal: u8,
    pub color: HorseColor,
    pub rider: &'static str,
    pub instrument: &'static str,
    pub mandate: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MartyrPetition {
    pub cry: &'static str,
    pub white_robes_given: bool,
    pub rest_a_little_season: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmicEarthquake {
    pub sun_black_as_sackcloth: bool,
    pub moon_became_as_blood: bool,
    pub stars_fell_to_earth: bool,
    pub heaven_departed_as_scroll: bool,
    pub mountains_and_islands_moved: bool,
}

impl CosmicEarthquake {
    pub const fn all_signs_fulfilled(&self) -> bool {
        self.sun_black_as_sackcloth
            && self.moon_became_as_blood
            && self.stars_fell_to_earth
            && self.heaven_departed_as_scroll
            && self.mountains_and_islands_moved
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealEvent {
    Rider(Horseman),
    MartyrsUnderAltar(MartyrPetition),
    GreatEarthquake(CosmicEarthquake),
}

/// Dispatches the event for seals 1 through 6 (seal 7 opens in Chapter 8).
pub const fn open_seal(seal_number: u8) -> Option<SealEvent> {
    match seal_number {
        1 => Some(SealEvent::Rider(Horseman {
            seal: 1,
            color: HorseColor::White,
            rider: "Conqueror",
            instrument: "Bow and crown",
            mandate: "Went forth conquering, and to conquer",
        })),
        2 => Some(SealEvent::Rider(Horseman {
            seal: 2,
            color: HorseColor::Red,
            rider: "War",
            instrument: "Great sword",
            mandate: "Take peace from the earth",
        })),
        3 => Some(SealEvent::Rider(Horseman {
            seal: 3,
            color: HorseColor::Black,
            rider: "Famine",
            instrument: "Pair of balances",
            mandate: "Measure of wheat for a penny",
        })),
        4 => Some(SealEvent::Rider(Horseman {
            seal: 4,
            color: HorseColor::Pale,
            rider: "Death (with Hell following)",
            instrument: "Sword, hunger, death, and beasts",
            mandate: "Power over the fourth part of the earth",
        })),
        5 => Some(SealEvent::MartyrsUnderAltar(MartyrPetition {
            cry: "How long, O Lord, holy and true, dost thou not judge and avenge our blood?",
            white_robes_given: true,
            rest_a_little_season: true,
        })),
        6 => Some(SealEvent::GreatEarthquake(CosmicEarthquake {
            sun_black_as_sackcloth: true,
            moon_became_as_blood: true,
            stars_fell_to_earth: true,
            heaven_departed_as_scroll: true,
            mountains_and_islands_moved: true,
        })),
        _ => None,
    }
}

pub fn execute() -> bool {
    let mut horsemen = 0u8;
    let mut martyr_verified = false;
    let mut quake_verified = false;

    for seal in 1..=6 {
        match open_seal(seal) {
            Some(SealEvent::Rider(h)) if h.seal == seal => horsemen += 1,
            Some(SealEvent::MartyrsUnderAltar(m)) => {
                martyr_verified = m.cry.starts_with("How long, O Lord")
                    && m.white_robes_given
                    && m.rest_a_little_season;
            }
            Some(SealEvent::GreatEarthquake(q)) => quake_verified = q.all_signs_fulfilled(),
            _ => return false,
        }
    }

    horsemen == 4 && martyr_verified && quake_verified && open_seal(7).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_six_seals_dispatch_horsemen_martyrs_and_quake() {
        assert!(execute());
        let colors = [
            HorseColor::White,
            HorseColor::Red,
            HorseColor::Black,
            HorseColor::Pale,
        ];
        for (idx, expected) in colors.iter().enumerate() {
            match open_seal((idx + 1) as u8) {
                Some(SealEvent::Rider(h)) => assert_eq!(h.color, *expected),
                other => panic!("expected horseman, got {other:?}"),
            }
        }
    }
}
