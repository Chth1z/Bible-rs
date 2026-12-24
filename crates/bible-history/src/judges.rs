//! # Book 7: Judges (21 Chapters)
//!
//! Israel's tragic spiral between Joshua and the monarchy:
//! - Ch 1–2: Incomplete conquest and the cyclic apostasy state machine
//!   (`Sin -> Oppression -> CryOut -> Deliverer -> Rest -> Sin`).
//! - Ch 3: Othniel, left-handed [`EhudMission`], and Shamgar's ox goad.
//! - Ch 4–5: [`Deborah`] (prophetess and judge), Barak's hesitation, and Jael's victory.
//! - Ch 6–8: Gideon's [`TwofoldFleeceSign`], `32_000 -> 10_000 -> 300` iterator filter,
//!   and 300 night-raid kits (trumpets, empty pitchers, torches).
//! - Ch 9–12: Abimelech's bramble kingdom, Jephthah's deliverance & rash vow, and Shibboleth.
//! - Ch 13–16: [`Samson`]'s `Option<NaziriteHair>` strength invariant and Dagon pillars collapse.
//! - Ch 17–21: Fourfold moral anarchy appendix under [`ANARCHY_REFRAIN`].

use alloc::vec::Vec;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 7;
pub const NAME: &str = "Judges";
pub const CHAPTERS: u16 = 21;
pub const PATTERN: &str = "Cyclic apostasy state machine / Iterator 32000->10000->300 filter / Option<NaziriteHair> invariant / Moral anarchy refrain";

/// Judges 17:6; 21:25 — Refrain summarizing Israel's moral anarchy without a king.
pub const ANARCHY_REFRAIN: &str =
    "In those days there was no king in Israel: every man did that which was right in his own eyes";

// --- Ch 1-2: Cyclic Apostasy State Machine (Sin -> Oppression -> CryOut -> Deliverer -> Rest -> Sin) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApostasyStage {
    Sin,
    Oppression,
    CryOut,
    Deliverer,
    Rest,
}

impl ApostasyStage {
    /// Strict five-step cycle established in Judges 2:11-19.
    pub const fn next(self) -> Self {
        match self {
            Self::Sin => Self::Oppression,
            Self::Oppression => Self::CryOut,
            Self::CryOut => Self::Deliverer,
            Self::Deliverer => Self::Rest,
            Self::Rest => Self::Sin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApostasyCycle {
    stage: ApostasyStage,
    completed_cycles: u8,
    total_rest_years: u16,
}

impl Default for ApostasyCycle {
    fn default() -> Self {
        Self::new()
    }
}

impl ApostasyCycle {
    pub const fn new() -> Self {
        Self {
            stage: ApostasyStage::Sin,
            completed_cycles: 0,
            total_rest_years: 0,
        }
    }
    pub const fn stage(&self) -> ApostasyStage {
        self.stage
    }
    pub const fn completed_cycles(&self) -> u8 {
        self.completed_cycles
    }
    pub const fn total_rest_years(&self) -> u16 {
        self.total_rest_years
    }

    pub fn advance(&mut self) -> ApostasyStage {
        self.stage = self.stage.next();
        self.stage
    }

    /// Executes one full historical cycle from `Sin` through `Rest` and back to `Sin`.
    pub fn complete_cycle(&mut self, rest_years: u16) -> Result<ApostasyStage, &'static str> {
        if self.stage != ApostasyStage::Sin {
            return Err("Cycle must begin at ApostasyStage::Sin");
        }
        let ring = [
            ApostasyStage::Oppression,
            ApostasyStage::CryOut,
            ApostasyStage::Deliverer,
            ApostasyStage::Rest,
            ApostasyStage::Sin,
        ];
        for expected in ring {
            if self.advance() != expected {
                return Err("Unexpected apostasy transition");
            }
        }
        self.completed_cycles += 1;
        self.total_rest_years += rest_years;
        Ok(self.stage)
    }
}

// --- Ch 3: Othniel, Left-Handed Ehud, & Shamgar ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handedness {
    RightHanded,
    LeftHanded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EhudMission {
    pub tribe: &'static str,
    pub handedness: Handedness,
    pub dagger_side: &'static str,
    pub double_edged: bool,
    pub years_of_rest: u16,
}

impl EhudMission {
    /// Judges 3:15-30 — Left-handed Ehud conceals a cubit dagger on his right thigh.
    pub const fn ehud_of_benjamin() -> Self {
        Self {
            tribe: "Benjamin",
            handedness: Handedness::LeftHanded,
            dagger_side: "right thigh",
            double_edged: true,
            years_of_rest: 80,
        }
    }
    pub const fn bypasses_right_hand_search(&self) -> bool {
        matches!(self.handedness, Handedness::LeftHanded) && self.double_edged
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarlyJudge {
    pub name: &'static str,
    pub adversary: &'static str,
    pub years_rest: u16,
    pub hallmark: &'static str,
}

pub const EARLY_JUDGES: [EarlyJudge; 2] = [
    EarlyJudge {
        name: "Othniel",
        adversary: "Chushan-rishathaim",
        years_rest: 40,
        hallmark: "Spirit of the LORD",
    },
    EarlyJudge {
        name: "Shamgar",
        adversary: "600 Philistines",
        years_rest: 0,
        hallmark: "Ox goad",
    },
];

// --- Ch 4-5: Deborah (Prophetess & Judge), Barak, & Jael ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deborah {
    pub is_prophetess: bool,
    pub is_judge: bool,
    pub court_location: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaborVictory {
    pub iron_chariots_routed: u16,
    pub sisera_slain_by: &'static str,
    pub song_of_deborah: bool,
    pub years_of_rest: u16,
}

impl Deborah {
    pub const fn beneath_palm_tree() -> Self {
        Self {
            is_prophetess: true,
            is_judge: true,
            court_location: "Palm tree of Deborah in Mount Ephraim",
        }
    }
    /// Judges 4:8-9, 21 — Barak's insistence transfers the glory of Sisera's defeat to Jael.
    pub const fn lead_with_barak(&self, barak_insists: bool) -> TaborVictory {
        let victor = if barak_insists {
            "Jael wife of Heber (tent nail)"
        } else {
            "Barak son of Abinoam"
        };
        TaborVictory {
            iron_chariots_routed: 900,
            sisera_slain_by: victor,
            song_of_deborah: true,
            years_of_rest: 40,
        }
    }
}

// --- Ch 6-8: Gideon's Twofold Fleece Sign & 32,000 -> 10,000 -> 300 Iterator Filter ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleeceNight {
    pub fleece_wet: bool,
    pub ground_wet: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwofoldFleeceSign {
    pub night_one: FleeceNight,
    pub night_two: FleeceNight,
}

impl TwofoldFleeceSign {
    pub const fn requested_by_gideon() -> Self {
        Self {
            night_one: FleeceNight {
                fleece_wet: true,
                ground_wet: false,
            },
            night_two: FleeceNight {
                fleece_wet: false,
                ground_wet: true,
            },
        }
    }
    pub const fn is_confirmed(&self) -> bool {
        (self.night_one.fleece_wet && !self.night_one.ground_wet)
            && (!self.night_two.fleece_wet && self.night_two.ground_wet)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrinkingPosture {
    BowedOnKnees,
    LappedFromHand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsraeliteVolunteer {
    pub id: u32,
    pub fearful: bool,
    pub drinking: DrinkingPosture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GideonRaidKit {
    pub trumpet: bool,
    pub empty_pitcher: bool,
    pub torch_inside: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MidianiteCampaign {
    pub initial_muster: usize,
    pub after_fear_filter: usize,
    pub three_hundred_kits: Vec<GideonRaidKit>,
    pub companies: usize,
}

fn classify_volunteer(id: u32) -> IsraeliteVolunteer {
    IsraeliteVolunteer {
        id,
        fearful: id < 22_000,
        drinking: if id >= 31_700 {
            DrinkingPosture::LappedFromHand
        } else {
            DrinkingPosture::BowedOnKnees
        },
    }
}

/// Judges 7:2-20 — Iterator filter reducing 32,000 -> 10,000 -> 300 lappers with trumpets,
/// empty pitchers, and torches in three companies of 100.
pub fn muster_and_filter_gideons_army() -> MidianiteCampaign {
    let initial_muster = (0..32_000u32).map(classify_volunteer).count();
    let after_fear_filter = (0..32_000u32)
        .map(classify_volunteer)
        .filter(|w| !w.fearful)
        .count();
    let three_hundred_kits: Vec<GideonRaidKit> = (0..32_000u32)
        .map(classify_volunteer)
        .filter(|w| !w.fearful)
        .filter(|w| w.drinking == DrinkingPosture::LappedFromHand)
        .map(|_| GideonRaidKit {
            trumpet: true,
            empty_pitcher: true,
            torch_inside: true,
        })
        .collect();
    MidianiteCampaign {
        initial_muster,
        after_fear_filter,
        three_hundred_kits,
        companies: 3,
    }
}

// --- Ch 9-12: Abimelech's Bramble & Jephthah's Vow + Shibboleth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JephthahCampaign {
    pub abimelech_bramble_judged: bool,
    pub ammon_defeated: bool,
    pub rash_vow_fulfilled: bool,
    pub years_judged: u8,
}

impl JephthahCampaign {
    pub const fn gileadite_deliverance() -> Self {
        Self {
            abimelech_bramble_judged: true,
            ammon_defeated: true,
            rash_vow_fulfilled: true,
            years_judged: 6,
        }
    }
}

/// Judges 12:5-6 — Jordan ford dialect test distinguishing Gileadites from Ephraimites.
pub fn passes_shibboleth_ford(word: &str) -> bool {
    word == "Shibboleth"
}

// --- Ch 13-16: Samson's `Option<NaziriteHair>` Strength Invariant & Dagon Pillars ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NaziriteHair {
    pub seven_locks: u8,
    pub regrown: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamsonStrength {
    Supernatural,
    WeakAsAnyOtherMan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DagonTempleCollapse {
    pub pillars_pushed: u8,
    pub slain_at_death_exceeded_life: bool,
    pub reference: &'static str,
}

/// Judges 13-16 — Samson's supernatural strength is governed directly by `Option<NaziriteHair>`.
#[derive(Debug, PartialEq, Eq)]
pub struct Samson {
    hair: Option<NaziriteHair>,
    pub eyes_intact: bool,
    pub spirit_upon_him: bool,
    pub jawbone_slain: u16,
}

impl Samson {
    pub const fn nazirite_from_womb() -> Self {
        Self {
            hair: Some(NaziriteHair {
                seven_locks: 7,
                regrown: false,
            }),
            eyes_intact: true,
            spirit_upon_him: true,
            jawbone_slain: 1000,
        }
    }
    pub const fn strength(&self) -> SamsonStrength {
        if self.hair.is_some() {
            SamsonStrength::Supernatural
        } else {
            SamsonStrength::WeakAsAnyOtherMan
        }
    }
    pub const fn hair(&self) -> Option<NaziriteHair> {
        self.hair
    }

    /// Judges 16:19-20 — Delilah shaves the seven locks; the LORD departs.
    pub fn shave_seven_locks(&mut self) -> Option<NaziriteHair> {
        self.spirit_upon_him = false;
        self.hair.take()
    }
    /// Judges 16:7-21 — Philistines cannot bind Samson until his Nazirite hair is `None`.
    pub fn capture_and_blind_at_gaza(&mut self) -> bool {
        if self.hair.is_some() {
            return false;
        }
        self.eyes_intact = false;
        true
    }
    /// Judges 16:22, 28 — Hair regrows in Gaza prison and Samson cries to the LORD once more.
    pub fn regrow_hair_and_pray(&mut self) {
        self.hair = Some(NaziriteHair {
            seven_locks: 7,
            regrown: true,
        });
        self.spirit_upon_him = true;
    }
    /// Judges 16:29-30 — Consumes Samson by value, collapsing Dagon's two central pillars.
    pub fn topple_dagon_pillars(self) -> Result<DagonTempleCollapse, &'static str> {
        if self.hair.is_none() || !self.spirit_upon_him {
            return Err("Without the Nazirite vow and the Spirit of the LORD, the pillars hold");
        }
        Ok(DagonTempleCollapse {
            pillars_pushed: 2,
            slain_at_death_exceeded_life: true,
            reference: "Judges 16:29-30",
        })
    }
}

// --- Ch 17-21: Moral Anarchy Appendix ("No King in Israel") ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnarchyEpisode {
    MicahsShrineCh17,
    DaniteIdolatryCh18,
    GibeahAtrocityCh19,
    BenjaminCivilWarCh20To21,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreMonarchyAnarchy {
    pub king_in_israel: Option<&'static str>,
    pub episodes: [AnarchyEpisode; 4],
}

impl PreMonarchyAnarchy {
    pub const fn closing_chapters() -> Self {
        Self {
            king_in_israel: None,
            episodes: [
                AnarchyEpisode::MicahsShrineCh17,
                AnarchyEpisode::DaniteIdolatryCh18,
                AnarchyEpisode::GibeahAtrocityCh19,
                AnarchyEpisode::BenjaminCivilWarCh20To21,
            ],
        }
    }
    pub const fn refrain(&self) -> &'static str {
        if self.king_in_israel.is_none() {
            ANARCHY_REFRAIN
        } else {
            "Ordered under a righteous king"
        }
    }
}

/// Executes and verifies the complete 21-chapter Judges witness.
pub fn execute() -> BookWitness {
    let mut cycle = ApostasyCycle::new();
    let cycle_ok = cycle.complete_cycle(40) == Ok(ApostasyStage::Sin)
        && cycle.complete_cycle(80) == Ok(ApostasyStage::Sin)
        && cycle.completed_cycles() == 2
        && cycle.total_rest_years() == 120;

    let ehud = EhudMission::ehud_of_benjamin();
    let deborah = Deborah::beneath_palm_tree();
    let tabor = deborah.lead_with_barak(true);
    let early_ok = EARLY_JUDGES.len() == 2
        && ehud.bypasses_right_hand_search()
        && deborah.is_prophetess
        && deborah.is_judge
        && tabor.iron_chariots_routed == 900
        && tabor.sisera_slain_by == "Jael wife of Heber (tent nail)";

    let fleece = TwofoldFleeceSign::requested_by_gideon();
    let gideon = muster_and_filter_gideons_army();
    let gideon_ok = fleece.is_confirmed()
        && gideon.initial_muster == 32_000
        && gideon.after_fear_filter == 10_000
        && gideon.three_hundred_kits.len() == 300
        && gideon.companies == 3
        && gideon
            .three_hundred_kits
            .iter()
            .all(|k| k.trumpet && k.empty_pitcher && k.torch_inside);

    let jephthah = JephthahCampaign::gileadite_deliverance();
    let jephthah_ok = jephthah.ammon_defeated
        && jephthah.rash_vow_fulfilled
        && passes_shibboleth_ford("Shibboleth")
        && !passes_shibboleth_ford("Sibboleth");

    let mut samson = Samson::nazirite_from_womb();
    let samson_ok = samson.strength() == SamsonStrength::Supernatural
        && !samson.capture_and_blind_at_gaza()
        && samson
            .shave_seven_locks()
            .is_some_and(|h| h.seven_locks == 7)
        && samson.strength() == SamsonStrength::WeakAsAnyOtherMan
        && samson.capture_and_blind_at_gaza()
        && !samson.eyes_intact;
    samson.regrow_hair_and_pray();
    let pillars_ok = samson.strength() == SamsonStrength::Supernatural
        && samson
            .topple_dagon_pillars()
            .is_ok_and(|c| c.pillars_pushed == 2 && c.slain_at_death_exceeded_life);

    let anarchy = PreMonarchyAnarchy::closing_chapters();
    let anarchy_ok = anarchy.king_in_israel.is_none()
        && anarchy.episodes.len() == 4
        && anarchy.refrain() == ANARCHY_REFRAIN;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        cycle_ok && early_ok && gideon_ok && jephthah_ok && samson_ok && pillars_ok && anarchy_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn judges_witness_and_apostasy_state_machine() {
        let w = execute();
        amen!(w.passed);
        amen!(w.id, BOOK_ID);
        amen!(w.name, NAME);
        amen!(w.chapters_modeled, CHAPTERS);

        let mut cycle = ApostasyCycle::default();
        amen!(cycle.stage(), ApostasyStage::Sin);
        amen!(cycle.advance(), ApostasyStage::Oppression);
        amen!(cycle.complete_cycle(40).is_err());
        amen!(cycle.advance(), ApostasyStage::CryOut);
        amen!(cycle.advance(), ApostasyStage::Deliverer);
        amen!(cycle.advance(), ApostasyStage::Rest);
        amen!(cycle.advance(), ApostasyStage::Sin);
        amen!(cycle.complete_cycle(40), Ok(ApostasyStage::Sin));
    }

    #[test]
    fn gideon_filter_and_samson_hair_invariant() {
        let gideon = muster_and_filter_gideons_army();
        amen!(gideon.initial_muster, 32_000);
        amen!(gideon.after_fear_filter, 10_000);
        amen!(gideon.three_hundred_kits.len(), 300);

        let bad_fleece = TwofoldFleeceSign {
            night_one: FleeceNight {
                fleece_wet: true,
                ground_wet: true,
            },
            night_two: FleeceNight {
                fleece_wet: false,
                ground_wet: false,
            },
        };
        amen!(!bad_fleece.is_confirmed());

        let mut samson = Samson::nazirite_from_womb();
        amen!(samson.hair().is_some());
        let _shorn = samson.shave_seven_locks();
        amen!(samson.hair().is_none());
        amen!(samson.topple_dagon_pillars().is_err());
    }
}
