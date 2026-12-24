//! # Book 26: Ezekiel (48 Chapters)
//!
//! Handcrafted `#![no_std]` model of all 48 chapters of Ezekiel:
//! - Ch 1–3: Merkabah Chariot (4 faces & wheels-within-wheels), sweet-as-honey scroll, Watchman duty.
//! - Ch 4–7, 12–17, 19–24: Siege sign-acts (390 + 40 days, iron pan) and Jerusalem judgment oracles.
//! - Ch 8–11 & 43: Gradual Shekinah glory departure typestate and return through the East Gate.
//! - Ch 18 & 36: Individual soul accountability and Heart Transplant (`HeartOfStone` -> `HeartOfFlesh`).
//! - Ch 25–35 & 38–39: Seven judged nations, Good Shepherd (`DavidicThrone`), and Gog of Magog routed.
//! - Ch 37: Valley of Dry Bones resurrection pipeline (`DryBone` -> `FleshWithoutBreath` -> `LivingSoldier`)
//!   and Two Sticks (Judah + Joseph) united into one kingdom.
//! - Ch 40–48: Visionary Temple, progressive Life-giving River iterator healing the Dead Sea, and *YHWH Shammah*.

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Covenant, DavidicThrone, NewCovenantPromise, Prophecy};

pub const BOOK_ID: u8 = 26;
pub const NAME: &str = "Ezekiel";
pub const CHAPTERS: u16 = 48;
pub const PATTERN: &str = "Merkabah & Shekinah typestate / HeartOfStone->HeartOfFlesh transplant / Dry Bones pipeline / Temple River Iterator";

pub const CITY_NAME: &str = "YHWH Shammah — The LORD is there";
pub const SOUL_ACCOUNTABILITY_LAW: &str = "The soul that sinneth, it shall die";
pub const SEVEN_JUDGED_NATIONS: [&str; 7] = [
    "Ammon",
    "Moab",
    "Edom",
    "Philistia",
    "Tyre",
    "Sidon",
    "Egypt",
];

// --- Chapters 1–3: Merkabah Chariot, Sweet Scroll & Watchman Responsibility ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatureFace {
    Man,
    Lion,
    Ox,
    Eagle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WheelWithinWheel {
    pub rims_full_of_eyes: bool,
    pub turns_when_moving: bool,
    pub spirit_in_wheels: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MerkabahChariot {
    pub river: &'static str,
    pub four_faces: [CreatureFace; 4],
    pub wheels: [WheelWithinWheel; 4],
    pub sapphire_throne_above: bool,
}

impl MerkabahChariot {
    /// Ezekiel 1:1–28 — Theophanic throne-chariot seen by the river Chebar.
    pub const fn by_river_chebar() -> Self {
        let wheel = WheelWithinWheel {
            rims_full_of_eyes: true,
            turns_when_moving: false,
            spirit_in_wheels: true,
        };
        Self {
            river: "Chebar",
            four_faces: [
                CreatureFace::Man,
                CreatureFace::Lion,
                CreatureFace::Ox,
                CreatureFace::Eagle,
            ],
            wheels: [wheel; 4],
            sapphire_throne_above: true,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct PropheticScroll {
    pub contents: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EatenScroll {
    pub taste: &'static str,
    pub commissioned_to: &'static str,
}

impl PropheticScroll {
    /// Ezekiel 2:9–3:3 — Scroll of lamentations, mourning, and woe tastes sweet as honey when eaten.
    pub const fn handed_to_son_of_man() -> Self {
        Self {
            contents: "Lamentations, and mourning, and woe",
        }
    }

    pub const fn eat(self) -> EatenScroll {
        EatenScroll {
            taste: "Sweet as honey",
            commissioned_to: "House of Israel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchmanVerdict {
    WickedBearsOwnGuilt,
    RepentantLives,
    WatchmanAccountable,
}

/// Ezekiel 3:17–21 & 33:1–9 — Watchman responsibility across warning and repentance outcomes.
pub const fn check_watchman_duty(warned: bool, wicked_repented: bool) -> WatchmanVerdict {
    match (warned, wicked_repented) {
        (false, _) => WatchmanVerdict::WatchmanAccountable,
        (true, true) => WatchmanVerdict::RepentantLives,
        (true, false) => WatchmanVerdict::WickedBearsOwnGuilt,
    }
}

// --- Chapters 4–17, 19–24, 43: Siege Sign-Acts & Shekinah Glory Departure/Return ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiegeSignAct {
    pub israel_days: u16,
    pub judah_days: u16,
    pub iron_pan_wall: bool,
}

impl SiegeSignAct {
    pub const fn enacted_siege() -> Self {
        Self {
            israel_days: 390,
            judah_days: 40,
            iron_pan_wall: true,
        }
    }
    pub const fn total_bearing_days(&self) -> u16 {
        self.israel_days + self.judah_days
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HolyOfHolies;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleThreshold;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EastGate;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountOfOlives;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Departed;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DwellingForever;

#[derive(Debug, PartialEq, Eq)]
pub struct ShekinahGlory<Stage> {
    pub stages_traversed: u8,
    pub temple_abominations: u8,
    _stage: PhantomData<Stage>,
}

impl ShekinahGlory<HolyOfHolies> {
    pub const fn enthroned_between_cherubim() -> Self {
        Self {
            stages_traversed: 0,
            temple_abominations: 4,
            _stage: PhantomData,
        }
    }
    /// Ezekiel 9:3 — Glory lifts from the cherub to the threshold of the house.
    pub const fn lift_to_threshold(self) -> ShekinahGlory<TempleThreshold> {
        ShekinahGlory {
            stages_traversed: self.stages_traversed + 1,
            temple_abominations: self.temple_abominations,
            _stage: PhantomData,
        }
    }
}

impl ShekinahGlory<TempleThreshold> {
    /// Ezekiel 10:18–19 — Glory departs the threshold and stands over the east gate.
    pub const fn move_to_east_gate(self) -> ShekinahGlory<EastGate> {
        ShekinahGlory {
            stages_traversed: self.stages_traversed + 1,
            temple_abominations: self.temple_abominations,
            _stage: PhantomData,
        }
    }
}

impl ShekinahGlory<EastGate> {
    /// Ezekiel 11:23 — Glory ascends from the city onto the mountain on the east side.
    pub const fn ascend_to_mount_of_olives(self) -> ShekinahGlory<MountOfOlives> {
        ShekinahGlory {
            stages_traversed: self.stages_traversed + 1,
            temple_abominations: self.temple_abominations,
            _stage: PhantomData,
        }
    }
}

impl ShekinahGlory<MountOfOlives> {
    /// Ezekiel 11:23 — Ichabod departure complete until the restored sanctuary of Ch 43.
    pub const fn depart_from_defiled_city(self) -> ShekinahGlory<Departed> {
        ShekinahGlory {
            stages_traversed: self.stages_traversed + 1,
            temple_abominations: self.temple_abominations,
            _stage: PhantomData,
        }
    }
}

impl ShekinahGlory<Departed> {
    /// Ezekiel 43:1–5 — The glory of the God of Israel returns by way of the east gate.
    pub const fn return_through_east_gate(self) -> ShekinahGlory<DwellingForever> {
        ShekinahGlory {
            stages_traversed: self.stages_traversed + 1,
            temple_abominations: 0,
            _stage: PhantomData,
        }
    }
}

// --- Chapters 18 & 36: Individual Accountability & Heart Transplant ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoulRecord {
    pub father_was_righteous: bool,
    pub currently_righteous: bool,
    pub repented_of_past_sin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoulVerdict {
    Lives,
    DiesForOwnSin,
}

/// Ezekiel 18:2–32 — Refutes "sour grapes" fatalism; each soul stands on its own conduct.
pub const fn judge_individual_soul(record: SoulRecord) -> SoulVerdict {
    let _ = record.father_was_righteous;
    if record.currently_righteous || record.repented_of_past_sin {
        SoulVerdict::Lives
    } else {
        SoulVerdict::DiesForOwnSin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObedienceWalk {
    pub bearer: &'static str,
    pub statutes_kept: bool,
    pub spirit_within: bool,
    pub reference: &'static str,
}

/// An unregenerate heart of stone (Ezekiel 11:19, 36:26).
///
/// Only a transplanted [`HeartOfFlesh`] can walk in God's statutes; calling
/// `walk_in_statutes()` on [`HeartOfStone`] is rejected at compile time:
///
/// ```compile_fail
/// use bible_prophets::ezekiel::HeartOfStone;
///
/// let stony = HeartOfStone::unregenerate("House of Israel");
/// let _obedience = stony.walk_in_statutes();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct HeartOfStone {
    pub bearer: &'static str,
}

/// A regenerated heart of flesh indwelt by God's Spirit (Ezekiel 36:26–27).
#[derive(Debug, PartialEq, Eq)]
pub struct HeartOfFlesh {
    pub bearer: &'static str,
    pub cleansed_with_pure_water: bool,
    pub new_spirit_within: bool,
    pub covenant: Covenant<NewCovenantPromise>,
}

impl HeartOfStone {
    pub const fn unregenerate(bearer: &'static str) -> Self {
        Self { bearer }
    }

    /// Ezekiel 36:25–26 — Consumes the stony heart by value and gives a heart of flesh.
    pub const fn replace_with_heart_of_flesh(self) -> HeartOfFlesh {
        HeartOfFlesh {
            bearer: self.bearer,
            cleansed_with_pure_water: true,
            new_spirit_within: true,
            covenant: Covenant::establish("Ezekiel 36:26-27", "New Heart and New Spirit"),
        }
    }
}

impl HeartOfFlesh {
    /// Ezekiel 36:27 — Spirit-empowered obedience exclusive to the transplanted heart.
    pub const fn walk_in_statutes(&self) -> ObedienceWalk {
        ObedienceWalk {
            bearer: self.bearer,
            statutes_kept: self.new_spirit_within,
            spirit_within: self.new_spirit_within,
            reference: "Ezekiel 36:27",
        }
    }
}

// --- Chapters 34, 37–39: Good Shepherd, Valley of Dry Bones, Two Sticks & Gog ---

pub const fn good_shepherd_prophecy() -> Prophecy<DavidicThrone> {
    Prophecy::issue(
        "Ezekiel 34:23",
        "I will set up one shepherd over them, even my servant David",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GogDefeat {
    pub cleansing_months: u8,
    pub nations_know_the_lord: bool,
}

pub const fn defeat_gog_of_magog() -> GogDefeat {
    GogDefeat {
        cleansing_months: 7,
        nations_know_the_lord: true,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct DryBone {
    pub valley_id: u32,
    pub very_dry: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FleshWithoutBreath {
    pub valley_id: u32,
    pub has_sinews: bool,
    pub has_flesh_and_skin: bool,
    pub has_breath: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LivingSoldier {
    pub valley_id: u32,
    pub has_breath: bool,
    pub standing_on_feet: bool,
}

/// Ezekiel 37:4–8 — Stage 1: Dry bones receive sinews, flesh, and skin (still without breath).
pub fn prophesy_sinews_and_flesh(bones: Vec<DryBone>) -> Vec<FleshWithoutBreath> {
    bones
        .into_iter()
        .map(|b| FleshWithoutBreath {
            valley_id: b.valley_id,
            has_sinews: true,
            has_flesh_and_skin: true,
            has_breath: false,
        })
        .collect()
}

/// Ezekiel 37:9–10 — Stage 2: Prophesying to the four winds raises an exceeding great army.
pub fn prophesy_to_four_winds(bodies: Vec<FleshWithoutBreath>) -> Vec<LivingSoldier> {
    bodies
        .into_iter()
        .map(|b| LivingSoldier {
            valley_id: b.valley_id,
            has_breath: true,
            standing_on_feet: true,
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct StickOfJudah;
#[derive(Debug, PartialEq, Eq)]
pub struct StickOfJoseph;
#[derive(Debug, PartialEq, Eq)]
pub struct UnitedKingdomStick {
    pub one_nation_one_king: bool,
    pub everlasting_covenant_of_peace: bool,
}

/// Ezekiel 37:15–28 — Consumes Judah and Joseph sticks into one indivisible kingdom.
pub const fn unite_two_sticks(_judah: StickOfJudah, _joseph: StickOfJoseph) -> UnitedKingdomStick {
    UnitedKingdomStick {
        one_nation_one_king: true,
        everlasting_covenant_of_peace: true,
    }
}

// --- Chapters 40–48: Visionary Temple, Life-Giving River & YHWH Shammah ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiverDepth {
    Ankle,
    Knee,
    Waist,
    Swim,
}

/// Ezekiel 47:1–5 — Progressive river measured every 1,000 cubits from the sanctuary threshold.
#[derive(Debug, Clone, Copy)]
pub struct TempleRiverFlow {
    step: u8,
}

impl TempleRiverFlow {
    pub const fn from_sanctuary_threshold() -> Self {
        Self { step: 0 }
    }
}

impl Iterator for TempleRiverFlow {
    type Item = (u16, RiverDepth);
    fn next(&mut self) -> Option<Self::Item> {
        self.step = self.step.saturating_add(1);
        match self.step {
            1 => Some((1_000, RiverDepth::Ankle)),
            2 => Some((2_000, RiverDepth::Knee)),
            3 => Some((3_000, RiverDepth::Waist)),
            4 => Some((4_000, RiverDepth::Swim)),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct DeadSeaWater {
    pub lifeless_brine: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct HealedSea {
    pub fresh_and_teeming_with_fish: bool,
    pub healing_leaves_months: u8,
    pub salt_marshes_preserved: bool,
    pub city_name: &'static str,
}

/// Ezekiel 47:8–12 & 48:35 — Swim-depth Temple river heals the Dead Sea under *YHWH Shammah*.
pub const fn heal_dead_sea(
    _sea: DeadSeaWater,
    depth: RiverDepth,
) -> Result<HealedSea, &'static str> {
    if !matches!(depth, RiverDepth::Swim) {
        return Err("Ezekiel 47:5–8 — River heals the sea once it becomes waters to swim in");
    }
    Ok(HealedSea {
        fresh_and_teeming_with_fish: true,
        healing_leaves_months: 12,
        salt_marshes_preserved: true,
        city_name: CITY_NAME,
    })
}

pub fn execute() -> BookWitness {
    let chariot = MerkabahChariot::by_river_chebar();
    let scroll = PropheticScroll::handed_to_son_of_man().eat();
    let siege = SiegeSignAct::enacted_siege();
    let returned = ShekinahGlory::enthroned_between_cherubim()
        .lift_to_threshold()
        .move_to_east_gate()
        .ascend_to_mount_of_olives()
        .depart_from_defiled_city()
        .return_through_east_gate();
    let heart = HeartOfStone::unregenerate("House of Israel").replace_with_heart_of_flesh();
    let obedience = heart.walk_in_statutes();
    let shepherd = good_shepherd_prophecy();
    let gog = defeat_gog_of_magog();

    let bones = vec![
        DryBone {
            valley_id: 1,
            very_dry: true,
        },
        DryBone {
            valley_id: 2,
            very_dry: true,
        },
        DryBone {
            valley_id: 3,
            very_dry: true,
        },
    ];
    let bodies = prophesy_sinews_and_flesh(bones);
    let stage1_ok = bodies.len() == 3 && bodies.iter().all(|b| b.has_sinews && !b.has_breath);
    let army = prophesy_to_four_winds(bodies);
    let stage2_ok = army.len() == 3 && army.iter().all(|s| s.has_breath && s.standing_on_feet);
    let united = unite_two_sticks(StickOfJudah, StickOfJoseph);
    let flow: Vec<(u16, RiverDepth)> = TempleRiverFlow::from_sanctuary_threshold().collect();
    let healed = heal_dead_sea(
        DeadSeaWater {
            lifeless_brine: true,
        },
        RiverDepth::Swim,
    );

    let passed = chariot.sapphire_throne_above
        && chariot
            .wheels
            .iter()
            .all(|w| w.rims_full_of_eyes && !w.turns_when_moving)
        && scroll.taste == "Sweet as honey"
        && check_watchman_duty(true, true) == WatchmanVerdict::RepentantLives
        && check_watchman_duty(true, false) == WatchmanVerdict::WickedBearsOwnGuilt
        && check_watchman_duty(false, false) == WatchmanVerdict::WatchmanAccountable
        && siege.total_bearing_days() == 430
        && returned.stages_traversed == 5
        && returned.temple_abominations == 0
        && SEVEN_JUDGED_NATIONS.contains(&"Tyre")
        && judge_individual_soul(SoulRecord {
            father_was_righteous: false,
            currently_righteous: true,
            repented_of_past_sin: false,
        }) == SoulVerdict::Lives
        && judge_individual_soul(SoulRecord {
            father_was_righteous: true,
            currently_righteous: false,
            repented_of_past_sin: false,
        }) == SoulVerdict::DiesForOwnSin
        && obedience.statutes_kept
        && shepherd.issued_at == "Ezekiel 34:23"
        && gog.cleansing_months == 7
        && stage1_ok
        && stage2_ok
        && united.one_nation_one_king
        && flow
            == vec![
                (1_000, RiverDepth::Ankle),
                (2_000, RiverDepth::Knee),
                (3_000, RiverDepth::Waist),
                (4_000, RiverDepth::Swim),
            ]
        && healed.is_ok_and(|s| s.fresh_and_teeming_with_fish && s.city_name == CITY_NAME);

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn ezekiel_witness_and_heart_transplant() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        let flesh = HeartOfStone::unregenerate("Exiles").replace_with_heart_of_flesh();
        amen!(flesh.cleansed_with_pure_water);
        amen!(flesh.new_spirit_within);
        let walk = flesh.walk_in_statutes();
        amen!(walk.statutes_kept);
        amen!(walk.reference, "Ezekiel 36:27");
    }

    #[test]
    fn accountability_watchman_and_river_edge_cases() {
        amen!(
            check_watchman_duty(false, true),
            WatchmanVerdict::WatchmanAccountable
        );
        amen!(
            judge_individual_soul(SoulRecord {
                father_was_righteous: false,
                currently_righteous: false,
                repented_of_past_sin: true
            }),
            SoulVerdict::Lives
        );
        amen!(SOUL_ACCOUNTABILITY_LAW.contains("sinneth"));
        amen!(prophesy_to_four_winds(prophesy_sinews_and_flesh(Vec::new())).is_empty());
        amen!(
            heal_dead_sea(
                DeadSeaWater {
                    lifeless_brine: true
                },
                RiverDepth::Waist
            )
            .is_err()
        );
        let sea = heal_dead_sea(
            DeadSeaWater {
                lifeless_brine: true,
            },
            RiverDepth::Swim,
        )
        .expect("swim-depth heals Dead Sea");
        amen!(sea.healing_leaves_months, 12);
        amen!(sea.salt_marshes_preserved);
        amen!(sea.city_name, "YHWH Shammah — The LORD is there");
    }
}
