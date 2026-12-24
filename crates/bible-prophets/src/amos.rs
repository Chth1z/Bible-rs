//! # Book 30: Amos (9 Chapters)
//!
//! - **Ch. 1–2**: Eight-nation "For three transgressions, and for four" oracle cycle closing in
//!   on Israel (Damascus, Gaza, Tyrus, Edom, Ammon, Moab, Judah, Israel).
//! - **Ch. 3–4**: Cause-and-effect prophetic logic ("Can two walk together, except they be
//!   agreed?") and unheeded warnings ("Prepare to meet thy God, O Israel").
//! - **Ch. 5–6**: "Let judgment run down as waters, and righteousness as a mighty stream"
//!   (Amos 5:24) confronting hollow festivals and complacency on beds of ivory.
//! - **Ch. 7–8**: Five visions including [`PlumbLine::deviation_from_upright`], summer fruit,
//!   and the famine of hearing the words of the LORD.
//! - **Ch. 9**: Sifting Israel in a sieve without losing a single true grain, and raising up
//!   the fallen booth of David (`BoothOfDavid<Fallen>` -> `BoothOfDavid<Raised>`).

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Covenant, DavidicThrone};

pub const BOOK_ID: u8 = 30;
pub const NAME: &str = "Amos";
pub const CHAPTERS: u16 = 9;
pub const PATTERN: &str = "8-nation 3+4 oracle cycle / PlumbLine deviation measurement / Justice stream / Raised Booth of David";

/// Amos 5:24 — The roaring demand for living justice over empty ceremony.
pub const LET_JUSTICE_ROLL: &str =
    "But let judgment run down as waters, and righteousness as a mighty stream.";

/// Amos 3:3 — Foundational covenant premise.
pub const CAN_TWO_WALK_TOGETHER: &str = "Can two walk together, except they be agreed?";

// --- Chapters 1–2: Eight-Nation "For Three Transgressions, and for Four" Cycle ---

/// Amos 1:3–2:16 — All eight nations indicted in the rhythmic "3 + 4" oracle cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetNation {
    Damascus,
    Gaza,
    Tyrus,
    Edom,
    Ammon,
    Moab,
    Judah,
    Israel,
}

impl TargetNation {
    pub const ALL: [Self; 8] = [
        Self::Damascus,
        Self::Gaza,
        Self::Tyrus,
        Self::Edom,
        Self::Ammon,
        Self::Moab,
        Self::Judah,
        Self::Israel,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransgressionOracle {
    pub nation: TargetNation,
    pub base_transgressions: u8,
    pub tipping_transgression: u8,
    pub indictment: &'static str,
    pub reference: &'static str,
}

impl TransgressionOracle {
    pub const fn three_and_four(
        nation: TargetNation,
        indictment: &'static str,
        reference: &'static str,
    ) -> Self {
        Self {
            nation,
            base_transgressions: 3,
            tipping_transgression: 4,
            indictment,
            reference,
        }
    }

    pub const fn is_three_and_four(&self) -> bool {
        self.base_transgressions == 3 && self.tipping_transgression == 4
    }
}

/// Generates all 8 prophetic indictments in exact canonical sequence (Amos 1:3–2:6).
pub const fn eight_nation_oracles() -> [TransgressionOracle; 8] {
    [
        TransgressionOracle::three_and_four(
            TargetNation::Damascus,
            "Threshed Gilead with threshing instruments of iron",
            "Amos 1:3",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Gaza,
            "Carried away captive whole communities to Edom",
            "Amos 1:6",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Tyrus,
            "Forgot the brotherly covenant",
            "Amos 1:9",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Edom,
            "Pursued his brother with the sword without pity",
            "Amos 1:11",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Ammon,
            "Enlarged borders through cruel atrocity in Gilead",
            "Amos 1:13",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Moab,
            "Burned the bones of the king of Edom into lime",
            "Amos 2:1",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Judah,
            "Despised the law of the LORD and followed lies",
            "Amos 2:4",
        ),
        TransgressionOracle::three_and_four(
            TargetNation::Israel,
            "Sold the righteous for silver and the poor for a pair of shoes",
            "Amos 2:6",
        ),
    ]
}

// --- Chapters 3–6: Cause-and-Effect Covenant Logic & Mighty Stream of Justice ---

pub const fn can_two_walk_together(agreed: bool) -> bool {
    agreed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarningCycle {
    pub calamities_ignored: u8,
    pub returned_to_lord: bool,
}

impl WarningCycle {
    pub const fn summons(&self) -> &'static str {
        if self.returned_to_lord {
            "Seek the LORD, and ye shall live"
        } else {
            "Prepare to meet thy God, O Israel"
        }
    }
}

/// Amos 5:21–24 & 6:1–6 — Measures social righteousness against empty ritual and luxury.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivicJustice {
    pub judgment_waters: u32,
    pub righteousness_stream: u32,
    pub oppresses_needy: bool,
    pub at_ease_on_ivory_beds: bool,
}

impl CivicJustice {
    pub const fn satisfies_amos_5_24(&self) -> bool {
        self.judgment_waters > 0
            && self.righteousness_stream > 0
            && !self.oppresses_needy
            && !self.at_ease_on_ivory_beds
    }
}

// --- Chapters 7–8: The Plumb Line, Five Visions, & Famine of the Word ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vision {
    Locusts,
    ConsumingFire,
    PlumbLine,
    BasketOfSummerFruit,
    LordAtAltar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallInspection {
    pub angle_degrees: i32,
    pub deviation_degrees: u32,
    pub passed_by_no_more: bool,
}

/// Amos 7:7–8 — Divine plumb line measuring whether a wall stands true to upright (90 degrees).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlumbLine;

impl PlumbLine {
    /// True upright vertical angle in degrees.
    pub const UPRIGHT_ANGLE: i32 = 90;

    /// Returns exact angular deviation in degrees from an upright 90-degree wall.
    pub const fn deviation_from_upright(angle: i32) -> u32 {
        angle.abs_diff(Self::UPRIGHT_ANGLE)
    }

    pub const fn is_upright(angle: i32) -> bool {
        Self::deviation_from_upright(angle) == 0
    }

    /// Amos 7:8 — Any non-zero deviation fails the plumb test ("I will not again pass by them").
    pub const fn measure_wall(angle: i32) -> Result<WallInspection, WallInspection> {
        let deviation = Self::deviation_from_upright(angle);
        let report = WallInspection {
            angle_degrees: angle,
            deviation_degrees: deviation,
            passed_by_no_more: deviation > 0,
        };
        if deviation == 0 {
            Ok(report)
        } else {
            Err(report)
        }
    }
}

/// Amos 8:11–12 — A famine not of bread nor water, but of hearing the words of the LORD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordFamine {
    pub bread_available: bool,
    pub water_available: bool,
    pub word_of_lord_heard: bool,
}

impl WordFamine {
    pub const fn is_severe_famine(&self) -> bool {
        !self.word_of_lord_heard
    }
}

// --- Chapter 9: Sifting Without Losing a Grain & Raising the Fallen Booth of David ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiftedKernel {
    pub name: &'static str,
    pub is_true_grain: bool,
}

/// Amos 9:9 — Sifts Israel among all nations while retaining every true grain intact.
pub fn sift_in_sieve(kernels: &[SiftedKernel]) -> Vec<SiftedKernel> {
    kernels
        .iter()
        .copied()
        .filter(|k| k.is_true_grain)
        .collect()
}

#[derive(Debug)]
pub struct Fallen;
#[derive(Debug)]
pub struct Raised;

/// Amos 9:11–15 (cited in Acts 15:16) — Typestate restoration of the fallen booth of David.
#[derive(Debug)]
pub struct BoothOfDavid<State> {
    pub breaches_closed: bool,
    pub ruins_rebuilt: bool,
    pub plowman_overtakes_reaper: bool,
    _state: PhantomData<State>,
}

impl BoothOfDavid<Fallen> {
    pub const fn in_ruins() -> Self {
        Self {
            breaches_closed: false,
            ruins_rebuilt: false,
            plowman_overtakes_reaper: false,
            _state: PhantomData,
        }
    }

    /// Amos 9:11 — "In that day will I raise up the tabernacle of David that is fallen."
    pub fn raise_up(self) -> BoothOfDavid<Raised> {
        BoothOfDavid {
            breaches_closed: true,
            ruins_rebuilt: true,
            plowman_overtakes_reaper: true,
            _state: PhantomData,
        }
    }
}

impl BoothOfDavid<Raised> {
    pub const fn davidic_covenant(&self) -> Covenant<DavidicThrone> {
        Covenant::establish("Amos 9:11-15", "Raised Tabernacle of David")
    }

    pub const fn planted_forever(&self) -> bool {
        self.breaches_closed && self.ruins_rebuilt && self.plowman_overtakes_reaper
    }
}

pub fn execute() -> BookWitness {
    let oracles = eight_nation_oracles();
    let oracles_ok = oracles.len() == 8
        && oracles.iter().all(TransgressionOracle::is_three_and_four)
        && oracles[7].nation == TargetNation::Israel
        && TargetNation::ALL.len() == 8;

    let warning = WarningCycle {
        calamities_ignored: 5,
        returned_to_lord: false,
    };
    let righteous_city = CivicJustice {
        judgment_waters: 100,
        righteousness_stream: 100,
        oppresses_needy: false,
        at_ease_on_ivory_beds: false,
    };
    let corrupt_city = CivicJustice {
        judgment_waters: 0,
        righteousness_stream: 0,
        oppresses_needy: true,
        at_ease_on_ivory_beds: true,
    };
    let ch03_06_ok = can_two_walk_together(true)
        && !can_two_walk_together(false)
        && warning.summons().contains("Prepare to meet thy God")
        && righteous_city.satisfies_amos_5_24()
        && !corrupt_city.satisfies_amos_5_24()
        && LET_JUSTICE_ROLL.contains("mighty stream")
        && CAN_TWO_WALK_TOGETHER.contains("agreed");

    let plumb_ok = PlumbLine::deviation_from_upright(90) == 0
        && PlumbLine::deviation_from_upright(83) == 7
        && PlumbLine::deviation_from_upright(96) == 6
        && PlumbLine::is_upright(90)
        && !PlumbLine::is_upright(85)
        && PlumbLine::measure_wall(90).is_ok()
        && PlumbLine::measure_wall(82).is_err();

    let famine = WordFamine {
        bread_available: true,
        water_available: true,
        word_of_lord_heard: false,
    };
    let visions = [
        Vision::Locusts,
        Vision::ConsumingFire,
        Vision::PlumbLine,
        Vision::BasketOfSummerFruit,
        Vision::LordAtAltar,
    ];
    let ch08_ok = famine.is_severe_famine() && visions.contains(&Vision::PlumbLine);

    let kernels = [
        SiftedKernel {
            name: "Faithful Remnant A",
            is_true_grain: true,
        },
        SiftedKernel {
            name: "Chaff",
            is_true_grain: false,
        },
        SiftedKernel {
            name: "Faithful Remnant B",
            is_true_grain: true,
        },
    ];
    let booth = BoothOfDavid::in_ruins().raise_up();
    let ch09_ok = sift_in_sieve(&kernels).len() == 2
        && booth.planted_forever()
        && booth.davidic_covenant().reference == "Amos 9:11-15";

    let passed = oracles_ok && ch03_06_ok && plumb_ok && ch08_ok && ch09_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn eight_nation_cycle_and_plumb_line_measurement() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let oracles = eight_nation_oracles();
        amen!(oracles.len(), 8);
        for (oracle, expected_nation) in oracles.iter().zip(TargetNation::ALL) {
            amen!(oracle.nation, expected_nation);
            amen!(oracle.is_three_and_four());
        }

        amen!(PlumbLine::deviation_from_upright(90), 0);
        amen!(PlumbLine::deviation_from_upright(75), 15);
        amen!(PlumbLine::deviation_from_upright(102), 12);
        let upright = PlumbLine::measure_wall(90).expect("plumb wall passes");
        amen!(!upright.passed_by_no_more);
        let crooked = PlumbLine::measure_wall(84).expect_err("crooked wall fails");
        amen!(crooked.deviation_degrees, 6);
        amen!(crooked.passed_by_no_more);
    }

    #[test]
    fn justice_stream_sifting_and_raised_booth_of_david() {
        let oppressive = CivicJustice {
            judgment_waters: 50,
            righteousness_stream: 50,
            oppresses_needy: true,
            at_ease_on_ivory_beds: false,
        };
        amen!(!oppressive.satisfies_amos_5_24());
        let faithful = CivicJustice {
            judgment_waters: 50,
            righteousness_stream: 50,
            oppresses_needy: false,
            at_ease_on_ivory_beds: false,
        };
        amen!(faithful.satisfies_amos_5_24());

        let returned = WarningCycle {
            calamities_ignored: 0,
            returned_to_lord: true,
        };
        amen!(returned.summons().contains("ye shall live"));

        let booth = BoothOfDavid::in_ruins().raise_up();
        amen!(booth.planted_forever());
        amen!(booth.davidic_covenant().sign, "Raised Tabernacle of David");
    }
}
