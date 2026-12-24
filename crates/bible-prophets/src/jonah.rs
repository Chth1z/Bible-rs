//! # Book 32: Jonah (4 Chapters)
//!
//! - **Ch. 1**: Fleeing westward to Tarshish from Nineveh's call, the great tempest sent upon
//!   the sea, futile cargo jettisoning, casting lots that single out Jonah, and immediate sea
//!   calm once Jonah is cast overboard.
//! - **Ch. 2**: [`GreatFish`] 3-day-and-3-night bounded buffer (`days < 3` strictly refuses
//!   ejection; at `days == 3` and `nights == 3`, vomits Jonah onto dry land — the Sign of Jonah),
//!   plus Jonah's prayer from the belly: "Salvation is of the LORD."
//! - **Ch. 3**: Nineveh's 40-day overthrow warning -> sackcloth repentance from king to beast ->
//!   full `Result` reversal from pending judgment (`Err`) to merciful sparing (`Ok`).
//! - **Ch. 4**: The overnight gourd and smiting worm contrasting Jonah's selfish pity for a
//!   short-lived plant against God's sovereign compassion for 120,000+ people and much cattle.

use alloc::vec;
use alloc::vec::Vec;

use bible_core::{BookWitness, Prophecy};

pub const BOOK_ID: u8 = 32;
pub const NAME: &str = "Jonah";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "GreatFish 3-day bounded buffer / Nineveh Result judgment reversal / Gourd vs. 120,000 compassion";

/// Jonah 2:9 — The core confession prayed from the belly of the fish.
pub const SALVATION_IS_OF_THE_LORD: &str = "Salvation is of the LORD.";

/// Jonah 1:17 & Matthew 12:40 — Exact three-day-and-three-night sign duration.
pub const SIGN_OF_JONAH_DAYS: u8 = 3;

/// Jonah 3:4 — Countdown proclaimed throughout Nineveh.
pub const NINEVEH_WARNING_DAYS: u8 = 40;

/// Jonah 4:11 — More than sixscore thousand persons in Nineveh.
pub const NINEVEH_COMPASSION_COUNT: u32 = 120_000;

/// Marker for the Sign of Jonah fulfilled in Matthew 12:40.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignOfJonah;

pub const fn prophesy_sign_of_jonah() -> Prophecy<SignOfJonah> {
    Prophecy::issue(
        "Jonah 1:17",
        "Jonah was in the belly of the fish three days and three nights",
    )
}

// --- Chapter 1: Fleeing to Tarshish, Tempest, Casting Lots, & Calmed Sea ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    NinevehEast,
    TarshishWest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeaState {
    Calm,
    GreatTempest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prophet {
    pub name: &'static str,
    pub commissioned_to: Destination,
}

impl Prophet {
    pub const fn jonah() -> Self {
        Self {
            name: "Jonah son of Amittai",
            commissioned_to: Destination::NinevehEast,
        }
    }
}

/// Jonah 1:3–16 — Ship bound from Joppa to Tarshish overtaken by the LORD's great wind.
#[derive(Debug)]
pub struct TarshishShip {
    pub heading: Destination,
    pub sea: SeaState,
    pub cargo_weight: u32,
    pub crew: Vec<&'static str>,
    jonah_aboard: Option<Prophet>,
}

impl TarshishShip {
    /// Jonah 1:3–4 — Boarding westward toward Tarshish triggers a mighty tempest on the sea.
    pub fn depart_joppa_with(prophet: Prophet) -> Self {
        let sea = match prophet.commissioned_to {
            Destination::NinevehEast => SeaState::GreatTempest,
            Destination::TarshishWest => SeaState::Calm,
        };
        Self {
            heading: Destination::TarshishWest,
            sea,
            cargo_weight: 1_000,
            crew: vec!["Shipmaster", "Oarsman", "Helmsman"],
            jonah_aboard: Some(prophet),
        }
    }

    /// Jonah 1:5 — Casting wares into the sea lightens cargo but cannot calm a divine tempest.
    pub fn jettison_cargo(&mut self) {
        self.cargo_weight = 0;
    }

    /// Jonah 1:7 — Casting lots infallibly identifies the fleeing prophet aboard.
    pub fn cast_lots(&self) -> Option<&'static str> {
        self.jonah_aboard.map(|p| p.name)
    }

    /// Jonah 1:15 — Casting Jonah overboard moves him into the sea and immediately stills the storm.
    pub fn cast_overboard(&mut self) -> Option<Prophet> {
        let prophet = self.jonah_aboard.take()?;
        self.sea = SeaState::Calm;
        Some(prophet)
    }
}

// --- Chapter 2: GreatFish 3-Day-and-3-Night Bounded Buffer ---

/// Jonah 1:17–2:10 — Prepared great fish holding Jonah in a strict 3-day/3-night buffer.
/// Ejection is impossible while `days < 3` or `nights < 3`; at day 3, Jonah is vomited
/// onto dry land.
#[derive(Debug)]
pub struct GreatFish {
    belly: Option<Prophet>,
    days: u8,
    nights: u8,
    prayed_in_belly: bool,
}

impl GreatFish {
    pub fn swallow(prophet: Prophet) -> Self {
        Self {
            belly: Some(prophet),
            days: 0,
            nights: 0,
            prayed_in_belly: false,
        }
    }

    pub fn pass_day_and_night(&mut self) {
        if self.belly.is_some() {
            self.days = self.days.saturating_add(1);
            self.nights = self.nights.saturating_add(1);
        }
    }

    /// Jonah 2:1–9 — Jonah prays out of the fish's belly, confessing salvation is of the LORD.
    pub fn pray_from_belly(&mut self) -> &'static str {
        self.prayed_in_belly = true;
        SALVATION_IS_OF_THE_LORD
    }

    pub const fn days_inside(&self) -> u8 {
        self.days
    }

    pub const fn nights_inside(&self) -> u8 {
        self.nights
    }

    pub const fn has_prayed(&self) -> bool {
        self.prayed_in_belly
    }

    /// Jonah 1:17, 2:10 — Refuses to eject while `days < 3` (or `nights < 3`); at `days == 3`,
    /// vomits Jonah onto dry land.
    pub fn vomit_onto_dry_land(&mut self) -> Result<Prophet, &'static str> {
        if self.days < SIGN_OF_JONAH_DAYS || self.nights < SIGN_OF_JONAH_DAYS {
            return Err(
                "Jonah 1:17 - Cannot eject before three days and three nights are fulfilled",
            );
        }
        self.belly
            .take()
            .ok_or("Jonah 2:10 - Jonah has already been delivered onto dry land")
    }
}

// --- Chapter 3: Nineveh's 40-Day Warning & Sackcloth Repentance Reversal ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingJudgment {
    FortyDayOverthrow { days_remaining: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SparedCity {
    pub population_spared: u32,
    pub reference: &'static str,
}

/// Jonah 3:1–10 — Great city of three days' journey facing a 40-day countdown to overthrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nineveh {
    pub population: u32,
    pub days_remaining: u8,
    pub wore_sackcloth_and_fasted: bool,
    pub turned_from_evil_and_violence: bool,
}

impl Nineveh {
    pub const fn before_preaching() -> Self {
        Self {
            population: NINEVEH_COMPASSION_COUNT,
            days_remaining: NINEVEH_WARNING_DAYS,
            wore_sackcloth_and_fasted: false,
            turned_from_evil_and_violence: false,
        }
    }

    /// Jonah 3:5–9 — From the king on his throne to the least citizen and beast, Nineveh repents.
    pub fn decree_sackcloth_repentance(&mut self) {
        self.wore_sackcloth_and_fasted = true;
        self.turned_from_evil_and_violence = true;
    }

    /// Jonah 3:4, 10 — Returns `Err(PendingJudgment)` prior to repentance, reversing to
    /// `Ok(SparedCity)` once Nineveh turns from its evil way.
    pub const fn divine_verdict(&self) -> Result<SparedCity, PendingJudgment> {
        if self.wore_sackcloth_and_fasted && self.turned_from_evil_and_violence {
            Ok(SparedCity {
                population_spared: self.population,
                reference: "Jonah 3:10",
            })
        } else {
            Err(PendingJudgment::FortyDayOverthrow {
                days_remaining: self.days_remaining,
            })
        }
    }
}

// --- Chapter 4: The Gourd, the Worm, & God's Compassion for 120,000+ ---

/// Jonah 4:6–11 — Overnight gourd (*kikayon*) withered by a prepared worm at dawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GourdLesson {
    pub grew_in_one_night: bool,
    pub labored_by_jonah: bool,
    pub smitten_by_worm: bool,
    pub jonah_pities_gourd: bool,
    pub nineveh_innocents: u32,
    pub much_cattle: bool,
}

impl GourdLesson {
    pub const fn prepare_shade() -> Self {
        Self {
            grew_in_one_night: true,
            labored_by_jonah: false,
            smitten_by_worm: false,
            jonah_pities_gourd: true,
            nineveh_innocents: NINEVEH_COMPASSION_COUNT,
            much_cattle: true,
        }
    }

    pub fn send_worm_at_dawn(&mut self) {
        self.smitten_by_worm = true;
    }

    /// Jonah 4:10–11 — Exposes the moral disproportion between pitying an unlabored plant
    /// and begrudging mercy to 120,000+ souls.
    pub const fn god_compassion_exceeds_jonahs_pity(&self) -> bool {
        self.jonah_pities_gourd
            && !self.labored_by_jonah
            && self.nineveh_innocents >= NINEVEH_COMPASSION_COUNT
            && self.much_cattle
    }
}

pub fn execute() -> BookWitness {
    let mut ship = TarshishShip::depart_joppa_with(Prophet::jonah());
    let storm_started = ship.sea == SeaState::GreatTempest;
    ship.jettison_cargo();
    let cargo_did_not_calm = ship.cargo_weight == 0 && ship.sea == SeaState::GreatTempest;
    let lot_hit_jonah = ship.cast_lots() == Some("Jonah son of Amittai");
    let overboard = ship.cast_overboard();
    let ch01_ok = storm_started
        && cargo_did_not_calm
        && ship.crew.len() == 3
        && lot_hit_jonah
        && ship.sea == SeaState::Calm
        && overboard.is_some();

    let Some(prophet) = overboard else {
        return BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, false);
    };
    let mut fish = GreatFish::swallow(prophet);
    let day0_blocked = fish.vomit_onto_dry_land().is_err();
    fish.pass_day_and_night();
    let day1_blocked = fish.vomit_onto_dry_land().is_err();
    fish.pass_day_and_night();
    let day2_blocked = fish.vomit_onto_dry_land().is_err();
    let prayer = fish.pray_from_belly();
    fish.pass_day_and_night();
    let landed = fish.vomit_onto_dry_land();
    let sign = prophesy_sign_of_jonah().fulfill("Matthew 12:40");
    let ch02_ok = day0_blocked
        && day1_blocked
        && day2_blocked
        && fish.days_inside() == 3
        && fish.nights_inside() == 3
        && fish.has_prayed()
        && prayer == SALVATION_IS_OF_THE_LORD
        && landed.is_ok_and(|p| p.commissioned_to == Destination::NinevehEast)
        && sign.fulfilled_at == "Matthew 12:40";

    let mut nineveh = Nineveh::before_preaching();
    let warned = nineveh.divine_verdict()
        == Err(PendingJudgment::FortyDayOverthrow {
            days_remaining: NINEVEH_WARNING_DAYS,
        });
    nineveh.decree_sackcloth_repentance();
    let spared = nineveh.divine_verdict();
    let ch03_ok = warned && spared.is_ok_and(|s| s.population_spared == NINEVEH_COMPASSION_COUNT);

    let mut lesson = GourdLesson::prepare_shade();
    lesson.send_worm_at_dawn();
    let ch04_ok = lesson.grew_in_one_night
        && lesson.smitten_by_worm
        && lesson.god_compassion_exceeds_jonahs_pity();

    let passed = ch01_ok && ch02_ok && ch03_ok && ch04_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn storm_and_great_fish_three_day_buffer() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut ship = TarshishShip::depart_joppa_with(Prophet::jonah());
        amen!(ship.sea, SeaState::GreatTempest);
        ship.jettison_cargo();
        amen!(ship.sea, SeaState::GreatTempest);
        amen!(ship.cast_lots(), Some("Jonah son of Amittai"));
        let jonah = ship.cast_overboard().expect("Jonah cast overboard");
        amen!(ship.sea, SeaState::Calm);

        let mut fish = GreatFish::swallow(jonah);
        for expected_day in 0..SIGN_OF_JONAH_DAYS {
            amen!(fish.days_inside(), expected_day);
            amen!(fish.vomit_onto_dry_land().is_err());
            fish.pass_day_and_night();
        }
        amen!(fish.days_inside(), 3);
        amen!(fish.nights_inside(), 3);
        let rescued = fish.vomit_onto_dry_land().expect("vomited on day 3");
        amen!(rescued.name, "Jonah son of Amittai");
        amen!(fish.vomit_onto_dry_land().is_err());
    }

    #[test]
    fn nineveh_result_reversal_and_gourd_compassion() {
        let mut city = Nineveh::before_preaching();
        amen!(
            city.divine_verdict(),
            Err(PendingJudgment::FortyDayOverthrow { days_remaining: 40 })
        );

        city.decree_sackcloth_repentance();
        let verdict = city.divine_verdict().expect("repentance averts judgment");
        amen!(verdict.population_spared, 120_000);
        amen!(verdict.reference, "Jonah 3:10");

        let mut lesson = GourdLesson::prepare_shade();
        amen!(!lesson.smitten_by_worm);
        lesson.send_worm_at_dawn();
        amen!(lesson.smitten_by_worm);
        amen!(lesson.god_compassion_exceeds_jonahs_pity());
    }
}
