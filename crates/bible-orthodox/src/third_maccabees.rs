//! # Book 78: 3 Maccabees (7 Chapters)
//!
//! - **Ch. 1–2**: Battle of Raphia; Ptolemy IV Philopator halted and paralyzed before entering
//!   the Jerusalem [`HolyOfHolies`] in answer to High Priest Simon's prayer; compulsory census
//!   and branding with the ivy leaf of Dionysus resisted by faithful Jews.
//! - **Ch. 3–4**: Royal decree of extermination across Egypt; Jews herded into the Alexandria
//!   hippodrome while royal scribes in [`ScribeRegistry`] exhaust papyrus and pens after 40 days.
//! - **Ch. 5**: Keeper Hermon drugs **500 war elephants** with unmixed wine and frankincense;
//!   God twice stalls the slaughter through deep royal sleep and sudden oblivion.
//! - **Ch. 6–7**: Aged priest [`EleazarPrayer`] invokes five Old Testament deliverances;
//!   **two glorious angels** descend and turn the 500 elephants back upon the armed persecutors,
//!   triggering a royal reversal, restitution of property, and an annual [`DeliveranceFestival`].

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 78;
pub const NAME: &str = "3 Maccabees";
pub const CHAPTERS: u16 = 7;
pub const PATTERN: &str = "HolyOfHolies access guard / Exhausted ScribeRegistry / 500-elephant typestate reversal / Two-angel intervention";

/// 3 Maccabees 5:2 — Exact number of war elephants marshaled against the Jews in Alexandria.
pub const WAR_ELEPHANTS_COUNT: u16 = 500;
/// 3 Maccabees 4:15 — Continuous days spent registering Jews until writing supplies ran out.
pub const REGISTRATION_DAYS: u8 = 40;
/// 3 Maccabees 6:30 — Days of the deliverance banquet financed by Ptolemy IV.
pub const BANQUET_DAYS: u8 = 7;

pub const SIMON_INVOCATION: &str =
    "Lord, Lord, King of the heavens, and Sovereign of all creation, holy among the holy ones";
pub const ELEAZAR_INVOCATION: &str =
    "King of great power, Almighty God Most High, governing all creation with mercy";

// --- Ch. 1–2: Jerusalem Holy of Holies Guard & Dionysus Ivy-Leaf Decree ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempleVisitor {
    HighPriestOnDayOfAtonement { name: &'static str },
    ForeignMonarch { name: &'static str },
    Pilgrim { name: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthorizedEntry {
    pub officiant: &'static str,
    pub once_a_year: bool,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SanctuaryStrike {
    UnauthorizedLayperson,
    /// 3 Maccabees 2:21–22 — Ptolemy IV shaken like a reed, paralyzed, and struck speechless.
    ParalyzedLikeAReed {
        intruder: &'static str,
        speechless: bool,
        dragged_out_by_guards: bool,
    },
}

/// 3 Maccabees 2:1–20 — High Priest Simon's intercession recounting past divine judgments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimonsPrayer {
    pub officiant: &'static str,
    pub cited_judgments: [&'static str; 3],
}

impl SimonsPrayer {
    pub const AT_JERUSALEM: Self = Self {
        officiant: "Simon the High Priest",
        cited_judgments: [
            "Sodom and Gomorrah",
            "Pharaoh at the Red Sea",
            "Sennacherib",
        ],
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HolyOfHolies;

impl HolyOfHolies {
    pub const fn new() -> Self {
        Self
    }

    /// 3 Maccabees 1:11, 2:21–22 — Bars foreign trespassers; strikes down Ptolemy IV.
    pub const fn attempt_entry(
        &self,
        visitor: TempleVisitor,
        _prayer: &SimonsPrayer,
    ) -> Result<AuthorizedEntry, SanctuaryStrike> {
        match visitor {
            TempleVisitor::HighPriestOnDayOfAtonement { name } => Ok(AuthorizedEntry {
                officiant: name,
                once_a_year: true,
                reference: "3 Maccabees 1:11",
            }),
            TempleVisitor::ForeignMonarch { name } => Err(SanctuaryStrike::ParalyzedLikeAReed {
                intruder: name,
                speechless: true,
                dragged_out_by_guards: true,
            }),
            TempleVisitor::Pilgrim { .. } => Err(SanctuaryStrike::UnauthorizedLayperson),
        }
    }
}

/// 3 Maccabees 2:28–33 — Poll-tax demotion and branding with the ivy leaf of Dionysus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DionysusChoice {
    RefuseIvyLeafBrand,
    SubmitToIdolInitiation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantStanding {
    SteadfastUnderPersecution,
    ApostateExpelledByCommunity,
}

pub const fn evaluate_dionysus_decree(choice: DionysusChoice) -> CovenantStanding {
    match choice {
        DionysusChoice::RefuseIvyLeafBrand => CovenantStanding::SteadfastUnderPersecution,
        DionysusChoice::SubmitToIdolInitiation => CovenantStanding::ApostateExpelledByCommunity,
    }
}

// --- Ch. 3–4: Alexandria Hippodrome & Exhausted Scribe Registry ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuppliesExhausted {
    pub days_elapsed: u8,
    pub names_recorded: usize,
    pub reason: &'static str,
}

/// 3 Maccabees 4:14–20 — Royal scribes run out of papyrus and reed pens after 40 days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScribeRegistry {
    papyrus_remaining: usize,
    reed_pens_remaining: usize,
    days_elapsed: u8,
    registered: Vec<&'static str>,
}

impl ScribeRegistry {
    pub fn with_royal_supplies(papyrus_sheets: usize, reed_pens: usize) -> Self {
        Self {
            papyrus_remaining: papyrus_sheets,
            reed_pens_remaining: reed_pens,
            days_elapsed: 0,
            registered: Vec::new(),
        }
    }

    pub fn try_register_household(
        &mut self,
        household: &'static str,
    ) -> Result<usize, SuppliesExhausted> {
        if self.papyrus_remaining == 0 || self.reed_pens_remaining == 0 {
            return Err(SuppliesExhausted {
                days_elapsed: self.days_elapsed,
                names_recorded: self.registered.len(),
                reason: "3 Maccabees 4:20 - Paper and pens ran out by invincible Providence",
            });
        }
        self.papyrus_remaining -= 1;
        self.reed_pens_remaining -= 1;
        self.days_elapsed = REGISTRATION_DAYS;
        self.registered.push(household);
        Ok(self.registered.len())
    }

    pub fn recorded_count(&self) -> usize {
        self.registered.len()
    }
}

// --- Ch. 5: 500 Drugged War Elephants & Triple Providential Intervention ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvidentialDelay {
    FirstMorningDeepRoyalSleep,
    SecondMorningSuddenOblivion,
    ThirdMorningAngelicDescent,
}

impl ProvidentialDelay {
    pub const ALL: [Self; 3] = [
        Self::FirstMorningDeepRoyalSleep,
        Self::SecondMorningSuddenOblivion,
        Self::ThirdMorningAngelicDescent,
    ];

    pub const fn reference(self) -> &'static str {
        match self {
            Self::FirstMorningDeepRoyalSleep => "3 Maccabees 5:11-12",
            Self::SecondMorningSuddenOblivion => "3 Maccabees 5:27-28",
            Self::ThirdMorningAngelicDescent => "3 Maccabees 6:18-21",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeTarget {
    None,
    HippodromeJews,
    RoyalArmedForces,
}

#[derive(Debug)]
pub struct Sober;
#[derive(Debug)]
pub struct DruggedWithWineAndFrankincense;
#[derive(Debug)]
pub struct TurnedUponPersecutors;

/// 3 Maccabees 5:2–6:21 — Typestate modeling Hermon's 500 war elephants from drugging to reversal.
#[derive(Debug)]
pub struct ElephantHerd<State> {
    pub count: u16,
    pub keeper: &'static str,
    pub target: ChargeTarget,
    _state: PhantomData<State>,
}

impl ElephantHerd<Sober> {
    pub const fn muster_five_hundred(keeper: &'static str) -> Self {
        Self {
            count: WAR_ELEPHANTS_COUNT,
            keeper,
            target: ChargeTarget::None,
            _state: PhantomData,
        }
    }

    /// 3 Maccabees 5:2, 10 — Drugged with unmixed wine and handfuls of frankincense.
    pub const fn drug_with_wine_and_frankincense(
        self,
    ) -> ElephantHerd<DruggedWithWineAndFrankincense> {
        ElephantHerd {
            count: self.count,
            keeper: self.keeper,
            target: ChargeTarget::HippodromeJews,
            _state: PhantomData,
        }
    }
}

// --- Ch. 6: Eleazar's Prayer & Two Angels Reversing the 500 Elephants ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecedentDeliverance {
    PharaohAtRedSea,
    SennacheribBeforeJerusalem,
    ThreeYouthsInBabylonFurnace,
    DanielInLionsDen,
    JonahInGreatFish,
}

impl PrecedentDeliverance {
    pub const ALL: [Self; 5] = [
        Self::PharaohAtRedSea,
        Self::SennacheribBeforeJerusalem,
        Self::ThreeYouthsInBabylonFurnace,
        Self::DanielInLionsDen,
        Self::JonahInGreatFish,
    ];
}

/// 3 Maccabees 6:1–15 — Aged priest Eleazar's prayer inside the Alexandria Hippodrome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EleazarPrayer {
    pub priest: &'static str,
    pub invocation: &'static str,
    pub precedents: [PrecedentDeliverance; 5],
}

impl EleazarPrayer {
    pub const IN_HIPPODROME: Self = Self {
        priest: "Eleazar",
        invocation: ELEAZAR_INVOCATION,
        precedents: PrecedentDeliverance::ALL,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoAngelsAppearance {
    pub intercessor: &'static str,
    pub angel_count: u8,
    pub visible_to_persecutors: bool,
    pub invisible_to_jews: bool,
    pub chains_of_fear_bound_army: bool,
}

/// 3 Maccabees 6:18–21 — Two glorious angels answer Eleazar and turn the 500 elephants back.
pub const fn intervene_with_two_angels(
    herd: ElephantHerd<DruggedWithWineAndFrankincense>,
    prayer: &EleazarPrayer,
) -> (ElephantHerd<TurnedUponPersecutors>, TwoAngelsAppearance) {
    let reversed = ElephantHerd {
        count: herd.count,
        keeper: herd.keeper,
        target: ChargeTarget::RoyalArmedForces,
        _state: PhantomData,
    };
    let angels = TwoAngelsAppearance {
        intercessor: prayer.priest,
        angel_count: 2,
        visible_to_persecutors: true,
        invisible_to_jews: true,
        chains_of_fear_bound_army: true,
    };
    (reversed, angels)
}

impl ElephantHerd<TurnedUponPersecutors> {
    pub const fn trampled_persecutors_instead(&self) -> bool {
        matches!(self.target, ChargeTarget::RoyalArmedForces) && self.count == WAR_ELEPHANTS_COUNT
    }
}

// --- Ch. 7: Royal Reversal, Property Restitution, & Festival of Deliverance ---

#[derive(Debug)]
pub struct ExterminationOrder;
#[derive(Debug)]
pub struct DeliveranceCharter;

#[derive(Debug)]
pub struct RoyalDecree<State> {
    pub monarch: &'static str,
    pub prisoners_freed: bool,
    pub property_restored: bool,
    _state: PhantomData<State>,
}

impl RoyalDecree<ExterminationOrder> {
    pub const fn issue_against_jews(monarch: &'static str) -> Self {
        Self {
            monarch,
            prisoners_freed: false,
            property_restored: false,
            _state: PhantomData,
        }
    }

    /// 3 Maccabees 6:22–29, 7:1–9 — Ptolemy's rage turns to pity upon witnessing the two angels.
    pub const fn reverse_in_repentance(
        self,
        _angels: &TwoAngelsAppearance,
        _herd: &ElephantHerd<TurnedUponPersecutors>,
    ) -> RoyalDecree<DeliveranceCharter> {
        RoyalDecree {
            monarch: self.monarch,
            prisoners_freed: true,
            property_restored: true,
            _state: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveranceFestival {
    pub location: &'static str,
    pub royal_banquet_days: u8,
    pub annual_memorial: bool,
    pub apostates_judged: u16,
}

impl RoyalDecree<DeliveranceCharter> {
    /// 3 Maccabees 6:30–40, 7:10–23 — Establishes the annual festival of deliverance at Ptolemais.
    pub const fn proclaim_festival(&self) -> DeliveranceFestival {
        DeliveranceFestival {
            location: "Ptolemais (Rose-bearing place)",
            royal_banquet_days: BANQUET_DAYS,
            annual_memorial: self.prisoners_freed && self.property_restored,
            apostates_judged: 300,
        }
    }
}

pub fn execute() -> BookWitness {
    let sanctuary = HolyOfHolies::new();
    let simon = SimonsPrayer::AT_JERUSALEM;
    let ptolemy_halted = matches!(
        sanctuary.attempt_entry(
            TempleVisitor::ForeignMonarch {
                name: "Ptolemy IV Philopator"
            },
            &simon
        ),
        Err(SanctuaryStrike::ParalyzedLikeAReed {
            speechless: true,
            dragged_out_by_guards: true,
            ..
        })
    );
    let high_priest_ok = simon.cited_judgments.len() == 3
        && sanctuary
            .attempt_entry(
                TempleVisitor::HighPriestOnDayOfAtonement { name: "Simon" },
                &simon,
            )
            .is_ok_and(|entry| entry.once_a_year);
    let standing_ok = evaluate_dionysus_decree(DionysusChoice::RefuseIvyLeafBrand)
        == CovenantStanding::SteadfastUnderPersecution
        && evaluate_dionysus_decree(DionysusChoice::SubmitToIdolInitiation)
            == CovenantStanding::ApostateExpelledByCommunity;

    let mut registry = ScribeRegistry::with_royal_supplies(2, 2);
    let households = [
        "Alexandrian Elders",
        "Delta Households",
        "Upper Egypt Remnant",
    ];
    let mut exhausted = false;
    for household in households {
        if registry.try_register_household(household).is_err() {
            exhausted = true;
        }
    }
    let registry_ok = exhausted && registry.recorded_count() == 2;
    let delays_ok = ProvidentialDelay::ALL.len() == 3
        && ProvidentialDelay::ALL
            .iter()
            .all(|d| d.reference().starts_with("3 Maccabees"));

    let drugged = ElephantHerd::muster_five_hundred("Hermon").drug_with_wine_and_frankincense();
    let (reversed, angels) = intervene_with_two_angels(drugged, &EleazarPrayer::IN_HIPPODROME);
    let reversal_ok = reversed.trampled_persecutors_instead()
        && angels.intercessor == "Eleazar"
        && angels.angel_count == 2
        && angels.visible_to_persecutors
        && angels.chains_of_fear_bound_army
        && EleazarPrayer::IN_HIPPODROME.precedents.len() == 5;

    let charter = RoyalDecree::issue_against_jews("Ptolemy IV Philopator")
        .reverse_in_repentance(&angels, &reversed);
    let festival = charter.proclaim_festival();
    let festival_ok = charter.prisoners_freed
        && charter.property_restored
        && festival.royal_banquet_days == 7
        && festival.annual_memorial
        && festival.apostates_judged == 300
        && SIMON_INVOCATION.contains("King of the heavens")
        && ELEAZAR_INVOCATION.contains("Almighty God Most High");

    let passed = ptolemy_halted
        && high_priest_ok
        && standing_ok
        && registry_ok
        && delays_ok
        && reversal_ok
        && festival_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn third_maccabees_witness_and_temple_protection() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let sanctuary = HolyOfHolies::new();
        let strike = sanctuary
            .attempt_entry(
                TempleVisitor::ForeignMonarch { name: "Ptolemy IV" },
                &SimonsPrayer::AT_JERUSALEM,
            )
            .expect_err("foreign monarch barred from Holy of Holies");
        amen!(matches!(
            strike,
            SanctuaryStrike::ParalyzedLikeAReed {
                intruder: "Ptolemy IV",
                speechless: true,
                dragged_out_by_guards: true
            }
        ));
        let pilgrim = sanctuary
            .attempt_entry(
                TempleVisitor::Pilgrim { name: "Layman" },
                &SimonsPrayer::AT_JERUSALEM,
            )
            .expect_err("layperson barred from Holy of Holies");
        amen!(pilgrim, SanctuaryStrike::UnauthorizedLayperson);
    }

    #[test]
    fn hippodrome_supplies_exhaustion_and_elephant_reversal() {
        let mut reg = ScribeRegistry::with_royal_supplies(1, 3);
        amen!(reg.try_register_household("House of Levi").is_ok());
        let err = reg
            .try_register_household("House of Judah")
            .expect_err("papyrus exhausted");
        amen!(err.days_elapsed, REGISTRATION_DAYS);
        amen!(err.names_recorded, 1);

        let herd = ElephantHerd::muster_five_hundred("Hermon").drug_with_wine_and_frankincense();
        amen!(herd.target, ChargeTarget::HippodromeJews);
        let (turned, angels) = intervene_with_two_angels(herd, &EleazarPrayer::IN_HIPPODROME);
        amen!(turned.count, 500);
        amen!(turned.target, ChargeTarget::RoyalArmedForces);
        amen!(turned.trampled_persecutors_instead());
        amen!(angels.angel_count, 2);

        let charter =
            RoyalDecree::issue_against_jews("Ptolemy IV").reverse_in_repentance(&angels, &turned);
        let feast = charter.proclaim_festival();
        amen!(feast.annual_memorial);
        amen!(feast.royal_banquet_days, 7);
    }
}
