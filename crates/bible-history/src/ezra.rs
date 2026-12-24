//! # Book 15: Ezra (10 Chapters)
//!
//! Return from Babylon under Zerubbabel and Jeshua via the Second Temple rebuild
//! typestate (`Decreed -> FoundationLaid -> HaltedByOpposition -> CompletedAndDedicated`,
//! Ch 1-6), followed by Ezra the scribe's ordered triple resolve ("seek, do, and teach
//! the law"), fast by the river Ahava with exact treasury stewardship, and covenant
//! renewal in Jerusalem (Ch 7-10).

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 15;
pub const NAME: &str = "Ezra";
pub const CHAPTERS: u16 = 10;
pub const PATTERN: &str = "Second Temple typestate (Decreed -> FoundationLaid -> HaltedByOpposition -> CompletedAndDedicated) / Ezra Seek-Do-Teach typestate / Ahava stewardship audit";

/// Ezra 1:11 - Total gold and silver vessels restored by Cyrus through Sheshbazzar.
pub const CYRUS_SACRED_VESSELS: u16 = 5_400;

/// Ezra 2:64 - Total returning congregation numbered by family.
pub const RETURNEE_CONGREGATION: u32 = 42_360;

/// Ezra 7:10 - The scribe's ordered lifelong discipline.
pub const EZRA_TRIPLE_RESOLVE: &str = "For Ezra had prepared his heart to seek the law of the LORD, and to do it, and to teach in Israel statutes and judgments";

// --- Ch 1-6: Second Temple Rebuild Typestate (Zerubbabel & Jeshua) ---

#[derive(Debug)]
pub struct Decreed;
#[derive(Debug)]
pub struct FoundationLaid;
#[derive(Debug)]
pub struct HaltedByOpposition;
#[derive(Debug)]
pub struct CompletedAndDedicated;

/// Typestate modeling the historical arc of the Second Temple from Cyrus's decree (Ch 1)
/// through foundation (Ch 3), adversarial halt (Ch 4), and Darius's completion decree (Ch 5-6).
///
/// Attempting to celebrate Temple dedication directly from `Decreed` fails to compile:
/// ```compile_fail
/// use bible_history::ezra::{Decreed, SecondTemple};
///
/// let decreed = SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", 5_400)
///     .unwrap();
/// let _feast = decreed.celebrate_dedication_passover();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct SecondTemple<State> {
    pub governor: &'static str,
    pub high_priest: &'static str,
    pub sacred_vessels: u16,
    pub altar_established_first: bool,
    pub mingled_weeping_and_shouting: bool,
    pub halted_by_decree_of: Option<&'static str>,
    pub completed_darius_year: Option<u8>,
    _state: PhantomData<State>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DedicationPassover {
    pub completed_month_day: &'static str,
    pub passover_kept_nisan_14: bool,
    pub unleavened_bread_days: u8,
}

impl SecondTemple<Decreed> {
    /// Ezra 1:1-11 & 2:2 - Commissioned under Cyrus with Zerubbabel and Jeshua.
    pub const fn from_cyrus_edict(
        governor: &'static str,
        high_priest: &'static str,
        sacred_vessels: u16,
    ) -> Result<Self, &'static str> {
        if sacred_vessels == 0 {
            return Err("Ezra 1:7-11 - Sacred Temple vessels must accompany the return");
        }
        Ok(Self {
            governor,
            high_priest,
            sacred_vessels,
            altar_established_first: false,
            mingled_weeping_and_shouting: false,
            halted_by_decree_of: None,
            completed_darius_year: None,
            _state: PhantomData,
        })
    }

    /// Ezra 3:2-13 - First rebuild the altar of burnt offering, then lay the Temple foundation.
    pub const fn lay_foundation(
        self,
        altar_built_first: bool,
        elders_wept: bool,
        youth_shouted: bool,
    ) -> Result<SecondTemple<FoundationLaid>, &'static str> {
        if !altar_built_first {
            return Err("Ezra 3:2-3 - The altar must be set upon its bases before the foundation");
        }
        Ok(SecondTemple {
            governor: self.governor,
            high_priest: self.high_priest,
            sacred_vessels: self.sacred_vessels,
            altar_established_first: true,
            mingled_weeping_and_shouting: elders_wept && youth_shouted,
            halted_by_decree_of: None,
            completed_darius_year: None,
            _state: PhantomData,
        })
    }
}

impl SecondTemple<FoundationLaid> {
    /// Ezra 4:17-24 - Adversaries obtain a royal cease-and-desist decree halting the house.
    pub const fn halt_by_opposition(
        self,
        decree_monarch: &'static str,
    ) -> SecondTemple<HaltedByOpposition> {
        SecondTemple {
            governor: self.governor,
            high_priest: self.high_priest,
            sacred_vessels: self.sacred_vessels,
            altar_established_first: self.altar_established_first,
            mingled_weeping_and_shouting: self.mingled_weeping_and_shouting,
            halted_by_decree_of: Some(decree_monarch),
            completed_darius_year: None,
            _state: PhantomData,
        }
    }
}

impl SecondTemple<HaltedByOpposition> {
    /// Ezra 5:1-2 & 6:1-16 - Haggai and Zechariah prophesy, Cyrus's original scroll is found
    /// in the archives of Achmetha (Ecbatana), and the Temple finishes in Darius's 6th year.
    pub const fn resume_and_dedicate(
        self,
        prophets_encouraging: bool,
        ecbatana_scroll_verified: bool,
        darius_regnal_year: u8,
    ) -> Result<SecondTemple<CompletedAndDedicated>, &'static str> {
        if !prophets_encouraging {
            return Err("Ezra 5:1-2 - Haggai and Zechariah must stir the builders to resume");
        }
        if !ecbatana_scroll_verified {
            return Err(
                "Ezra 6:2 - Original decree of Cyrus must be verified in Achmetha archives",
            );
        }
        if darius_regnal_year < 6 {
            return Err("Ezra 6:15 - Temple finished on the 3rd of Adar in the 6th year of Darius");
        }
        Ok(SecondTemple {
            governor: self.governor,
            high_priest: self.high_priest,
            sacred_vessels: self.sacred_vessels,
            altar_established_first: self.altar_established_first,
            mingled_weeping_and_shouting: self.mingled_weeping_and_shouting,
            halted_by_decree_of: self.halted_by_decree_of,
            completed_darius_year: Some(darius_regnal_year),
            _state: PhantomData,
        })
    }
}

impl SecondTemple<CompletedAndDedicated> {
    /// Ezra 6:15-22 - Joyous dedication and Passover kept by the returned exiles.
    pub const fn celebrate_dedication_passover(&self) -> DedicationPassover {
        DedicationPassover {
            completed_month_day: "3rd day of Adar",
            passover_kept_nisan_14: true,
            unleavened_bread_days: 7,
        }
    }
}

// --- Ch 7:10: Ezra the Scribe's Ordered Triple Resolve (Seek -> Do -> Teach) ---

#[derive(Debug)]
pub struct Unprepared;
#[derive(Debug)]
pub struct LawSought;
#[derive(Debug)]
pub struct LawPracticed;
#[derive(Debug)]
pub struct LawTaught;

/// Enforces Ezra 7:10's strict sequence: a scribe must first seek the Law, then do it,
/// and only then teach statutes and judgments in Israel.
#[derive(Debug, PartialEq, Eq)]
pub struct ScribeHeart<Stage> {
    pub scribe: &'static str,
    pub stages_completed: u8,
    _stage: PhantomData<Stage>,
}

impl ScribeHeart<Unprepared> {
    pub const fn prepare(scribe: &'static str) -> Self {
        Self {
            scribe,
            stages_completed: 0,
            _stage: PhantomData,
        }
    }

    pub const fn seek_law(self) -> ScribeHeart<LawSought> {
        ScribeHeart {
            scribe: self.scribe,
            stages_completed: 1,
            _stage: PhantomData,
        }
    }
}

impl ScribeHeart<LawSought> {
    pub const fn do_law(self) -> ScribeHeart<LawPracticed> {
        ScribeHeart {
            scribe: self.scribe,
            stages_completed: 2,
            _stage: PhantomData,
        }
    }
}

impl ScribeHeart<LawPracticed> {
    pub const fn teach_law(self) -> ScribeHeart<LawTaught> {
        ScribeHeart {
            scribe: self.scribe,
            stages_completed: 3,
            _stage: PhantomData,
        }
    }
}

// --- Ch 8: River Ahava Fast & Exact Treasury Stewardship Audit ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JourneyEscort {
    RoyalCavalry,
    FastAndHandOfGod,
}

/// Ezra 8:26-34 - Exact silver and gold talents weighed at Ahava and re-weighed in Jerusalem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreasuryWeighing {
    pub silver_talents: u16,
    pub silver_vessels_talents: u16,
    pub gold_talents: u16,
    pub gold_basins: u16,
}

impl TreasuryWeighing {
    pub const AHAVA_STANDARD: Self = Self {
        silver_talents: 650,
        silver_vessels_talents: 100,
        gold_talents: 100,
        gold_basins: 20,
    };

    pub const fn total_talents(&self) -> u16 {
        self.silver_talents + self.silver_vessels_talents + self.gold_talents
    }
}

pub fn audit_ahava_expedition(
    escort: JourneyEscort,
    weighed_at_ahava: TreasuryWeighing,
    weighed_at_jerusalem: TreasuryWeighing,
) -> Result<u16, &'static str> {
    if escort != JourneyEscort::FastAndHandOfGod {
        return Err(
            "Ezra 8:22 - Ezra was ashamed to request armed soldiers after testifying of God",
        );
    }
    if weighed_at_ahava != weighed_at_jerusalem {
        return Err("Ezra 8:33-34 - Temple treasury weight mismatch upon arrival in Jerusalem");
    }
    Ok(weighed_at_jerusalem.total_talents())
}

// --- Ch 9-10: Evening Sacrifice Confession & Covenant Renewal ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenitentialPrayer {
    pub torn_mantle: bool,
    pub knelt_at_evening_sacrifice: bool,
    pub confessed_grace_for_remnant: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CovenantRenewal {
    pub assembly_families: Vec<&'static str>,
    pub endured_heavy_rain: bool,
    pub oath_taken_by_law: bool,
}

impl CovenantRenewal {
    pub fn convene(
        prayer: &PenitentialPrayer,
        families: &[&'static str],
        endured_heavy_rain: bool,
    ) -> Result<Self, &'static str> {
        if !(prayer.torn_mantle
            && prayer.knelt_at_evening_sacrifice
            && prayer.confessed_grace_for_remnant)
        {
            return Err("Ezra 9:5-8 - Covenant renewal begins with humble confession");
        }
        if families.is_empty() {
            return Err("Ezra 10:1-5 - Representatives of Israel must swear the covenant");
        }
        Ok(Self {
            assembly_families: families.to_vec(),
            endured_heavy_rain,
            oath_taken_by_law: true,
        })
    }
}

pub fn execute() -> BookWitness {
    let temple_ok =
        SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", CYRUS_SACRED_VESSELS)
            .and_then(|d| d.lay_foundation(true, true, true))
            .map(|laid| laid.halt_by_opposition("Artaxerxes"))
            .and_then(|halted| halted.resume_and_dedicate(true, true, 6))
            .is_ok_and(|completed| {
                let feast = completed.celebrate_dedication_passover();
                completed.sacred_vessels == CYRUS_SACRED_VESSELS
                    && completed.mingled_weeping_and_shouting
                    && completed.completed_darius_year == Some(6)
                    && feast.passover_kept_nisan_14
                    && feast.unleavened_bread_days == 7
            });

    let ezra_heart = ScribeHeart::<Unprepared>::prepare("Ezra")
        .seek_law()
        .do_law()
        .teach_law();
    let resolve_ok = ezra_heart.scribe == "Ezra"
        && ezra_heart.stages_completed == 3
        && EZRA_TRIPLE_RESOLVE.contains("seek")
        && EZRA_TRIPLE_RESOLVE.contains("do it")
        && EZRA_TRIPLE_RESOLVE.contains("teach");

    let ahava_ok = audit_ahava_expedition(
        JourneyEscort::FastAndHandOfGod,
        TreasuryWeighing::AHAVA_STANDARD,
        TreasuryWeighing::AHAVA_STANDARD,
    ) == Ok(850);

    let prayer = PenitentialPrayer {
        torn_mantle: true,
        knelt_at_evening_sacrifice: true,
        confessed_grace_for_remnant: true,
    };
    let renewal_ok = CovenantRenewal::convene(&prayer, &["Judah", "Benjamin", "Levi"], true)
        .is_ok_and(|assembly| {
            assembly.oath_taken_by_law
                && assembly.endured_heavy_rain
                && assembly.assembly_families.len() == 3
                && RETURNEE_CONGREGATION > 40_000
        });

    let passed = temple_ok && resolve_ok && ahava_ok && renewal_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn ezra_witness_and_full_typestate_lifecycle() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(RETURNEE_CONGREGATION, 42_360);
    }

    #[test]
    fn temple_rebuild_ahava_and_renewal_edge_cases() {
        amen!(SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", 0).is_err());

        let decreed = SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", 5_400)
            .expect("valid");
        amen!(decreed.lay_foundation(false, true, true).is_err());

        let halted = SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", 5_400)
            .expect("valid")
            .lay_foundation(true, true, true)
            .expect("laid")
            .halt_by_opposition("Artaxerxes");
        amen!(halted.resume_and_dedicate(true, false, 6).is_err());

        let halted_early = SecondTemple::<Decreed>::from_cyrus_edict("Zerubbabel", "Jeshua", 5_400)
            .expect("valid")
            .lay_foundation(true, true, true)
            .expect("laid")
            .halt_by_opposition("Artaxerxes");
        amen!(halted_early.resume_and_dedicate(true, true, 5).is_err());

        amen!(
            audit_ahava_expedition(
                JourneyEscort::RoyalCavalry,
                TreasuryWeighing::AHAVA_STANDARD,
                TreasuryWeighing::AHAVA_STANDARD,
            )
            .is_err()
        );

        let short = TreasuryWeighing {
            gold_talents: 99,
            ..TreasuryWeighing::AHAVA_STANDARD
        };
        amen!(
            audit_ahava_expedition(
                JourneyEscort::FastAndHandOfGod,
                TreasuryWeighing::AHAVA_STANDARD,
                short,
            )
            .is_err()
        );

        let unhumble = PenitentialPrayer {
            torn_mantle: false,
            knelt_at_evening_sacrifice: true,
            confessed_grace_for_remnant: true,
        };
        amen!(CovenantRenewal::convene(&unhumble, &["Judah"], true).is_err());
    }
}
