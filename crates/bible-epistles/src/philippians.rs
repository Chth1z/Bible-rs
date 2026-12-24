//! # Book 50: Philippians (4 Chapters)
//!
//! Unbreakable joy from Roman prison chains and the Carmen Christi hymn:
//! - Ch 1: Joy in Roman chains advancing the Gospel ("To live is Christ, and to die is gain").
//! - Ch 2:5-11: **Carmen Christi / Kenosis** typestate (`FormOfGod` -> `empty_self()`
//!   -> `FormOfServant` -> `humble_to_cross()` -> `HighlyExaltedName` at which every
//!   knee bows across heaven, earth, and under the earth).
//! - Ch 3: Counting all fleshly pedigree as loss for knowing Christ and pressing
//!   toward the mark.
//! - Ch 4: "Rejoice in the Lord alway", the Peace of God passing understanding
//!   guarding heart and mind, and doing all things through Christ who strengthens.

use alloc::vec;
use alloc::vec::Vec;

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence};

pub const BOOK_ID: u8 = 50;
pub const NAME: &str = "Philippians";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "Kenosis typestate (FormOfGod -> FormOfServant -> HighlyExaltedName) / Prison Joy / Peace Garrison";

// --- Ch 1: Joy in Roman Prison Chains (Philippians 1:12-21) ---

#[derive(Debug, PartialEq, Eq)]
pub struct RomanPrisonChains {
    pub prisoner: &'static str,
    pub praetorian_guard_heard: bool,
    pub brethren_emboldened: bool,
    pub joy_unbroken: bool,
}

impl RomanPrisonChains {
    pub const fn incarcerate(prisoner: &'static str) -> Self {
        Self {
            prisoner,
            praetorian_guard_heard: true,
            brethren_emboldened: true,
            joy_unbroken: true,
        }
    }
    pub const fn furthers_gospel(&self) -> bool {
        self.praetorian_guard_heard && self.brethren_emboldened && self.joy_unbroken
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExistenceChoice {
    Live,
    Die,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EternalVerdict {
    Christ,
    Gain,
}

impl EternalVerdict {
    pub const fn is_victory(self) -> bool {
        matches!(self, Self::Christ | Self::Gain)
    }
}

/// Philippians 1:21 - "For to me to live is Christ, and to die is gain."
pub const fn to_live_or_die(choice: ExistenceChoice) -> EternalVerdict {
    match choice {
        ExistenceChoice::Live => EternalVerdict::Christ,
        ExistenceChoice::Die => EternalVerdict::Gain,
    }
}

// --- Ch 2:5-11: Carmen Christi / Kenosis Typestate ---

/// Stage 1 (Philippians 2:6): Subsisting in the form of God (*morphe theou*).
#[derive(Debug)]
pub struct FormOfGod {
    essence: &'static Essence,
    pub equality_grasped: bool,
}

impl FormOfGod {
    pub const fn pre_incarnate() -> Self {
        Self {
            essence: &DIVINE_ESSENCE,
            equality_grasped: false,
        }
    }
    pub const fn essence(&self) -> &'static Essence {
        self.essence
    }
    /// Philippians 2:7 - Made himself of no reputation (*ekenosen*) and took the form
    /// of a servant while retaining the immutable divine essence.
    pub const fn empty_self(self) -> FormOfServant {
        FormOfServant {
            essence: self.essence,
            made_in_likeness_of_men: true,
            obedient_in_humility: true,
        }
    }
}

/// Stage 2 (Philippians 2:7-8): Taking the form of a servant (*morphe doulou*).
#[derive(Debug)]
pub struct FormOfServant {
    essence: &'static Essence,
    pub made_in_likeness_of_men: bool,
    pub obedient_in_humility: bool,
}

impl FormOfServant {
    pub const fn essence(&self) -> &'static Essence {
        self.essence
    }
    /// Philippians 2:8-9 - Obedient unto the death of the cross, then highly exalted.
    pub const fn humble_to_cross(self) -> HighlyExaltedName {
        HighlyExaltedName {
            essence: self.essence,
            name: "Jesus Christ is Lord",
            above_every_name: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmicRealm {
    Heaven,
    Earth,
    UnderTheEarth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KneeConfession {
    pub realm: CosmicRealm,
    pub knee_bowed: bool,
    pub tongue_confession: &'static str,
    pub to_glory_of_father: bool,
}

/// Stage 3 (Philippians 2:9-11): The Name above every name.
#[derive(Debug)]
pub struct HighlyExaltedName {
    essence: &'static Essence,
    pub name: &'static str,
    pub above_every_name: bool,
}

impl HighlyExaltedName {
    pub const fn essence(&self) -> &'static Essence {
        self.essence
    }
    pub const fn bow_knee(&self, realm: CosmicRealm) -> KneeConfession {
        KneeConfession {
            realm,
            knee_bowed: true,
            tongue_confession: self.name,
            to_glory_of_father: true,
        }
    }
    pub const fn universal_homage(&self) -> [KneeConfession; 3] {
        [
            self.bow_knee(CosmicRealm::Heaven),
            self.bow_knee(CosmicRealm::Earth),
            self.bow_knee(CosmicRealm::UnderTheEarth),
        ]
    }
    pub const fn impart_strength(&self) -> ChristStrength {
        ChristStrength { source: self.name }
    }
}

// --- Ch 3: Pedigree Counted as Loss & Pressing Toward the Mark (Phil 3:4-14) ---

/// Non-`Copy` sevenfold fleshly pedigree surrendered permanently as loss.
#[derive(Debug)]
pub struct FleshPedigree {
    pub circumcised_eighth_day: bool,
    pub stock_of_israel: bool,
    pub tribe_of_benjamin: bool,
    pub hebrew_of_hebrews: bool,
    pub pharisee_of_law: bool,
    pub zealous_persecutor: bool,
    pub blameless_by_law: bool,
}

impl FleshPedigree {
    pub const fn paul_credentials() -> Self {
        Self {
            circumcised_eighth_day: true,
            stock_of_israel: true,
            tribe_of_benjamin: true,
            hebrew_of_hebrews: true,
            pharisee_of_law: true,
            zealous_persecutor: true,
            blameless_by_law: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerClassification {
    LossAndDung,
    ExcellencyOfKnowingChrist,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PedigreeAccounting {
    pub credentials_counted_loss: usize,
    pub flesh_verdict: LedgerClassification,
    pub supreme_gain: LedgerClassification,
}

pub fn count_all_as_loss(pedigree: FleshPedigree) -> PedigreeAccounting {
    let flags = [
        pedigree.circumcised_eighth_day,
        pedigree.stock_of_israel,
        pedigree.tribe_of_benjamin,
        pedigree.hebrew_of_hebrews,
        pedigree.pharisee_of_law,
        pedigree.zealous_persecutor,
        pedigree.blameless_by_law,
    ];
    PedigreeAccounting {
        credentials_counted_loss: flags.iter().filter(|&&held| held).count(),
        flesh_verdict: LedgerClassification::LossAndDung,
        supreme_gain: LedgerClassification::ExcellencyOfKnowingChrist,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct HighCallingRunner {
    pub things_behind: Vec<&'static str>,
    pub forward_strides: u32,
    pub eyes_on_prize: bool,
}

impl HighCallingRunner {
    pub fn begin(past_items: Vec<&'static str>) -> Self {
        Self {
            things_behind: past_items,
            forward_strides: 0,
            eyes_on_prize: false,
        }
    }
    pub fn press_toward_mark(&mut self, strides: u32) {
        self.things_behind.clear();
        self.forward_strides = self.forward_strides.saturating_add(strides);
        if strides > 0 {
            self.eyes_on_prize = true;
        }
    }
}

// --- Ch 4: Rejoice Alway, Peace Garrison, & Strength in Christ (Phil 4:4-13) ---

pub const REJOICE_COMMAND: &str = "Rejoice in the Lord alway: and again I say, Rejoice.";
pub const THINK_ON_THESE_THINGS: [&str; 8] = [
    "True",
    "Honest",
    "Just",
    "Pure",
    "Lovely",
    "Of good report",
    "Virtue",
    "Praise",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Circumstance {
    Abased,
    Abounding,
    Full,
    Hungry,
    InChains,
}

pub const fn rejoice_in_lord(_state: Circumstance) -> bool {
    true
}

#[derive(Debug, PartialEq, Eq)]
pub struct Anxiety {
    pub care: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PeaceOfGod {
    pub passes_all_understanding: bool,
    pub anxieties_surrendered: usize,
    granted_by_prayer: bool,
}

impl PeaceOfGod {
    pub const fn guard_heart_and_mind(&self) -> GuardedHeartAndMind<'_> {
        GuardedHeartAndMind {
            heart_guarded: self.granted_by_prayer,
            mind_guarded: self.granted_by_prayer,
            garrison: self,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct GuardedHeartAndMind<'a> {
    pub heart_guarded: bool,
    pub mind_guarded: bool,
    garrison: &'a PeaceOfGod,
}

impl GuardedHeartAndMind<'_> {
    pub const fn peace_surpasses_understanding(&self) -> bool {
        self.garrison.passes_all_understanding
    }
}

pub fn pray_with_thanksgiving(
    anxieties: Vec<Anxiety>,
    with_thanksgiving: bool,
) -> Option<PeaceOfGod> {
    if !with_thanksgiving {
        return None;
    }
    let count = anxieties.len();
    drop(anxieties);
    Some(PeaceOfGod {
        passes_all_understanding: true,
        anxieties_surrendered: count,
        granted_by_prayer: true,
    })
}

/// Unforgeable token of Christ's strengthening power (Philippians 4:13).
#[derive(Debug)]
pub struct ChristStrength {
    source: &'static str,
}

impl ChristStrength {
    pub const fn source(&self) -> &'static str {
        self.source
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HumanWeaknessError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnduredOutcome {
    pub circumstance: Circumstance,
    pub strengthened_by_christ: bool,
    pub strength_source: &'static str,
}

pub const fn try_in_own_strength(
    state: Circumstance,
) -> Result<EnduredOutcome, HumanWeaknessError> {
    match state {
        Circumstance::Abounding | Circumstance::Full => Ok(EnduredOutcome {
            circumstance: state,
            strengthened_by_christ: false,
            strength_source: "Self",
        }),
        Circumstance::Abased | Circumstance::Hungry | Circumstance::InChains => {
            Err(HumanWeaknessError)
        }
    }
}

/// Philippians 4:13 - "I can do all things through Christ which strengtheneth me."
pub const fn do_all_things_through_christ(
    strength: &ChristStrength,
    state: Circumstance,
) -> EnduredOutcome {
    EnduredOutcome {
        circumstance: state,
        strengthened_by_christ: true,
        strength_source: strength.source(),
    }
}

pub fn execute() -> BookWitness {
    let prison = RomanPrisonChains::incarcerate("Paul");
    let ch1_ok = prison.furthers_gospel()
        && to_live_or_die(ExistenceChoice::Live) == EternalVerdict::Christ
        && to_live_or_die(ExistenceChoice::Die) == EternalVerdict::Gain
        && to_live_or_die(ExistenceChoice::Live).is_victory()
        && to_live_or_die(ExistenceChoice::Die).is_victory();

    let pre = FormOfGod::pre_incarnate();
    let pre_divine = core::ptr::eq(pre.essence(), &DIVINE_ESSENCE) && !pre.equality_grasped;
    let servant = pre.empty_self();
    let servant_divine = core::ptr::eq(servant.essence(), &DIVINE_ESSENCE)
        && servant.made_in_likeness_of_men
        && servant.obedient_in_humility;
    let exalted = servant.humble_to_cross();
    let homage = exalted.universal_homage();
    let ch2_ok = pre_divine
        && servant_divine
        && core::ptr::eq(exalted.essence(), &DIVINE_ESSENCE)
        && exalted.above_every_name
        && homage
            .iter()
            .all(|k| k.knee_bowed && k.to_glory_of_father && k.tongue_confession == exalted.name);

    let ledger = count_all_as_loss(FleshPedigree::paul_credentials());
    let mut runner = HighCallingRunner::begin(vec!["Past boasts", "Former regrets"]);
    runner.press_toward_mark(7);
    let ch3_ok = ledger.credentials_counted_loss == 7
        && ledger.flesh_verdict == LedgerClassification::LossAndDung
        && ledger.supreme_gain == LedgerClassification::ExcellencyOfKnowingChrist
        && runner.things_behind.is_empty()
        && runner.forward_strides == 7
        && runner.eyes_on_prize;

    let all_states = [
        Circumstance::Abased,
        Circumstance::Abounding,
        Circumstance::Full,
        Circumstance::Hungry,
        Circumstance::InChains,
    ];
    let anxieties = vec![
        Anxiety {
            care: "Imprisonment",
        },
        Anxiety { care: "Daily need" },
    ];
    let peace_ok = pray_with_thanksgiving(anxieties, true).is_some_and(|peace| {
        let guarded = peace.guard_heart_and_mind();
        guarded.heart_guarded
            && guarded.mind_guarded
            && guarded.peace_surpasses_understanding()
            && peace.anxieties_surrendered == 2
    });
    let strength = exalted.impart_strength();
    let ch4_ok = all_states.iter().all(|&s| rejoice_in_lord(s))
        && peace_ok
        && try_in_own_strength(Circumstance::InChains) == Err(HumanWeaknessError)
        && all_states.iter().all(|&s| {
            let out = do_all_things_through_christ(&strength, s);
            out.strengthened_by_christ && out.strength_source == exalted.name
        });

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_ok && ch4_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn philippians_witness_and_kenosis_homage() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        let exalted = FormOfGod::pre_incarnate().empty_self().humble_to_cross();
        let homage = exalted.universal_homage();
        amen!(homage[0].realm, CosmicRealm::Heaven);
        amen!(homage[1].realm, CosmicRealm::Earth);
        amen!(homage[2].realm, CosmicRealm::UnderTheEarth);
        amen!(homage.iter().all(|k| k.knee_bowed));
    }

    #[test]
    fn philippians_prayer_and_strength_edge_cases() {
        amen!(pray_with_thanksgiving(vec![Anxiety { care: "Fear" }], false).is_none());
        amen!(
            try_in_own_strength(Circumstance::Hungry),
            Err(HumanWeaknessError)
        );
        amen!(
            try_in_own_strength(Circumstance::Abased),
            Err(HumanWeaknessError)
        );
        let cmd = REJOICE_COMMAND;
        amen!(cmd.contains("Rejoice"));
        amen!(THINK_ON_THESE_THINGS[0], "True");
    }
}
