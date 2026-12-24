//! # Book 6: Joshua (24 Chapters)
//!
//! Conquest, covenant faithfulness, and tribal inheritance in Canaan:
//! - Ch 1–4: Commissioning, flooded Jordan crossed on dry ground, and 12 Gilgal memorial stones.
//! - Ch 2, 5–6: Rahab's [`ScarletCordBound`] preservation, Captain of the LORD's Host,
//!   and the 13-lap [`JerichoSiege`] typestate (`6 * 1 + 7 = 13` + shout -> walls collapse).
//! - Ch 7–8: Achan's hidden wedge causing Ai defeat, Valley of Achor purge, and Ai victory.
//! - Ch 9–12: Gibeonite treaty, sun halted at Gibeon (`core::time::Duration::ZERO`), 31 kings.
//! - Ch 13–22: 12-tribe allotment, Caleb's Hebron at age 85, Levi's inheritance in the LORD
//!   (48 cities, 6 Cities of Refuge), and Altar of Witness (`Ed`).
//! - Ch 23–24: Shechem household vow and [`bury_josephs_bones_at_shechem`] (Josh 24:32).

use core::marker::PhantomData;
use core::time::Duration;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 6;
pub const NAME: &str = "Joshua";
pub const CHAPTERS: u16 = 24;
pub const PATTERN: &str = "13-lap Jericho typestate / ScarletCord preservation / Duration::ZERO sun standstill / 12-tribe allotment / JosephBonesPromise fulfillment";

/// Joshua 24:15 — Covenant resolution proclaimed at Shechem.
pub const HOUSEHOLD_COVENANT_VOW: &str = "As for me and my house, we will serve the LORD";

/// Joshua 20:7-8 — Six Cities of Refuge appointed across Canaan and Gilead.
pub const CITIES_OF_REFUGE: [&str; 6] = ["Kedesh", "Shechem", "Hebron", "Bezer", "Ramoth", "Golan"];

/// Twelve landed tribal portions represented by the Gilgal memorial stones (Joshua 4:2-9).
pub const TWELVE_LANDED_TRIBES: [&str; 12] = [
    "Reuben", "Simeon", "Judah", "Issachar", "Zebulun", "Benjamin", "Dan", "Naphtali", "Gad",
    "Asher", "Ephraim", "Manasseh",
];

// --- Ch 1 & 3-4: Commissioning, Crossing Jordan on Dry Ground, & 12 Gilgal Stones ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JordanState {
    FloodBanks,
    HeapedAtAdam,
    DryRiverbed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemorialStone {
    pub tribe: &'static str,
    pub monument_site: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct JordanCrossing {
    pub strong_and_courageous: bool,
    pub upstream_waters: JordanState,
    pub crossing_bed: JordanState,
    pub gilgal_stones: [MemorialStone; 12],
}

/// Joshua 1 & 3:14-4:20 — Flooded Jordan heaps up at Adam once Ark-bearing priests step in,
/// yielding dry passage and twelve Gilgal memorial stones.
pub fn cross_jordan_on_dry_ground(
    ark_priests_stepped_in: bool,
) -> Result<JordanCrossing, &'static str> {
    if !ark_priests_stepped_in {
        return Err("Jordan overflows harvest banks until the priests bearing the Ark enter");
    }
    let gilgal_stones = core::array::from_fn(|i| MemorialStone {
        tribe: TWELVE_LANDED_TRIBES[i],
        monument_site: "Gilgal",
    });
    Ok(JordanCrossing {
        strong_and_courageous: true,
        upstream_waters: JordanState::HeapedAtAdam,
        crossing_bed: JordanState::DryRiverbed,
        gilgal_stones,
    })
}

// --- Ch 2, 5, & 6: Rahab's Scarlet Cord, Captain of the Host, & Jericho 13-Lap Typestate ---

#[derive(Debug, PartialEq, Eq)]
pub struct Unbound;
#[derive(Debug, PartialEq, Eq)]
pub struct ScarletCordBound;

/// Joshua 2:1-21 — Rahab hides two spies under flax and binds the scarlet cord in her window.
#[derive(Debug, PartialEq, Eq)]
pub struct RahabHouse<State> {
    pub spies_hidden: u8,
    pub family_gathered_inside: bool,
    _state: PhantomData<State>,
}

impl RahabHouse<Unbound> {
    pub const fn hide_two_spies() -> Self {
        Self {
            spies_hidden: 2,
            family_gathered_inside: true,
            _state: PhantomData,
        }
    }
    pub const fn bind_scarlet_cord(self) -> RahabHouse<ScarletCordBound> {
        RahabHouse {
            spies_hidden: self.spies_hidden,
            family_gathered_inside: self.family_gathered_inside,
            _state: PhantomData,
        }
    }
}

impl RahabHouse<ScarletCordBound> {
    pub const fn is_preserved(&self) -> bool {
        self.spies_hidden == 2 && self.family_gathered_inside
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostAllegiance {
    ForIsrael,
    ForAdversaries,
    CaptainOfTheLordsHost,
}

/// Joshua 5:13-15 — Captain of the LORD's host commands Joshua to loose his shoe on holy ground.
pub const fn encounter_captain_at_jericho() -> (HostAllegiance, bool) {
    (HostAllegiance::CaptainOfTheLordsHost, true)
}

#[derive(Debug, PartialEq, Eq)]
pub struct SealedCity;
#[derive(Debug, PartialEq, Eq)]
pub struct SixDaysMarched;
#[derive(Debug, PartialEq, Eq)]
pub struct ThirteenLapsCompleted;

#[derive(Debug, PartialEq, Eq)]
pub struct JerichoConquest {
    pub total_days: u8,
    pub total_laps: u8,
    pub walls_collapsed_flat: bool,
    pub rahab_preserved: bool,
    pub city_devoted_to_lord: bool,
}

/// Joshua 6:1-25 — Typestate enforcing Jericho's 13-lap march (`6 * 1 + 7 = 13`).
///
/// Calling `blast_horns_and_shout` before all thirteen circuits are completed fails to compile:
///
/// ```compile_fail
/// use bible_history::joshua::{JerichoSiege, RahabHouse};
///
/// let rahab = RahabHouse::hide_two_spies().bind_scarlet_cord();
/// let _premature = JerichoSiege::encamp().blast_horns_and_shout(rahab);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct JerichoSiege<State> {
    days_elapsed: u8,
    total_laps: u8,
    priests_with_ram_horns: u8,
    _state: PhantomData<State>,
}

impl<State> JerichoSiege<State> {
    pub const fn days_elapsed(&self) -> u8 {
        self.days_elapsed
    }
    pub const fn total_laps(&self) -> u8 {
        self.total_laps
    }

    fn advance_state<Next>(self) -> JerichoSiege<Next> {
        JerichoSiege {
            days_elapsed: self.days_elapsed,
            total_laps: self.total_laps,
            priests_with_ram_horns: self.priests_with_ram_horns,
            _state: PhantomData,
        }
    }
}

impl JerichoSiege<SealedCity> {
    pub const fn encamp() -> Self {
        Self {
            days_elapsed: 0,
            total_laps: 0,
            priests_with_ram_horns: 7,
            _state: PhantomData,
        }
    }
    /// Joshua 6:3, 14 — Six silent days, one circuit each day (`6 * 1 = 6`).
    pub fn march_six_silent_days(mut self) -> JerichoSiege<SixDaysMarched> {
        for _ in 0..6 {
            self.days_elapsed += 1;
            self.total_laps += 1;
        }
        self.advance_state()
    }
}

impl JerichoSiege<SixDaysMarched> {
    /// Joshua 6:4, 15 — Seventh day: compass Jericho seven times (`6 + 7 = 13`).
    pub fn march_seventh_day_seven_times(mut self) -> JerichoSiege<ThirteenLapsCompleted> {
        self.days_elapsed += 1;
        for _ in 0..7 {
            self.total_laps += 1;
        }
        self.advance_state()
    }
}

impl JerichoSiege<ThirteenLapsCompleted> {
    /// Joshua 6:20-25 — Ram's horn blast and shout collapse the walls flat while sparing Rahab.
    pub fn blast_horns_and_shout(self, rahab: RahabHouse<ScarletCordBound>) -> JerichoConquest {
        assert_eq!(
            (
                self.days_elapsed,
                self.total_laps,
                self.priests_with_ram_horns
            ),
            (7, 13, 7)
        );
        JerichoConquest {
            total_days: self.days_elapsed,
            total_laps: self.total_laps,
            walls_collapsed_flat: true,
            rahab_preserved: rahab.is_preserved(),
            city_devoted_to_lord: true,
        }
    }
}

// --- Ch 7-8: Achan's Hidden Wedge -> Ai Defeat -> Achor Purge -> Ai Victory ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StolenHerem {
    pub babylonish_garment: bool,
    pub silver_shekels: u16,
    pub gold_wedge_shekels: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiDefeat {
    pub culprit: &'static str,
    pub casualties: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiVictory {
    pub ambush_deployed: bool,
    pub spear_stretched_out: bool,
    pub ebal_altar_erected: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct IsraelCamp {
    hidden_ban: Option<(&'static str, StolenHerem)>,
    pub achor_purged: bool,
}

impl IsraelCamp {
    /// Joshua 7:21 — Achan conceals a Babylonish garment, 200 silver shekels, and a 50-shekel gold wedge.
    pub const fn with_achans_wedge() -> Self {
        Self {
            hidden_ban: Some((
                "Achan son of Carmi",
                StolenHerem {
                    babylonish_garment: true,
                    silver_shekels: 200,
                    gold_wedge_shekels: 50,
                },
            )),
            achor_purged: false,
        }
    }
    pub const fn is_sanctified(&self) -> bool {
        self.hidden_ban.is_none()
    }

    /// Joshua 7:4-5 & 8:1-35 — Devoted spoil causes defeat at Ai (36 slain); purging restores victory.
    pub fn march_against_ai(&self) -> Result<AiVictory, AiDefeat> {
        if let Some((culprit, _)) = self.hidden_ban {
            return Err(AiDefeat {
                culprit,
                casualties: 36,
            });
        }
        Ok(AiVictory {
            ambush_deployed: true,
            spear_stretched_out: true,
            ebal_altar_erected: true,
        })
    }

    /// Joshua 7:16-26 — Lot narrows Judah -> Zerahites -> Zabdi -> Achan and purges the Valley of Achor.
    pub fn expose_and_purge_at_achor(&mut self) -> Option<(&'static str, StolenHerem)> {
        let removed = self.hidden_ban.take()?;
        self.achor_purged = true;
        Some(removed)
    }
}

// --- Ch 9-12: Gibeonite Oath, Sun Standstill (`Duration::ZERO`), & 31 Conquered Kings ---

/// Joshua 10:12-14 — "Sun, stand thou still upon Gibeon; and thou, Moon, in the valley of Ajalon."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunStandStill {
    pub sun_over: &'static str,
    pub moon_over: &'static str,
    pub solar_drift: Duration,
    pub gibeonite_oath_honored: bool,
    pub conquered_kings_count: u8,
}

impl SunStandStill {
    pub const fn command_at_gibeon() -> Self {
        Self {
            sun_over: "Gibeon",
            moon_over: "Valley of Ajalon",
            solar_drift: Duration::ZERO,
            gibeonite_oath_honored: true,
            conquered_kings_count: 31,
        }
    }
    pub const fn is_halted(&self) -> bool {
        self.solar_drift.is_zero()
    }
}

// --- Ch 13-22: 12-Tribe Land Allotment, Caleb's Hebron (Age 85), Levi, & Altar of Witness ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JordanBank {
    East,
    West,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TribalInheritance {
    Territory {
        tribe: &'static str,
        region: &'static str,
        bank: JordanBank,
    },
    TheLordIsTheirInheritance {
        tribe: &'static str,
        levitical_cities: u8,
        refuge_cities: &'static [&'static str; 6],
    },
}

const fn lot(tribe: &'static str, region: &'static str, bank: JordanBank) -> TribalInheritance {
    TribalInheritance::Territory {
        tribe,
        region,
        bank,
    }
}

/// Joshua 13-21 — Twelve landed tribal territories plus Levi's inheritance in the LORD Himself.
pub const ALLOTMENTS: [TribalInheritance; 13] = [
    lot("Reuben", "Medeba to Arnon", JordanBank::East),
    lot("Gad", "Gilead and Jabbok", JordanBank::East),
    lot("Manasseh", "Bashan and central hills", JordanBank::East),
    lot("Judah", "Negev and Hebron hills", JordanBank::West),
    lot("Simeon", "Beersheba within Judah", JordanBank::West),
    lot("Benjamin", "Jericho and Bethel ridge", JordanBank::West),
    lot("Ephraim", "Shiloh central highlands", JordanBank::West),
    lot("Zebulun", "Jezreel valley northward", JordanBank::West),
    lot("Issachar", "Jezreel to Mount Tabor", JordanBank::West),
    lot("Asher", "Carmel northward coast", JordanBank::West),
    lot("Naphtali", "Upper Galilee and Chinnereth", JordanBank::West),
    lot("Dan", "Zorah, Eshtaol, and Leshem", JordanBank::West),
    TribalInheritance::TheLordIsTheirInheritance {
        tribe: "Levi",
        levitical_cities: 48,
        refuge_cities: &CITIES_OF_REFUGE,
    },
];

pub fn allotment_for(tribe: &str) -> Option<TribalInheritance> {
    for entry in ALLOTMENTS {
        let name = match entry {
            TribalInheritance::Territory { tribe: t, .. }
            | TribalInheritance::TheLordIsTheirInheritance { tribe: t, .. } => t,
        };
        if name == tribe {
            return Some(entry);
        }
    }
    None
}

/// Joshua 14:6-15 & 22:10-34 — Caleb claims Hebron at age 85; eastern tribes build witness altar `Ed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalebHebronClaim {
    pub claimant: &'static str,
    pub age_years: u8,
    pub wholly_followed_lord: bool,
    pub inheritance: &'static str,
    pub eastern_witness_altar: &'static str,
}

impl CalebHebronClaim {
    pub const fn claim_this_mountain() -> Self {
        Self {
            claimant: "Caleb son of Jephunneh",
            age_years: 85,
            wholly_followed_lord: true,
            inheritance: "Hebron",
            eastern_witness_altar: "Ed",
        }
    }
}

// --- Ch 23-24: Shechem Household Vow & Joseph's Bones Cross-Bible Fulfillment ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseholdAllegiance {
    ServeTheLord,
    GodsBeyondTheFlood,
    GodsOfAmorites,
}

pub const fn choose_whom_ye_will_serve(
    choice: HouseholdAllegiance,
) -> Result<&'static str, &'static str> {
    match choice {
        HouseholdAllegiance::ServeTheLord => Ok(HOUSEHOLD_COVENANT_VOW),
        HouseholdAllegiance::GodsBeyondTheFlood | HouseholdAllegiance::GodsOfAmorites => {
            Err("Put away strange gods; ye cannot serve the LORD and idols (Joshua 24:19)")
        }
    }
}

/// Joshua 24:32 — Fulfills Genesis 50:25 (`Prophecy<JosephBonesPromise>`) at Shechem.
pub const fn bury_josephs_bones_at_shechem(
    promise: bible_core::Prophecy<bible_core::JosephBonesPromise>,
) -> bible_core::Fulfilled<bible_core::JosephBonesPromise> {
    promise.fulfill("Joshua 24:32")
}

/// Executes and verifies the complete 24-chapter Joshua witness.
pub fn execute() -> BookWitness {
    let jordan_ok = cross_jordan_on_dry_ground(false).is_err()
        && cross_jordan_on_dry_ground(true).is_ok_and(|j| {
            j.strong_and_courageous
                && j.upstream_waters == JordanState::HeapedAtAdam
                && j.crossing_bed == JordanState::DryRiverbed
                && j.gilgal_stones.len() == 12
                && j.gilgal_stones[0].monument_site == "Gilgal"
        });

    let (captain, holy_ground) = encounter_captain_at_jericho();
    let jericho = JerichoSiege::encamp()
        .march_six_silent_days()
        .march_seventh_day_seven_times()
        .blast_horns_and_shout(RahabHouse::hide_two_spies().bind_scarlet_cord());
    let jericho_ok = captain == HostAllegiance::CaptainOfTheLordsHost
        && holy_ground
        && jericho.total_days == 7
        && jericho.total_laps == 13
        && jericho.walls_collapsed_flat
        && jericho.rahab_preserved
        && jericho.city_devoted_to_lord;

    let mut camp = IsraelCamp::with_achans_wedge();
    let ai_ok = camp.march_against_ai().is_err_and(|e| e.casualties == 36)
        && camp
            .expose_and_purge_at_achor()
            .is_some_and(|(_, item)| item.gold_wedge_shekels == 50)
        && camp.is_sanctified()
        && camp.achor_purged
        && camp
            .march_against_ai()
            .is_ok_and(|v| v.ambush_deployed && v.ebal_altar_erected);

    let sun = SunStandStill::command_at_gibeon();
    let caleb = CalebHebronClaim::claim_this_mountain();
    let land_ok = sun.is_halted()
        && sun.solar_drift == Duration::ZERO
        && sun.gibeonite_oath_honored
        && sun.conquered_kings_count == 31
        && ALLOTMENTS.len() == 13
        && caleb.age_years == 85
        && caleb.inheritance == "Hebron"
        && matches!(
            allotment_for("Levi"),
            Some(TribalInheritance::TheLordIsTheirInheritance {
                levitical_cities: 48,
                ..
            })
        );

    let vow_ok = choose_whom_ye_will_serve(HouseholdAllegiance::ServeTheLord)
        == Ok(HOUSEHOLD_COVENANT_VOW)
        && choose_whom_ye_will_serve(HouseholdAllegiance::GodsOfAmorites).is_err();

    let oath = bible_core::Prophecy::<bible_core::JosephBonesPromise>::issue(
        "Genesis 50:25",
        "Carry up my bones",
    );
    let buried = bury_josephs_bones_at_shechem(oath);
    let bones_ok = buried.issued_at == "Genesis 50:25" && buried.fulfilled_at == "Joshua 24:32";

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        jordan_ok && jericho_ok && ai_ok && land_ok && vow_ok && bones_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn joshua_witness_and_jericho_thirteen_laps() {
        let w = execute();
        amen!(w.passed);
        amen!(w.id, BOOK_ID);
        amen!(w.name, NAME);
        amen!(w.chapters_modeled, CHAPTERS);

        let six = JerichoSiege::encamp().march_six_silent_days();
        amen!(six.days_elapsed(), 6);
        amen!(six.total_laps(), 6);
        let ready = six.march_seventh_day_seven_times();
        amen!(ready.days_elapsed(), 7);
        amen!(ready.total_laps(), 13);
        let conquest =
            ready.blast_horns_and_shout(RahabHouse::hide_two_spies().bind_scarlet_cord());
        amen!(conquest.walls_collapsed_flat);
        amen!(conquest.rahab_preserved);
    }

    #[test]
    fn achan_purge_sun_standstill_and_joseph_bones() {
        let mut camp = IsraelCamp::with_achans_wedge();
        amen!(!camp.is_sanctified());
        amen!(camp.march_against_ai().is_err());
        let (culprit, loot) = camp.expose_and_purge_at_achor().expect("Achan exposed");
        amen!(culprit, "Achan son of Carmi");
        amen!(loot.silver_shekels, 200);
        amen!(loot.gold_wedge_shekels, 50);
        amen!(camp.expose_and_purge_at_achor().is_none());
        amen!(camp.march_against_ai().is_ok());

        let sun = SunStandStill::command_at_gibeon();
        amen!(sun.solar_drift, Duration::ZERO);
        amen!(sun.is_halted());
        amen!(allotment_for("Unknown").is_none());
        amen!(CITIES_OF_REFUGE.contains(&"Hebron"));

        let oath = bible_core::Prophecy::<bible_core::JosephBonesPromise>::issue(
            "Genesis 50:25",
            "Carry up my bones",
        );
        amen!(
            bury_josephs_bones_at_shechem(oath).fulfilled_at,
            "Joshua 24:32"
        );
    }
}
