//! # Book 54: 1 Timothy (6 Chapters)
//!
//! Lawful use of the Law and Paul as chief of sinners saved by mercy (Ch 1), "One God,
//! and one mediator between God and men, the man Christ Jesus" (Ch 2:5), complete Overseer
//! and Deacon qualification validators plus the six-fold Mystery of Godliness (Ch 3),
//! youthful example in word, conduct, love, spirit, faith, and purity (Ch 4:12), widow
//! care and two-or-three witnesses for accusing an elder (Ch 5), contentment versus the
//! love of money as the root of all kinds of evil (Ch 6:10), and fighting the good fight
//! of faith (Ch 6:12).

use alloc::vec::Vec;
use core::cmp::Ordering;

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence, Human};

pub const BOOK_ID: u8 = 54;
pub const NAME: &str = "1 Timothy";
pub const CHAPTERS: u16 = 6;
pub const PATTERN: &str = "Unique OneMediator bridge / Overseer & Deacon validators / YouthfulExample 6-fold check / Love-of-money root guard";

pub const ONE_MEDIATOR_TRUTH: &str =
    "For there is one God, and one mediator between God and men, the man Christ Jesus";
pub const LOVE_OF_MONEY_WARNING: &str = "For the love of money is the root of all evil";
pub const GOOD_FIGHT_CHARGE: &str = "Fight the good fight of faith, lay hold on eternal life";

pub const MYSTERY_OF_GODLINESS: [&str; 6] = [
    "God was manifest in the flesh",
    "Justified in the Spirit",
    "Seen of angels",
    "Preached unto the Gentiles",
    "Believed on in the world",
    "Received up into glory",
];

// --- Ch 1: Lawful Use of the Law & Chief of Sinners ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LawTarget {
    RighteousMan,
    LawlessAndDisobedient,
}

/// 1 Tim 1:8-9 - The law is good if used lawfully: made not for a righteous man, but for the lawless.
pub const fn law_applies_condemnation(target: LawTarget) -> bool {
    matches!(target, LawTarget::LawlessAndDisobedient)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulSaying {
    pub sinner_rank: &'static str,
    pub saved_by_mercy: bool,
    pub pattern_for_future_believers: bool,
}

pub const fn paul_pattern_of_mercy() -> FaithfulSaying {
    FaithfulSaying {
        sinner_rank: "Chief of sinners",
        saved_by_mercy: true,
        pattern_for_future_believers: true,
    }
}

// --- Ch 2: One God and One Mediator (1 Tim 2:5-6) ---

/// Sealed singleton representing the unique Mediator between God and men: the man Christ Jesus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChristJesusMediator {
    _unique: (),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediationBridge {
    pub god_name: &'static str,
    pub human_name: &'static str,
    pub mediator: &'static str,
    pub gave_himself_ransom_for_all: bool,
}

impl ChristJesusMediator {
    pub const fn sole_mediator() -> Self {
        Self { _unique: () }
    }

    /// 1 Tim 2:5-6 - Bridges the eternal [`DIVINE_ESSENCE`] and fallen [`Human`] solely in Christ Jesus.
    pub fn mediate(
        &self,
        essence: &'static Essence,
        human: &Human,
    ) -> Result<MediationBridge, &'static str> {
        if !core::ptr::eq(essence, &DIVINE_ESSENCE) || essence.name != DIVINE_ESSENCE.name {
            return Err("1 Tim 2:5 - There is only one God");
        }
        Ok(MediationBridge {
            god_name: essence.name,
            human_name: human.name,
            mediator: "The man Christ Jesus",
            gave_himself_ransom_for_all: true,
        })
    }
}

// --- Ch 3: Overseer & Deacon Qualification Validators ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverseerCandidate {
    pub name: &'static str,
    pub blameless: bool,
    pub husband_of_one_wife: bool,
    pub vigilant_sober_orderly: bool,
    pub given_to_hospitality: bool,
    pub apt_to_teach: bool,
    pub not_given_to_wine_or_striker: bool,
    pub not_greedy_of_filthy_lucre: bool,
    pub rules_own_house_well: bool,
    pub not_a_novice: bool,
    pub good_report_outside: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeaconCandidate {
    pub name: &'static str,
    pub grave: bool,
    pub not_doubletongued: bool,
    pub not_given_to_much_wine: bool,
    pub not_greedy_of_filthy_lucre: bool,
    pub holds_mystery_of_faith_purely: bool,
    pub first_proved_blameless: bool,
    pub rules_household_well: bool,
}

/// Validated overseer (bishop). Private fields prevent bypassing [`validate_overseer`].
///
/// ```compile_fail
/// use bible_epistles::first_timothy::OrdainedOverseer;
///
/// let _bypass = OrdainedOverseer { name: "Unqualified Novice" };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdainedOverseer {
    name: &'static str,
}
impl OrdainedOverseer {
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// Validated deacon. Private fields prevent bypassing [`validate_deacon`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdainedDeacon {
    name: &'static str,
}
impl OrdainedDeacon {
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// 1 Tim 3:1-7 - Validates every scriptural qualification of an overseer.
pub fn validate_overseer(c: OverseerCandidate) -> Result<OrdainedOverseer, Vec<&'static str>> {
    let checks = [
        (c.blameless, "Must be blameless (1 Tim 3:2)"),
        (
            c.husband_of_one_wife,
            "Must be the husband of one wife (1 Tim 3:2)",
        ),
        (
            c.vigilant_sober_orderly,
            "Must be vigilant, sober, of good behaviour (1 Tim 3:2)",
        ),
        (
            c.given_to_hospitality,
            "Must be given to hospitality (1 Tim 3:2)",
        ),
        (c.apt_to_teach, "Must be apt to teach (1 Tim 3:2)"),
        (
            c.not_given_to_wine_or_striker,
            "Must not be given to wine nor a striker (1 Tim 3:3)",
        ),
        (
            c.not_greedy_of_filthy_lucre,
            "Must not be greedy of filthy lucre (1 Tim 3:3)",
        ),
        (
            c.rules_own_house_well,
            "Must rule his own house well (1 Tim 3:4-5)",
        ),
        (
            c.not_a_novice,
            "Not a novice, lest lifted up with pride (1 Tim 3:6)",
        ),
        (
            c.good_report_outside,
            "Must have a good report of them which are without (1 Tim 3:7)",
        ),
    ];
    let deficits: Vec<&'static str> = checks
        .into_iter()
        .filter_map(|(ok, msg)| (!ok).then_some(msg))
        .collect();
    if deficits.is_empty() {
        Ok(OrdainedOverseer { name: c.name })
    } else {
        Err(deficits)
    }
}

/// 1 Tim 3:8-13 - Validates every scriptural qualification of a deacon.
pub fn validate_deacon(c: DeaconCandidate) -> Result<OrdainedDeacon, Vec<&'static str>> {
    let checks = [
        (c.grave, "Must be grave (1 Tim 3:8)"),
        (c.not_doubletongued, "Must not be doubletongued (1 Tim 3:8)"),
        (
            c.not_given_to_much_wine,
            "Must not be given to much wine (1 Tim 3:8)",
        ),
        (
            c.not_greedy_of_filthy_lucre,
            "Must not be greedy of filthy lucre (1 Tim 3:8)",
        ),
        (
            c.holds_mystery_of_faith_purely,
            "Must hold mystery of faith in pure conscience (1 Tim 3:9)",
        ),
        (
            c.first_proved_blameless,
            "Must first be proved blameless (1 Tim 3:10)",
        ),
        (
            c.rules_household_well,
            "Must rule children and house well (1 Tim 3:12)",
        ),
    ];
    let deficits: Vec<&'static str> = checks
        .into_iter()
        .filter_map(|(ok, msg)| (!ok).then_some(msg))
        .collect();
    if deficits.is_empty() {
        Ok(OrdainedDeacon { name: c.name })
    } else {
        Err(deficits)
    }
}

// --- Ch 4-5: Youthful Example (4:12), Widow Care, & Two-or-Three Witnesses ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExerciseKind {
    BodilyExercise,
    Godliness,
}

impl ExerciseKind {
    const fn profit_scope(self) -> u8 {
        match self {
            Self::BodilyExercise => 1,
            Self::Godliness => 2,
        }
    }
}

impl Ord for ExerciseKind {
    fn cmp(&self, other: &Self) -> Ordering {
        self.profit_scope().cmp(&other.profit_scope())
    }
}

impl PartialOrd for ExerciseKind {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 1 Tim 4:12 - "Let no man despise thy youth; but be thou an example of the believers,
/// in word, in conversation, in charity, in spirit, in faith, in purity."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YouthfulExample {
    pub in_word: bool,
    pub in_conversation: bool,
    pub in_charity: bool,
    pub in_spirit: bool,
    pub in_faith: bool,
    pub in_purity: bool,
}

impl YouthfulExample {
    pub const fn exemplary_count(&self) -> u8 {
        self.in_word as u8
            + self.in_conversation as u8
            + self.in_charity as u8
            + self.in_spirit as u8
            + self.in_faith as u8
            + self.in_purity as u8
    }

    pub const fn let_no_man_despise_youth(&self) -> bool {
        self.exemplary_count() == 6
    }
}

/// 1 Tim 5:9-10 - Widow indeed eligibility for church enrollment.
pub const fn qualifies_as_widow_indeed(
    age: u8,
    has_supporting_family: bool,
    well_reported_for_good_works: bool,
) -> bool {
    age >= 60 && !has_supporting_family && well_reported_for_good_works
}

/// 1 Tim 5:19 - "Against an elder receive not an accusation, but before two or three witnesses."
pub const fn receive_accusation_against_elder(
    elder: &'static str,
    witnesses: &[&'static str],
) -> Result<(&'static str, usize), &'static str> {
    if witnesses.len() < 2 {
        return Err("1 Tim 5:19 - Requires at least two or three witnesses");
    }
    Ok((elder, witnesses.len()))
}

// --- Ch 6: Contentment, Love of Money Root of Evil (6:10), & Good Fight (6:12) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyHeart {
    ContentSteward { silver_talents: u64 },
    LoveOfMoney { silver_talents: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WealthAssessment {
    GodlinessWithContentmentIsGreatGain,
    RootOfAllKindsOfEvil,
}

/// 1 Tim 6:6-10 - Money itself is neutral; the *love of money* is the root of all kinds of evil.
pub const fn evaluate_money_heart(heart: MoneyHeart) -> WealthAssessment {
    match heart {
        MoneyHeart::ContentSteward { .. } => WealthAssessment::GodlinessWithContentmentIsGreatGain,
        MoneyHeart::LoveOfMoney { .. } => WealthAssessment::RootOfAllKindsOfEvil,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoodFightOutcome {
    pub fled_covetousness: bool,
    pub laid_hold_on_eternal_life: bool,
    pub good_profession_witnessed: bool,
    pub deposit_guarded: bool,
}

/// 1 Tim 6:11-12, 20 - Flee greed, fight the good fight of faith, lay hold on eternal life,
/// and guard the sacred deposit committed to Timothy's trust.
pub const fn fight_the_good_fight_of_faith(
    fled_covetousness: bool,
    kept_commandment: bool,
    guarded_deposit: bool,
) -> Result<GoodFightOutcome, &'static str> {
    if !fled_covetousness || !kept_commandment || !guarded_deposit {
        return Err("1 Tim 6:11-20 - Must flee covetousness, fight faithfully, and keep the trust");
    }
    Ok(GoodFightOutcome {
        fled_covetousness: true,
        laid_hold_on_eternal_life: true,
        good_profession_witnessed: true,
        deposit_guarded: true,
    })
}

pub fn execute() -> BookWitness {
    let ch1_ok = !law_applies_condemnation(LawTarget::RighteousMan)
        && law_applies_condemnation(LawTarget::LawlessAndDisobedient)
        && paul_pattern_of_mercy().saved_by_mercy;

    let adam = Human::from_dust("Mankind");
    let bridge = ChristJesusMediator::sole_mediator().mediate(&DIVINE_ESSENCE, &adam);
    let ch2_ok = bridge
        .is_ok_and(|b| b.mediator == "The man Christ Jesus" && b.gave_himself_ransom_for_all)
        && ONE_MEDIATOR_TRUTH.contains("one mediator");

    let qualified_overseer = validate_overseer(OverseerCandidate {
        name: "Epaphras",
        blameless: true,
        husband_of_one_wife: true,
        vigilant_sober_orderly: true,
        given_to_hospitality: true,
        apt_to_teach: true,
        not_given_to_wine_or_striker: true,
        not_greedy_of_filthy_lucre: true,
        rules_own_house_well: true,
        not_a_novice: true,
        good_report_outside: true,
    });
    let novice = validate_overseer(OverseerCandidate {
        name: "ProudNovice",
        blameless: true,
        husband_of_one_wife: true,
        vigilant_sober_orderly: true,
        given_to_hospitality: true,
        apt_to_teach: true,
        not_given_to_wine_or_striker: true,
        not_greedy_of_filthy_lucre: true,
        rules_own_house_well: true,
        not_a_novice: false,
        good_report_outside: true,
    });
    let deacon = validate_deacon(DeaconCandidate {
        name: "Stephen",
        grave: true,
        not_doubletongued: true,
        not_given_to_much_wine: true,
        not_greedy_of_filthy_lucre: true,
        holds_mystery_of_faith_purely: true,
        first_proved_blameless: true,
        rules_household_well: true,
    });
    let ch3_ok = qualified_overseer.is_ok_and(|o| o.name() == "Epaphras")
        && novice.is_err_and(|errs| errs.len() == 1)
        && deacon.is_ok_and(|d| d.name() == "Stephen")
        && MYSTERY_OF_GODLINESS.contains(&"God was manifest in the flesh")
        && MYSTERY_OF_GODLINESS.contains(&"Received up into glory");

    let youth = YouthfulExample {
        in_word: true,
        in_conversation: true,
        in_charity: true,
        in_spirit: true,
        in_faith: true,
        in_purity: true,
    };
    let ch4_ok =
        youth.let_no_man_despise_youth() && ExerciseKind::Godliness > ExerciseKind::BodilyExercise;

    let ch5_ok = qualifies_as_widow_indeed(65, false, true)
        && !qualifies_as_widow_indeed(55, false, true)
        && receive_accusation_against_elder("Elder", &["Witness1"]).is_err()
        && receive_accusation_against_elder("Elder", &["Witness1", "Witness2"]).is_ok();

    let ch6_ok = evaluate_money_heart(MoneyHeart::ContentSteward { silver_talents: 10 })
        == WealthAssessment::GodlinessWithContentmentIsGreatGain
        && evaluate_money_heart(MoneyHeart::LoveOfMoney { silver_talents: 10 })
            == WealthAssessment::RootOfAllKindsOfEvil
        && fight_the_good_fight_of_faith(true, true, true)
            .is_ok_and(|o| o.laid_hold_on_eternal_life && o.deposit_guarded)
        && LOVE_OF_MONEY_WARNING.contains("love of money")
        && GOOD_FIGHT_CHARGE.contains("good fight");

    let passed = ch1_ok && ch2_ok && ch3_ok && ch4_ok && ch5_ok && ch6_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_timothy_witness_and_mediator() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        static FALSE_IDOL: Essence = Essence { name: "FalseIdol" };
        let believer = Human::from_dust("Timothy");
        let mediator = ChristJesusMediator::sole_mediator();
        amen!(mediator.mediate(&DIVINE_ESSENCE, &believer).is_ok());
        amen!(mediator.mediate(&FALSE_IDOL, &believer).is_err());
    }

    #[test]
    fn overseer_deacon_youth_and_money_edge_cases() {
        let bad_deacon = validate_deacon(DeaconCandidate {
            name: "Unproved",
            grave: true,
            not_doubletongued: false,
            not_given_to_much_wine: true,
            not_greedy_of_filthy_lucre: false,
            holds_mystery_of_faith_purely: true,
            first_proved_blameless: false,
            rules_household_well: true,
        })
        .expect_err("must reject unqualified deacon");
        amen!(bad_deacon.len(), 3);

        let partial = YouthfulExample {
            in_word: true,
            in_conversation: true,
            in_charity: true,
            in_spirit: true,
            in_faith: true,
            in_purity: false,
        };
        amen!(!partial.let_no_man_despise_youth());
        amen!(partial.exemplary_count(), 5);
        amen!(!qualifies_as_widow_indeed(70, true, true));
        amen!(fight_the_good_fight_of_faith(false, true, true).is_err());
        amen!(
            evaluate_money_heart(MoneyHeart::LoveOfMoney { silver_talents: 0 }),
            WealthAssessment::RootOfAllKindsOfEvil
        );
    }
}
