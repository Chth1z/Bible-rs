//! # Book 39: Malachi — Six Disputations, Refiner's Fire, Sun of Righteousness & Elijah Forerunner
//!
//! Closes the 39-book Old Testament canon with six courtroom disputations and the
//! final messianic bridge across four hundred years of prophetic silence:
//! - Ch 1–3: All [`SIX_DISPUTATIONS`] with Israel — rejecting blemished altar sacrifices
//!   ([`AcceptedAltarOffering`]), defending the [`MarriageCovenant`], purifying Levi in
//!   [`SilverCrucible`] refiner's fire, anchoring mercy in [`DIVINE_ESSENCE`], opening
//!   [`WindowsOfHeaven`] for full tithes, and recording God-fearers in [`BookOfRemembrance`].
//! - Ch 4:2: [`SunOfRighteousness`] arising with healing in his wings.
//! - Ch 4:5–6: [`INTERTESTAMENTAL_SILENCE_YEARS`] (`400`) and [`prophesy_elijah_forerunner`]
//!   issuing `Prophecy<ElijahForerunner>` to await fulfillment in the Gospels.

use alloc::vec::Vec;
use bible_core::{BookWitness, DIVINE_ESSENCE, ElijahForerunner, Essence, Prophecy};

pub const BOOK_ID: u8 = 39;
pub const NAME: &str = "Malachi";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "Six disputations / Private-field AltarOffering TryFrom / Refiner's fire / Tithe windows / Book of Remembrance / 400-year silence & ElijahForerunner";

/// Four centuries of prophetic silence between Malachi (~430 BC) and the Gospel herald.
pub const INTERTESTAMENTAL_SILENCE_YEARS: u16 = 400;
pub const UNCHANGING_LORD: &str =
    "For I am the LORD, I change not; therefore ye sons of Jacob are not consumed";
pub const SUN_OF_RIGHTEOUSNESS_PROMISE: &str =
    "Unto you that fear my name shall the Sun of righteousness arise with healing in his wings";

// --- Ch 1-3: All Six Courtroom Disputations with Israel ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disputation {
    pub number: u8,
    pub reference: &'static str,
    pub divine_claim: &'static str,
    pub israels_retort: &'static str,
    pub divine_verdict: &'static str,
}

impl Disputation {
    pub const fn new(
        number: u8,
        reference: &'static str,
        divine_claim: &'static str,
        israels_retort: &'static str,
        divine_verdict: &'static str,
    ) -> Self {
        Self {
            number,
            reference,
            divine_claim,
            israels_retort,
            divine_verdict,
        }
    }
}

/// Malachi 1:2-3:18 — Complete sequence of six disputations structuring the book.
pub const SIX_DISPUTATIONS: [Disputation; 6] = [
    Disputation::new(
        1,
        "Malachi 1:2-5",
        "I have loved you, saith the LORD",
        "Wherein hast thou loved us?",
        "Yet I loved Jacob, and laid Edom's heritage waste",
    ),
    Disputation::new(
        2,
        "Malachi 1:6-2:9",
        "If I be a father, where is mine honour?",
        "Wherein have we despised thy name?",
        "Blind, lame, and sick offerings rejected; Gentiles offer pure incense",
    ),
    Disputation::new(
        3,
        "Malachi 2:10-16",
        "Why do we deal treacherously every man against his brother?",
        "Wherefore?",
        "The LORD is witness between thee and the wife of thy youth",
    ),
    Disputation::new(
        4,
        "Malachi 2:17-3:5",
        "Ye have wearied the LORD with your words",
        "Wherein have we wearied him?",
        "The messenger of the covenant comes as refiner's fire and fuller's soap",
    ),
    Disputation::new(
        5,
        "Malachi 3:6-12",
        "Return unto me, and I will return unto you; will a man rob God?",
        "Wherein have we robbed thee?",
        "In tithes and offerings; full tithes open the windows of heaven",
    ),
    Disputation::new(
        6,
        "Malachi 3:13-18",
        "Your words have been stout against me, saith the LORD",
        "What have we spoken so much against thee?",
        "A book of remembrance records them that feared the LORD as His jewels",
    ),
];

// --- Disputation 2 (Ch 1:6-14): Blemished Sacrifices Rejected ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferingCondition {
    Unblemished,
    Blind,
    Lame,
    Sick,
    TornOrStolen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AltarCandidate {
    pub animal: &'static str,
    pub condition: OfferingCondition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectedBlemish {
    Blind,
    Lame,
    Sick,
    TornOrStolen,
}

/// Malachi 1:8, 11, 14 — Only an unblemished sacrifice passes altar inspection.
/// Fields are private so no blemished offering can be forged directly:
///
/// ```compile_fail
/// use bible_prophets::malachi::AcceptedAltarOffering;
///
/// let _forged = AcceptedAltarOffering {
///     animal: "Lame lamb",
///     pure_offering: false,
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptedAltarOffering {
    animal: &'static str,
    pure_offering: bool,
}

impl AcceptedAltarOffering {
    pub const fn animal(&self) -> &'static str {
        self.animal
    }

    pub const fn is_pure(&self) -> bool {
        self.pure_offering
    }
}

impl TryFrom<AltarCandidate> for AcceptedAltarOffering {
    type Error = RejectedBlemish;

    fn try_from(candidate: AltarCandidate) -> Result<Self, Self::Error> {
        match candidate.condition {
            OfferingCondition::Unblemished => Ok(Self {
                animal: candidate.animal,
                pure_offering: true,
            }),
            OfferingCondition::Blind => Err(RejectedBlemish::Blind),
            OfferingCondition::Lame => Err(RejectedBlemish::Lame),
            OfferingCondition::Sick => Err(RejectedBlemish::Sick),
            OfferingCondition::TornOrStolen => Err(RejectedBlemish::TornOrStolen),
        }
    }
}

// --- Disputation 3 (Ch 2:14-16): Covenant of Marriage ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarriageCovenant {
    pub spouse_of_youth: &'static str,
    pub guards_spirit_in_faithfulness: bool,
    pub lord_is_witness: bool,
}

impl MarriageCovenant {
    pub const fn honor_check(&self) -> Result<&'static str, &'static str> {
        if self.guards_spirit_in_faithfulness && self.lord_is_witness {
            Ok("Godly seed preserved under covenant faithfulness (Malachi 2:15)")
        } else {
            Err("Treachery against the wife of thy youth rejected (Malachi 2:14-16)")
        }
    }
}

// --- Disputation 4 (Ch 3:1-4): Refiner's Fire Purifying Silver ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SilverCrucible {
    pub dross_units: u8,
    pub refining_cycles: u8,
}

impl SilverCrucible {
    pub const fn unrefined(dross_units: u8) -> Self {
        Self {
            dross_units,
            refining_cycles: 0,
        }
    }

    pub fn refine_in_fire(&mut self) -> bool {
        while self.dross_units > 0 {
            self.dross_units -= 1;
            self.refining_cycles = self.refining_cycles.saturating_add(1);
        }
        self.is_pure_silver()
    }

    pub const fn is_pure_silver(&self) -> bool {
        self.dross_units == 0
    }
}

// --- Disputation 5 (Ch 3:6-12): Immutable Essence & Tithe Windows of Heaven ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmutableLordWitness {
    pub essence: &'static Essence,
    pub oath: &'static str,
}

pub const fn witness_unchanging_lord() -> ImmutableLordWitness {
    ImmutableLordWitness {
        essence: &DIVINE_ESSENCE,
        oath: UNCHANGING_LORD,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsOfHeaven {
    pub overflowing_blessing: bool,
    pub devourer_rebuked: bool,
    pub vines_retain_fruit: bool,
}

pub const fn test_tithe_in_storehouse(tithe_percent: u8) -> Result<WindowsOfHeaven, &'static str> {
    if tithe_percent >= 10 {
        Ok(WindowsOfHeaven {
            overflowing_blessing: true,
            devourer_rebuked: true,
            vines_retain_fruit: true,
        })
    } else {
        Err("Will a man rob God? Bring ye all the tithes into the storehouse (Malachi 3:8-10)")
    }
}

// --- Disputation 6 (Ch 3:16-18): Book of Remembrance ---

#[derive(Debug, Default, PartialEq, Eq)]
pub struct BookOfRemembrance {
    names: Vec<&'static str>,
}

impl BookOfRemembrance {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, name: &'static str, fears_lord: bool, meditates_on_name: bool) {
        if fears_lord && meditates_on_name {
            self.names.push(name);
        }
    }

    pub fn entries(&self) -> &[&'static str] {
        &self.names
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

// --- Ch 4: Sun of Righteousness, 400-Year Silence & Elijah Forerunner Closing the OT ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunOfRighteousness {
    pub healing_in_wings: bool,
    pub proud_stubble_burned: bool,
    pub promise: &'static str,
}

impl SunOfRighteousness {
    pub const fn arise() -> Self {
        Self {
            healing_in_wings: true,
            proud_stubble_burned: true,
            promise: SUN_OF_RIGHTEOUSNESS_PROMISE,
        }
    }
}

/// Malachi 4:5-6 — Final prophecy closing the Old Testament canon, fulfilled by John the Baptist
/// in the spirit and power of Elijah (Matthew 11:14; Luke 1:17).
pub const fn prophesy_elijah_forerunner() -> Prophecy<ElijahForerunner> {
    Prophecy::issue(
        "Malachi 4:5-6",
        "Behold, I will send you Elijah the prophet before the coming of the great and dreadful day of the LORD: And he shall turn the heart of the fathers to the children, and the heart of the children to their fathers",
    )
}

#[derive(Debug, PartialEq, Eq)]
pub struct OldTestamentClose {
    pub law_of_moses_remembered: bool,
    pub silence_years: u16,
    pub elijah_prophecy: Prophecy<ElijahForerunner>,
}

pub const fn close_old_testament() -> OldTestamentClose {
    OldTestamentClose {
        law_of_moses_remembered: true,
        silence_years: INTERTESTAMENTAL_SILENCE_YEARS,
        elijah_prophecy: prophesy_elijah_forerunner(),
    }
}

/// Executes and verifies the full 4-chapter Malachi witness.
pub fn execute() -> BookWitness {
    let blind = AcceptedAltarOffering::try_from(AltarCandidate {
        animal: "Blind sheep",
        condition: OfferingCondition::Blind,
    });
    let spotless = AcceptedAltarOffering::try_from(AltarCandidate {
        animal: "Unblemished ram",
        condition: OfferingCondition::Unblemished,
    });
    let faithful_marriage = MarriageCovenant {
        spouse_of_youth: "Covenant Wife",
        guards_spirit_in_faithfulness: true,
        lord_is_witness: true,
    };
    let treacherous_marriage = MarriageCovenant {
        spouse_of_youth: "Covenant Wife",
        guards_spirit_in_faithfulness: false,
        lord_is_witness: true,
    };
    let mut crucible = SilverCrucible::unrefined(7);
    let purified = crucible.refine_in_fire();
    let unchanging = witness_unchanging_lord();

    let mut remembrance = BookOfRemembrance::new();
    remembrance.record("Stout Speaker", false, false);
    remembrance.record("Faithful Levite", true, true);
    remembrance.record("God-Fearing Scribe", true, true);

    let sun = SunOfRighteousness::arise();
    let close = close_old_testament();

    let passed = SIX_DISPUTATIONS.len() == 6
        && blind == Err(RejectedBlemish::Blind)
        && spotless.is_ok_and(|o| o.is_pure() && o.animal() == "Unblemished ram")
        && faithful_marriage.honor_check().is_ok()
        && treacherous_marriage.honor_check().is_err()
        && purified
        && crucible.is_pure_silver()
        && crucible.refining_cycles == 7
        && unchanging.essence.name == "I AM THAT I AM"
        && test_tithe_in_storehouse(3).is_err()
        && test_tithe_in_storehouse(10)
            .is_ok_and(|w| w.overflowing_blessing && w.devourer_rebuked && w.vines_retain_fruit)
        && !remembrance.is_empty()
        && remembrance.len() == 2
        && remembrance.entries().contains(&"Faithful Levite")
        && sun.healing_in_wings
        && sun.proud_stubble_burned
        && sun.promise == SUN_OF_RIGHTEOUSNESS_PROMISE
        && close.law_of_moses_remembered
        && close.silence_years == INTERTESTAMENTAL_SILENCE_YEARS
        && close.elijah_prophecy.issued_at == "Malachi 4:5-6";

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn malachi_witness_and_six_disputations() {
        let w = execute();
        amen!(w.id, 39);
        amen!(w.name, "Malachi");
        amen!(w.chapters_modeled, 4);
        amen!(w.passed);

        amen!(SIX_DISPUTATIONS.len(), 6);
        for (idx, d) in SIX_DISPUTATIONS.iter().enumerate() {
            amen!(usize::from(d.number), idx + 1);
        }
        let check = |animal, condition| {
            AcceptedAltarOffering::try_from(AltarCandidate { animal, condition })
        };
        amen!(
            check("Blind goat", OfferingCondition::Blind),
            Err(RejectedBlemish::Blind)
        );
        amen!(
            check("Lame lamb", OfferingCondition::Lame),
            Err(RejectedBlemish::Lame)
        );
        amen!(
            check("Sick bullock", OfferingCondition::Sick),
            Err(RejectedBlemish::Sick)
        );
        amen!(
            check("Torn beast", OfferingCondition::TornOrStolen),
            Err(RejectedBlemish::TornOrStolen)
        );
        let pure = check("Spotless male", OfferingCondition::Unblemished)
            .expect("unblemished offering accepted");
        amen!(pure.is_pure());
    }

    #[test]
    fn refiner_tithe_remembrance_and_elijah_close() {
        let mut silver = SilverCrucible::unrefined(5);
        amen!(!silver.is_pure_silver());
        amen!(silver.refine_in_fire());
        amen!(silver.refining_cycles, 5);

        amen!(test_tithe_in_storehouse(0).is_err());
        amen!(test_tithe_in_storehouse(9).is_err());
        let windows = test_tithe_in_storehouse(10).expect("full tithe opens windows of heaven");
        amen!(windows.overflowing_blessing);
        amen!(windows.devourer_rebuked);

        let mut book = BookOfRemembrance::new();
        amen!(book.is_empty());
        book.record("Scoffer", false, true);
        book.record("Remnant Believer", true, true);
        amen!(book.len(), 1);
        amen!(book.entries(), &["Remnant Believer"]);

        let sun = SunOfRighteousness::arise();
        amen!(sun.healing_in_wings);
        amen!(INTERTESTAMENTAL_SILENCE_YEARS, 400);

        let prophecy = prophesy_elijah_forerunner();
        amen!(prophecy.issued_at, "Malachi 4:5-6");
        let fulfilled = prophecy.fulfill("Matthew 11:14; Luke 1:17");
        amen!(fulfilled.fulfilled_at, "Matthew 11:14; Luke 1:17");
    }
}
