//! # Book 4: Numbers — Wilderness Census, Testing, Priesthood, and Bronze Serpent
//!
//! Models the 36-chapter wilderness arc from Sinai to the Plains of Moab:
//! - Ch 1–4 & 26: Sinai (`603,550`) & Moab (`601,730`) censuses via `Iterator::sum` + Levitical ring.
//! - Ch 6: [`NazariteVow`] typestate (`Active` -> `Completed`) and Aaronic Blessing (`Num 6:24-26`).
//! - Ch 13–14: 12 spies (10 fearful vs Caleb & Joshua) triggering 40-year wandering (`1 yr/day`).
//! - Ch 16–17: Korah's rebellion & Aaron's almond-blossoming rod.
//! - Ch 20: Meribah struck rock vs spoken rock consequence barring Moses from Canaan.
//! - Ch 21: Shared-borrow [`BronzeSerpent`] look-and-live typestate foreshadowing John 3:14.
//! - Ch 22–24: Balaam's donkey, `Result::or_else` blessing override, & Star out of Jacob oracle.
//! - Ch 27 & 35: Daughters of Zelophehad inheritance ruling & 6 Cities of Refuge.

use alloc::vec::Vec;
use bible_core::{BookWitness, Prophecy};
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 4;
pub const NAME: &str = "Numbers";
pub const CHAPTERS: u16 = 36;
pub const PATTERN: &str = "12-tribe census Iterator::sum / Nazarite & Bronze Serpent typestates / 40-year loop / Result blessing override";

// --- Ch 1-4 & 26: Two Censuses & Levitical Camp around the Tabernacle ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardinalSide {
    East,
    South,
    West,
    North,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribeCensus {
    pub tribe: &'static str,
    pub side: CardinalSide,
    pub sinai_men: u32,
    pub moab_men: u32,
}

/// Numbers 1:20-46 (Sinai: 603,550) & Numbers 26:5-51 (Moab: 601,730) across the 12 fighting tribes.
pub const TWELVE_TRIBES_CENSUS: [TribeCensus; 12] = [
    TribeCensus {
        tribe: "Judah",
        side: CardinalSide::East,
        sinai_men: 74_600,
        moab_men: 76_500,
    },
    TribeCensus {
        tribe: "Issachar",
        side: CardinalSide::East,
        sinai_men: 54_400,
        moab_men: 64_300,
    },
    TribeCensus {
        tribe: "Zebulun",
        side: CardinalSide::East,
        sinai_men: 57_400,
        moab_men: 60_500,
    },
    TribeCensus {
        tribe: "Reuben",
        side: CardinalSide::South,
        sinai_men: 46_500,
        moab_men: 43_730,
    },
    TribeCensus {
        tribe: "Simeon",
        side: CardinalSide::South,
        sinai_men: 59_300,
        moab_men: 22_200,
    },
    TribeCensus {
        tribe: "Gad",
        side: CardinalSide::South,
        sinai_men: 45_650,
        moab_men: 40_500,
    },
    TribeCensus {
        tribe: "Ephraim",
        side: CardinalSide::West,
        sinai_men: 40_500,
        moab_men: 32_500,
    },
    TribeCensus {
        tribe: "Manasseh",
        side: CardinalSide::West,
        sinai_men: 32_200,
        moab_men: 52_700,
    },
    TribeCensus {
        tribe: "Benjamin",
        side: CardinalSide::West,
        sinai_men: 35_400,
        moab_men: 45_600,
    },
    TribeCensus {
        tribe: "Dan",
        side: CardinalSide::North,
        sinai_men: 62_700,
        moab_men: 64_400,
    },
    TribeCensus {
        tribe: "Asher",
        side: CardinalSide::North,
        sinai_men: 41_500,
        moab_men: 53_400,
    },
    TribeCensus {
        tribe: "Naphtali",
        side: CardinalSide::North,
        sinai_men: 53_400,
        moab_men: 45_400,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeviteClan {
    pub clan: &'static str,
    pub side: CardinalSide,
    pub charge: &'static str,
}

/// Numbers 3:21-38 — Inner Levitical ring encamped directly around the Tabernacle.
pub const LEVITICAL_INNER_RING: [LeviteClan; 4] = [
    LeviteClan {
        clan: "Priests (Moses & Aaron)",
        side: CardinalSide::East,
        charge: "Sanctuary entrance",
    },
    LeviteClan {
        clan: "Kohathites",
        side: CardinalSide::South,
        charge: "Ark, table, lampstand, altars",
    },
    LeviteClan {
        clan: "Gershonites",
        side: CardinalSide::West,
        charge: "Tabernacle curtains & coverings",
    },
    LeviteClan {
        clan: "Merarites",
        side: CardinalSide::North,
        charge: "Boards, bars, pillars, sockets",
    },
];

pub fn first_census_total(tribes: &[TribeCensus]) -> u32 {
    tribes.iter().map(|t| t.sinai_men).sum()
}
pub fn second_census_total(tribes: &[TribeCensus]) -> u32 {
    tribes.iter().map(|t| t.moab_men).sum()
}
pub fn sinai_standard_total(tribes: &[TribeCensus], side: CardinalSide) -> u32 {
    tribes
        .iter()
        .filter(|e| e.side == side)
        .map(|e| e.sinai_men)
        .sum()
}
pub fn camp_surrounds_tabernacle(tribes: &[TribeCensus], levites: &[LeviteClan]) -> bool {
    [
        CardinalSide::East,
        CardinalSide::South,
        CardinalSide::West,
        CardinalSide::North,
    ]
    .iter()
    .all(|&side| {
        tribes.iter().filter(|t| t.side == side).count() == 3
            && levites.iter().filter(|l| l.side == side).count() == 1
    })
}

// --- Ch 6: Nazarite Vow Typestate & Aaronic Priestly Blessing ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completed;

/// Numbers 6:9-12 — Sudden corpse contact forfeits prior separation days until cleansed.
#[derive(Debug, PartialEq, Eq)]
pub struct DefiledNazarite {
    pub devotee: &'static str,
    pub lost_days: u16,
}

impl DefiledNazarite {
    pub const fn cleanse_and_restart(self, new_days: u16) -> NazariteVow<Active> {
        NazariteVow::begin(self.devotee, new_days)
    }
}

/// Compile-time typestate for the vow of separation unto the LORD (Numbers 6:1-21).
///
/// No razor may touch the Nazarite's head while the vow remains `Active`:
/// ```compile_fail
/// use bible_torah::numbers::NazariteVow;
///
/// let vow = NazariteVow::begin("Separated One", 30);
/// let _forbidden = vow.shave_head_at_completion(); // Compile error: vow is still Active!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct NazariteVow<State> {
    pub devotee: &'static str,
    pub days_separated: u16,
    wine_abstained: bool,
    razor_withheld: bool,
    corpse_avoided: bool,
    _state: PhantomData<State>,
}

impl NazariteVow<Active> {
    pub const fn begin(devotee: &'static str, days_separated: u16) -> Self {
        Self {
            devotee,
            days_separated,
            wine_abstained: true,
            razor_withheld: true,
            corpse_avoided: true,
            _state: PhantomData,
        }
    }
    pub const fn is_undefiled(&self) -> bool {
        self.wine_abstained && self.razor_withheld && self.corpse_avoided
    }
    pub const fn defile_by_corpse(self) -> DefiledNazarite {
        DefiledNazarite {
            devotee: self.devotee,
            lost_days: self.days_separated,
        }
    }
    /// Numbers 6:13-18 — Fulfill the days of separation and transition to `Completed`.
    pub const fn complete_vow(self) -> NazariteVow<Completed> {
        NazariteVow {
            devotee: self.devotee,
            days_separated: self.days_separated,
            wine_abstained: self.wine_abstained,
            razor_withheld: false,
            corpse_avoided: self.corpse_avoided,
            _state: PhantomData,
        }
    }
}

impl NazariteVow<Completed> {
    pub const fn shave_head_at_completion(&self) -> bool {
        !self.razor_withheld && self.wine_abstained && self.corpse_avoided
    }
}

/// Numbers 6:24-26 — The threefold Aaronic Priestly Blessing.
pub const AARONIC_BLESSING: [&str; 3] = [
    "The LORD bless thee, and keep thee:",
    "The LORD make his face shine upon thee, and be gracious unto thee:",
    "The LORD lift up his countenance upon thee, and give thee peace.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriestlyBenediction {
    pub lines: &'static [&'static str; 3],
    pub divine_name_upon_israel: bool,
}

pub const fn pronounce_aaronic_blessing() -> PriestlyBenediction {
    PriestlyBenediction {
        lines: &AARONIC_BLESSING,
        divine_name_upon_israel: true,
    }
}

// --- Ch 13-14: Twelve Spies & Forty-Year Wilderness Wandering ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpyVerdict {
    FearfulGiants,
    FaithfulPossess,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpyReport {
    pub spy: &'static str,
    pub tribe: &'static str,
    pub verdict: SpyVerdict,
}

pub const DAYS_SCOUTING_CANAAN: u32 = 40;

const fn spy(spy: &'static str, tribe: &'static str, verdict: SpyVerdict) -> SpyReport {
    SpyReport {
        spy,
        tribe,
        verdict,
    }
}

pub const TWELVE_SPIES: [SpyReport; 12] = [
    spy("Shammua", "Reuben", SpyVerdict::FearfulGiants),
    spy("Shaphat", "Simeon", SpyVerdict::FearfulGiants),
    spy("Caleb", "Judah", SpyVerdict::FaithfulPossess),
    spy("Igal", "Issachar", SpyVerdict::FearfulGiants),
    spy("Joshua", "Ephraim", SpyVerdict::FaithfulPossess),
    spy("Palti", "Benjamin", SpyVerdict::FearfulGiants),
    spy("Gaddiel", "Zebulun", SpyVerdict::FearfulGiants),
    spy("Gaddi", "Manasseh", SpyVerdict::FearfulGiants),
    spy("Ammiel", "Dan", SpyVerdict::FearfulGiants),
    spy("Sethur", "Asher", SpyVerdict::FearfulGiants),
    spy("Nahbi", "Naphtali", SpyVerdict::FearfulGiants),
    spy("Geuel", "Gad", SpyVerdict::FearfulGiants),
];

#[derive(Debug, PartialEq, Eq)]
pub struct WildernessDecree {
    pub fearful_count: usize,
    pub faithful_survivors: Vec<&'static str>,
    pub years_wandering: u32,
}

/// Numbers 14:30-34 — Each day scouting becomes one year wandering; only Caleb and Joshua enter.
pub fn judge_kadesh_barnea(reports: &[SpyReport], days_scouted: u32) -> WildernessDecree {
    let fearful_count = reports
        .iter()
        .filter(|r| r.verdict == SpyVerdict::FearfulGiants)
        .count();
    let faithful_survivors = reports
        .iter()
        .filter(|r| r.verdict == SpyVerdict::FaithfulPossess)
        .map(|r| r.spy)
        .collect();
    let mut years_wandering = 0;
    for _day in 0..days_scouted {
        years_wandering += 1;
    }
    WildernessDecree {
        fearful_count,
        faithful_survivors,
        years_wandering,
    }
}

// --- Ch 16-17: Korah's Rebellion & Aaron's Blossoming Rod ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RodState {
    DryWood,
    BuddedBlossomedAndYieldedAlmonds,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribalRod {
    pub tribe: &'static str,
    pub inscribed_name: &'static str,
    pub state: RodState,
}

pub const fn judge_korah_rebellion(
    claimant: &'static str,
    is_aaronic_priest: bool,
) -> Result<&'static str, &'static str> {
    if is_aaronic_priest {
        Ok(claimant)
    } else {
        Err("The earth opened her mouth and swallowed Korah's company (Numbers 16:32)")
    }
}

const fn dry_rod(tribe: &'static str, inscribed_name: &'static str) -> TribalRod {
    TribalRod {
        tribe,
        inscribed_name,
        state: RodState::DryWood,
    }
}

/// Numbers 17:1-10 — Twelve rods laid overnight before the Testimony; only Aaron's yields almonds.
pub const fn test_twelve_rods_before_testimony() -> [TribalRod; 12] {
    [
        dry_rod("Reuben", "Elizur"),
        dry_rod("Simeon", "Shelumiel"),
        dry_rod("Judah", "Nahshon"),
        dry_rod("Issachar", "Nethaneel"),
        dry_rod("Zebulun", "Eliab"),
        dry_rod("Ephraim", "Elishama"),
        dry_rod("Manasseh", "Gamaliel"),
        dry_rod("Benjamin", "Abidan"),
        dry_rod("Dan", "Ahiezer"),
        dry_rod("Asher", "Pagiel"),
        dry_rod("Gad", "Eliasaph"),
        TribalRod {
            tribe: "Levi",
            inscribed_name: "Aaron",
            state: RodState::BuddedBlossomedAndYieldedAlmonds,
        },
    ]
}

pub fn identify_chosen_priest(rods: &[TribalRod]) -> Option<&'static str> {
    rods.iter()
        .find(|r| r.state == RodState::BuddedBlossomedAndYieldedAlmonds)
        .map(|r| r.inscribed_name)
}

// --- Ch 20: Meribah Struck Rock vs Spoken Rock ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RockAction {
    SpeakAsCommanded,
    StrikeTwiceInAnger,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeribahOutcome {
    pub water_supplied: bool,
    pub sanctified_lord: bool,
    pub allowed_into_canaan: bool,
}

/// Numbers 20:8-12 — Striking instead of speaking still supplies water, yet bars entry to Canaan.
pub const fn act_at_meribah(action: RockAction) -> MeribahOutcome {
    match action {
        RockAction::SpeakAsCommanded => MeribahOutcome {
            water_supplied: true,
            sanctified_lord: true,
            allowed_into_canaan: true,
        },
        RockAction::StrikeTwiceInAnger => MeribahOutcome {
            water_supplied: true,
            sanctified_lord: false,
            allowed_into_canaan: false,
        },
    }
}

// --- Ch 21: Fiery Serpents & Bronze Serpent Look-and-Live Typestate ---

/// Lifted once on a pole so unlimited bitten Israelites may borrow `&BronzeSerpent` (John 3:14).
#[derive(Debug, PartialEq, Eq)]
pub struct BronzeSerpent {
    lifted_on_pole: bool,
    pub john_3_14_foreshadow: &'static str,
}

impl BronzeSerpent {
    pub const fn lift_on_pole() -> Self {
        Self {
            lifted_on_pole: true,
            john_3_14_foreshadow: "As Moses lifted up the serpent in the wilderness, even so must the Son of man be lifted up",
        }
    }
    pub const fn is_lifted(&self) -> bool {
        self.lifted_on_pole
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct BittenIsraelite {
    pub name: &'static str,
    venomous_bite: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub struct HealedIsraelite {
    pub name: &'static str,
    pub healed_by_looking: bool,
}

impl BittenIsraelite {
    pub const fn bitten_by_fiery_serpent(name: &'static str) -> Self {
        Self {
            name,
            venomous_bite: true,
        }
    }
    pub const fn is_dying(&self) -> bool {
        self.venomous_bite
    }

    /// Numbers 21:9 — Consumes the dying state via shared borrow `&BronzeSerpent` into life.
    pub fn look_at_bronze_serpent(self, serpent: &BronzeSerpent) -> HealedIsraelite {
        assert!(serpent.is_lifted(), "Serpent must be lifted upon a pole");
        assert!(self.venomous_bite);
        HealedIsraelite {
            name: self.name,
            healed_by_looking: true,
        }
    }
}

// --- Ch 22-24: Balaam's Donkey, Overridden Curses, & Star out of Jacob ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BalaamsDonkey {
    pub times_struck: u8,
    pub saw_angel_with_drawn_sword: bool,
}

impl BalaamsDonkey {
    pub const fn speak_rebuke(&self) -> Option<&'static str> {
        if self.times_struck >= 3 && self.saw_angel_with_drawn_sword {
            Some("What have I done unto thee, that thou hast smitten me these three times?")
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BalakCurse {
    pub hired_prophet: &'static str,
    pub mountain: &'static str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineBlessing {
    pub oracle_number: u8,
    pub speaker: &'static str,
    pub overridden_from: &'static str,
    pub message: &'static str,
}

/// Numbers 23-24 — `Result::or_else` combinator overrides Balak's curse into divine blessing.
pub fn override_curse_with_blessing(
    attempt: Result<DivineBlessing, BalakCurse>,
    oracle_number: u8,
) -> Result<DivineBlessing, BalakCurse> {
    attempt.or_else(|curse| {
        let message = match oracle_number {
            1 => "How shall I curse, whom God hath not cursed?",
            2 => "God is not a man, that he should lie: he hath blessed, and I cannot reverse it",
            3 => "How goodly are thy tents, O Jacob, and thy tabernacles, O Israel!",
            _ => "There shall come a Star out of Jacob, and a Sceptre shall rise out of Israel",
        };
        Ok(DivineBlessing {
            oracle_number,
            speaker: curse.hired_prophet,
            overridden_from: curse.mountain,
            message,
        })
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StarOutOfJacob;

pub const fn issue_star_oracle() -> Prophecy<StarOutOfJacob> {
    Prophecy::issue(
        "Numbers 24:17",
        "There shall come a Star out of Jacob, and a Sceptre shall rise out of Israel",
    )
}

// --- Ch 27 & 35: Daughters of Zelophehad & Six Cities of Refuge ---

pub const ZELOPHEHAD_DAUGHTERS: [&str; 5] = ["Mahlah", "Noah", "Hoglah", "Milcah", "Tirzah"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstateCase {
    pub sons: u8,
    pub daughters: &'static [&'static str],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InheritanceRuling {
    PassesToSons,
    PassesToDaughters(&'static [&'static str]),
    PassesToNearestKin,
}

pub const fn adjudicate_inheritance(case: &EstateCase) -> InheritanceRuling {
    if case.sons > 0 {
        InheritanceRuling::PassesToSons
    } else if !case.daughters.is_empty() {
        InheritanceRuling::PassesToDaughters(case.daughters)
    } else {
        InheritanceRuling::PassesToNearestKin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JordanBank {
    EastTransjordan,
    WestCanaan,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityOfRefuge {
    pub name: &'static str,
    pub bank: JordanBank,
}

pub const CITIES_OF_REFUGE: [CityOfRefuge; 6] = [
    CityOfRefuge {
        name: "Bezer",
        bank: JordanBank::EastTransjordan,
    },
    CityOfRefuge {
        name: "Ramoth",
        bank: JordanBank::EastTransjordan,
    },
    CityOfRefuge {
        name: "Golan",
        bank: JordanBank::EastTransjordan,
    },
    CityOfRefuge {
        name: "Kedesh",
        bank: JordanBank::WestCanaan,
    },
    CityOfRefuge {
        name: "Shechem",
        bank: JordanBank::WestCanaan,
    },
    CityOfRefuge {
        name: "Hebron",
        bank: JordanBank::WestCanaan,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlayingIntent {
    Unintentional,
    PremeditatedMurder,
}

pub const fn seek_refuge(
    intent: SlayingIntent,
    city: &CityOfRefuge,
) -> Result<&'static str, &'static str> {
    match intent {
        SlayingIntent::Unintentional => Ok(city.name),
        SlayingIntent::PremeditatedMurder => {
            Err("No satisfaction for the life of a murderer (Numbers 35:31)")
        }
    }
}

/// Executes and verifies the full 36-chapter Numbers witness.
pub fn execute() -> BookWitness {
    let restarted = NazariteVow::begin("Nazirite", 14)
        .defile_by_corpse()
        .cleanse_and_restart(30);
    let vow_ok = restarted.is_undefiled() && restarted.complete_vow().shave_head_at_completion();
    let benediction = pronounce_aaronic_blessing();
    let decree = judge_kadesh_barnea(&TWELVE_SPIES, DAYS_SCOUTING_CANAAN);
    let rods = test_twelve_rods_before_testimony();
    let meribah_struck = act_at_meribah(RockAction::StrikeTwiceInAnger);
    let serpent = BronzeSerpent::lift_on_pole();
    let (bitten_a, bitten_b) = (
        BittenIsraelite::bitten_by_fiery_serpent("A"),
        BittenIsraelite::bitten_by_fiery_serpent("B"),
    );
    let healed_both = bitten_a.is_dying()
        && bitten_b.is_dying()
        && bitten_a.look_at_bronze_serpent(&serpent).healed_by_looking
        && bitten_b.look_at_bronze_serpent(&serpent).healed_by_looking;
    let donkey = BalaamsDonkey {
        times_struck: 3,
        saw_angel_with_drawn_sword: true,
    };
    let blessing = override_curse_with_blessing(
        Err(BalakCurse {
            hired_prophet: "Balaam",
            mountain: "Mount Pisgah",
        }),
        4,
    );
    let star_oracle = issue_star_oracle();
    let zelophehad = EstateCase {
        sons: 0,
        daughters: &ZELOPHEHAD_DAUGHTERS,
    };

    let passed = first_census_total(&TWELVE_TRIBES_CENSUS) == 603_550
        && second_census_total(&TWELVE_TRIBES_CENSUS) == 601_730
        && sinai_standard_total(&TWELVE_TRIBES_CENSUS, CardinalSide::East) == 186_400
        && camp_surrounds_tabernacle(&TWELVE_TRIBES_CENSUS, &LEVITICAL_INNER_RING)
        && vow_ok
        && benediction.divine_name_upon_israel
        && benediction.lines.len() == 3
        && decree.fearful_count == 10
        && decree.faithful_survivors == ["Caleb", "Joshua"]
        && decree.years_wandering == 40
        && judge_korah_rebellion("Korah", false).is_err()
        && judge_korah_rebellion("Aaron", true) == Ok("Aaron")
        && identify_chosen_priest(&rods) == Some("Aaron")
        && meribah_struck.water_supplied
        && !meribah_struck.allowed_into_canaan
        && act_at_meribah(RockAction::SpeakAsCommanded).allowed_into_canaan
        && healed_both
        && donkey.speak_rebuke().is_some()
        && blessing.is_ok_and(|b| b.oracle_number == 4 && b.overridden_from == "Mount Pisgah")
        && star_oracle.issued_at == "Numbers 24:17"
        && adjudicate_inheritance(&zelophehad)
            == InheritanceRuling::PassesToDaughters(&ZELOPHEHAD_DAUGHTERS)
        && CITIES_OF_REFUGE
            .iter()
            .filter(|c| c.bank == JordanBank::EastTransjordan)
            .count()
            == 3
        && CITIES_OF_REFUGE
            .iter()
            .filter(|c| c.bank == JordanBank::WestCanaan)
            .count()
            == 3
        && seek_refuge(SlayingIntent::Unintentional, &CITIES_OF_REFUGE[0]) == Ok("Bezer")
        && seek_refuge(SlayingIntent::PremeditatedMurder, &CITIES_OF_REFUGE[3]).is_err();

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn numbers_witness_and_censuses() {
        let w = execute();
        amen!(w.id, 4);
        amen!(w.name, "Numbers");
        amen!(w.chapters_modeled, 36);
        amen!(w.passed);
        amen!(
            sinai_standard_total(&TWELVE_TRIBES_CENSUS, CardinalSide::South),
            151_450
        );
        amen!(
            sinai_standard_total(&TWELVE_TRIBES_CENSUS, CardinalSide::West),
            108_100
        );
        amen!(
            sinai_standard_total(&TWELVE_TRIBES_CENSUS, CardinalSide::North),
            157_600
        );
        amen!(!camp_surrounds_tabernacle(
            &TWELVE_TRIBES_CENSUS[..6],
            &LEVITICAL_INNER_RING
        ));
    }

    #[test]
    fn nazarite_serpent_balaam_and_statutes_edge_cases() {
        let defiled = NazariteVow::begin("Devotee", 21).defile_by_corpse();
        amen!(defiled.lost_days, 21);
        let done = defiled.cleanse_and_restart(40).complete_vow();
        amen!(done.days_separated, 40);
        amen!(done.shave_head_at_completion());

        let serpent = BronzeSerpent::lift_on_pole();
        amen!(
            BittenIsraelite::bitten_by_fiery_serpent("Penitent")
                .look_at_bronze_serpent(&serpent)
                .healed_by_looking
        );
        amen!(serpent.is_lifted());

        let silent = BalaamsDonkey {
            times_struck: 2,
            saw_angel_with_drawn_sword: true,
        };
        amen!(silent.speak_rebuke().is_none());
        let first = override_curse_with_blessing(
            Err(BalakCurse {
                hired_prophet: "Balaam",
                mountain: "Bamoth-baal",
            }),
            1,
        )
        .expect("curse overridden");
        amen!(
            first.message,
            "How shall I curse, whom God hath not cursed?"
        );

        amen!(
            adjudicate_inheritance(&EstateCase {
                sons: 0,
                daughters: &[]
            }),
            InheritanceRuling::PassesToNearestKin
        );
        amen!(
            adjudicate_inheritance(&EstateCase {
                sons: 1,
                daughters: &ZELOPHEHAD_DAUGHTERS
            }),
            InheritanceRuling::PassesToSons
        );
        amen!(seek_refuge(SlayingIntent::PremeditatedMurder, &CITIES_OF_REFUGE[5]).is_err());
        amen!(judge_korah_rebellion("Dathan", false).is_err());
    }
}
