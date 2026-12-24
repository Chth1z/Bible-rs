//! # Book 16: Nehemiah (13 Chapters)
//!
//! The royal cupbearer's prayer in Shushan and midnight wall inspection (Ch 1-2);
//! the 52-day wall rebuild with concurrent trowel and sword (`BuilderShift`),
//! economic usury abolition, and steadfast refusal of Sanballat and Tobiah's
//! distractions (Ch 3-6); Water Gate public Torah reading ("the joy of the LORD
//! is your strength", Ch 8), sealed national covenant, dual antiphonal wall
//! choirs, and final Sabbath and Temple reforms (Ch 9-13).

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 16;
pub const NAME: &str = "Nehemiah";
pub const CHAPTERS: u16 = 13;
pub const PATTERN: &str = "52-day wall typestate / concurrent BuilderShift (trowel + sword) / Ono distraction guard / Water Gate Torah / antiphonal wall choirs";

/// Nehemiah 6:15 - Completed on the 25th day of Elul in 52 days.
pub const WALL_REBUILD_DAYS: u8 = 52;

/// Nehemiah 6:3 - Nehemiah's resolute refusal to leave the wall for the plain of Ono.
pub const GREAT_WORK_REPLY: &str = "I am doing a great work, so that I cannot come down";

/// Nehemiah 8:10 - Spoken at the Water Gate after the public reading of the Law.
pub const JOY_OF_THE_LORD: &str = "The joy of the LORD is your strength";

/// Nehemiah 3 - The ten gates repaired in a complete circuit around Jerusalem.
pub const JERUSALEM_GATES: [&str; 10] = [
    "Sheep Gate",
    "Fish Gate",
    "Old Gate",
    "Valley Gate",
    "Dung Gate",
    "Fountain Gate",
    "Water Gate",
    "Horse Gate",
    "East Gate",
    "Miphkad Gate",
];

// --- Ch 1-2: Cupbearer's Prayer & Midnight Wall Inspection ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CupbearerCommission {
    pub intercession_months: u8,
    pub silent_prayer_before_king: bool,
    pub timber_letter_to_asaph: bool,
}

impl CupbearerCommission {
    pub const fn grant_by_good_hand_of_god(&self) -> bool {
        self.intercession_months >= 4
            && self.silent_prayer_before_king
            && self.timber_letter_to_asaph
    }
}

/// Nehemiah 2:11-18 - Stealth midnight ride surveying the ruined gates before rallying Judah.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidnightInspection {
    pub route_stations: [&'static str; 4],
    pub stealth_kept_before_rally: bool,
}

impl MidnightInspection {
    pub const fn survey_jerusalem_ruins() -> Self {
        Self {
            route_stations: ["Valley Gate", "Dragon Well", "Dung Gate", "Fountain Gate"],
            stealth_kept_before_rally: true,
        }
    }

    pub const fn rally_proclamation(&self) -> &'static str {
        "Come, and let us build up the wall of Jerusalem, that we be no more a reproach"
    }
}

// --- Ch 3-6: 52-Day Wall Rebuild Typestate & Concurrent Trowel + Sword ---

/// Nehemiah 4:17-18 - Every builder wrought with one hand and held a weapon in the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderShift {
    pub family: &'static str,
    pub gate_sector: &'static str,
    pub trowel_active: bool,
    pub sword_ready: bool,
}

impl BuilderShift {
    pub const fn is_ready(&self) -> bool {
        self.trowel_active && self.sword_ready
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistractionPlot {
    OnoPlainSummons { attempt: u8, sender: &'static str },
    OpenLetterSlander,
    ShemaiahTempleTrap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefusalResponse {
    pub declined: bool,
    pub message: &'static str,
}

#[derive(Debug)]
pub struct RebuildingWall;
#[derive(Debug)]
pub struct CompletedWall;

/// Typestate enforcing that Jerusalem's wall cannot be dedicated until all 52 days of
/// guarded labor (`trowel_active && sword_ready`) and all 10 gates are finished.
///
/// Attempting to dedicate the wall while still in `RebuildingWall` fails to compile:
/// ```compile_fail
/// use bible_history::nehemiah::{RebuildingWall, WallProject};
///
/// let project = WallProject::<RebuildingWall>::begin("Nehemiah");
/// let _dedication = project.dedicate_with_two_choirs("Ezra", "Nehemiah");
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct WallProject<State> {
    pub leader: &'static str,
    pub days_elapsed: u8,
    pub distractions_resisted: u8,
    repaired_gates: Vec<&'static str>,
    _state: PhantomData<State>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallDedication {
    pub right_choir_leader: &'static str,
    pub left_choir_leader: &'static str,
    pub met_at_house_of_god: bool,
    pub joy_heard_afar_off: bool,
}

impl WallProject<RebuildingWall> {
    pub fn begin(leader: &'static str) -> Self {
        Self {
            leader,
            days_elapsed: 0,
            distractions_resisted: 0,
            repaired_gates: Vec::new(),
            _state: PhantomData,
        }
    }

    pub fn repaired_gate_count(&self) -> usize {
        self.repaired_gates.len()
    }

    /// Advances one day of work; rejects shifts lacking either active trowel or ready sword.
    pub fn work_day(&mut self, shift: BuilderShift) -> Result<u8, &'static str> {
        if !shift.is_ready() {
            return Err("Nehemiah 4:17-18 - Builders must keep both trowel active and sword ready");
        }
        if self.days_elapsed >= WALL_REBUILD_DAYS {
            return Err("Nehemiah 6:15 - All 52 construction days are already complete");
        }
        self.days_elapsed += 1;
        if !self.repaired_gates.contains(&shift.gate_sector) {
            self.repaired_gates.push(shift.gate_sector);
        }
        Ok(self.days_elapsed)
    }

    /// Nehemiah 6:1-14 - Resists all Ono summons, slander letters, and hired false prophets.
    pub fn resist_plot(&mut self, plot: DistractionPlot) -> RefusalResponse {
        self.distractions_resisted += 1;
        let message = match plot {
            DistractionPlot::OnoPlainSummons { .. } | DistractionPlot::OpenLetterSlander => {
                GREAT_WORK_REPLY
            }
            DistractionPlot::ShemaiahTempleTrap => "Should such a man as I flee? I will not go in",
        };
        RefusalResponse {
            declined: true,
            message,
        }
    }

    /// Completes the wall only once all 52 days and all 10 Jerusalem gates are restored.
    pub fn finish_wall(self) -> Result<WallProject<CompletedWall>, &'static str> {
        if self.days_elapsed != WALL_REBUILD_DAYS {
            return Err("Nehemiah 6:15 - The wall was finished in exactly 52 days");
        }
        if self.repaired_gates.len() < JERUSALEM_GATES.len() {
            return Err("Nehemiah 3 - All ten gates around the circuit must be restored");
        }
        Ok(WallProject {
            leader: self.leader,
            days_elapsed: self.days_elapsed,
            distractions_resisted: self.distractions_resisted,
            repaired_gates: self.repaired_gates,
            _state: PhantomData,
        })
    }
}

impl WallProject<CompletedWall> {
    /// Nehemiah 6:16 - Surrounding nations perceive that this work was wrought of God.
    pub const fn enemies_acknowledged_god(&self) -> bool {
        self.days_elapsed == WALL_REBUILD_DAYS
    }

    /// Nehemiah 12:31-43 - Two great thanksgiving choirs march atop the wall and meet at the Temple.
    pub const fn dedicate_with_two_choirs(
        &self,
        right_choir_leader: &'static str,
        left_choir_leader: &'static str,
    ) -> WallDedication {
        WallDedication {
            right_choir_leader,
            left_choir_leader,
            met_at_house_of_god: true,
            joy_heard_afar_off: true,
        }
    }
}

/// Nehemiah 5:1-15 - Nobles cease exacting usury and Nehemiah waives his governor's food allowance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsuryReform {
    pub interest_exacted_percent: u8,
    pub mortgaged_fields_restored: bool,
    pub governor_allowance_waived: bool,
}

impl UsuryReform {
    pub fn abolish_usury(&mut self) {
        self.interest_exacted_percent = 0;
        self.mortgaged_fields_restored = true;
        self.governor_allowance_waived = true;
    }
}

// --- Ch 8: Water Gate Public Torah Reading ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterGateAssembly {
    pub reader: &'static str,
    pub wooden_pulpit: bool,
    pub read_distinctly: bool,
    pub gave_the_sense: bool,
    pub feast_of_tabernacles_kept: bool,
}

impl WaterGateAssembly {
    pub const fn proclaim_joy_strength(&self) -> Result<&'static str, &'static str> {
        if !(self.wooden_pulpit && self.read_distinctly && self.gave_the_sense) {
            return Err(
                "Nehemiah 8:8 - Law must be read distinctly and explained for understanding",
            );
        }
        Ok(JOY_OF_THE_LORD)
    }
}

// --- Ch 9-13: Sealed Covenant & Final Temple / Sabbath Reforms ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SealedCovenant {
    pub national_confession_prayed: bool,
    pub sealed_signatories: u8,
    pub walk_in_gods_law: bool,
    pub temple_house_not_forsaken: bool,
}

/// Nehemiah 13:4-9 - Evicting Tobiah's household goods from the Temple storeroom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleStoreroom {
    pub occupant: &'static str,
    pub cleansed_for_tithes: bool,
}

impl TempleStoreroom {
    pub fn evict_tobiah_and_cleanse(&mut self) {
        self.occupant = "Tithes, frankincense, and sacred vessels";
        self.cleansed_for_tithes = true;
    }
}

/// Nehemiah 13:15-22 - Shutting the gates of Jerusalem before Sabbath twilight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SabbathGateGuard {
    pub gates_shut_before_dark: bool,
    pub levites_stationed_at_gates: bool,
}

impl SabbathGateGuard {
    pub const fn sabbath_hallowed(&self) -> bool {
        self.gates_shut_before_dark && self.levites_stationed_at_gates
    }
}

pub fn execute() -> BookWitness {
    let commission = CupbearerCommission {
        intercession_months: 4,
        silent_prayer_before_king: true,
        timber_letter_to_asaph: true,
    };
    let survey = MidnightInspection::survey_jerusalem_ruins();
    let ch1_2_ok = commission.grant_by_good_hand_of_god()
        && survey.stealth_kept_before_rally
        && survey.rally_proclamation().contains("build up the wall");

    let mut project = WallProject::<RebuildingWall>::begin("Nehemiah");
    let mut shifts_ok = true;
    for day in 0..WALL_REBUILD_DAYS {
        let shift = BuilderShift {
            family: "Families of Judah",
            gate_sector: JERUSALEM_GATES[usize::from(day) % JERUSALEM_GATES.len()],
            trowel_active: true,
            sword_ready: true,
        };
        shifts_ok = shifts_ok && project.work_day(shift).is_ok();
    }

    let mut plots_ok = (1..=4).all(|attempt| {
        let r = project.resist_plot(DistractionPlot::OnoPlainSummons {
            attempt,
            sender: "Sanballat",
        });
        r.declined && r.message == GREAT_WORK_REPLY
    });
    let slander = project.resist_plot(DistractionPlot::OpenLetterSlander);
    let trap = project.resist_plot(DistractionPlot::ShemaiahTempleTrap);
    plots_ok = plots_ok && slander.declined && trap.declined && project.distractions_resisted == 6;

    let mut usury = UsuryReform {
        interest_exacted_percent: 1,
        mortgaged_fields_restored: false,
        governor_allowance_waived: false,
    };
    usury.abolish_usury();
    let usury_ok = usury.interest_exacted_percent == 0
        && usury.mortgaged_fields_restored
        && usury.governor_allowance_waived;

    let wall_ok = project.finish_wall().is_ok_and(|completed| {
        let dedication = completed.dedicate_with_two_choirs("Ezra", "Nehemiah");
        shifts_ok
            && plots_ok
            && completed.enemies_acknowledged_god()
            && dedication.met_at_house_of_god
            && dedication.joy_heard_afar_off
    });

    let water_gate = WaterGateAssembly {
        reader: "Ezra the scribe",
        wooden_pulpit: true,
        read_distinctly: true,
        gave_the_sense: true,
        feast_of_tabernacles_kept: true,
    };
    let ch8_ok = water_gate.proclaim_joy_strength() == Ok(JOY_OF_THE_LORD)
        && water_gate.feast_of_tabernacles_kept;

    let covenant = SealedCovenant {
        national_confession_prayed: true,
        sealed_signatories: 84,
        walk_in_gods_law: true,
        temple_house_not_forsaken: true,
    };
    let mut chamber = TempleStoreroom {
        occupant: "Tobiah",
        cleansed_for_tithes: false,
    };
    chamber.evict_tobiah_and_cleanse();
    let sabbath = SabbathGateGuard {
        gates_shut_before_dark: true,
        levites_stationed_at_gates: true,
    };
    let ch9_13_ok = covenant.national_confession_prayed
        && covenant.sealed_signatories == 84
        && covenant.temple_house_not_forsaken
        && chamber.cleansed_for_tithes
        && sabbath.sabbath_hallowed();

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_2_ok && usury_ok && wall_ok && ch8_ok && ch9_13_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn nehemiah_witness_and_52_day_wall() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
    }

    #[test]
    fn builder_shift_premature_finish_and_water_gate_edge_cases() {
        let mut project = WallProject::<RebuildingWall>::begin("Nehemiah");
        let unarmed = BuilderShift {
            family: "Tekoites",
            gate_sector: "Sheep Gate",
            trowel_active: true,
            sword_ready: false,
        };
        amen!(project.work_day(unarmed).is_err());
        let idle_guard = BuilderShift {
            trowel_active: false,
            sword_ready: true,
            ..unarmed
        };
        amen!(project.work_day(idle_guard).is_err());

        for day in 0..51u8 {
            let shift = BuilderShift {
                family: "Builders",
                gate_sector: JERUSALEM_GATES[usize::from(day) % JERUSALEM_GATES.len()],
                trowel_active: true,
                sword_ready: true,
            };
            amen!(project.work_day(shift).is_ok());
        }
        amen!(project.repaired_gate_count(), 10);
        amen!(project.finish_wall().is_err());

        let unexplained = WaterGateAssembly {
            reader: "Ezra",
            wooden_pulpit: true,
            read_distinctly: true,
            gave_the_sense: false,
            feast_of_tabernacles_kept: false,
        };
        amen!(unexplained.proclaim_joy_strength().is_err());
    }
}
