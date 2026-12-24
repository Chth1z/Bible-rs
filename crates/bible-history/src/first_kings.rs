//! # Book 11: 1 Kings (22 Chapters)
//!
//! From Solomon's wisdom and the glory-filled First Temple to the schism of the twelve tribes
//! and Elijah's fiery vindication of the LORD on Mount Carmel:
//! - **Ch 3**: Gibeon dream choosing Wisdom over riches/long life + two-mothers non-destructive probe ([`solomon_judgment`]).
//! - **Ch 6–8**: First Temple built in 7 years (typestate) & Dedication prayer.
//! - **Ch 10–12**: Queen of Sheba, Solomon's heart turned, & Kingdom split via `slice::split_at` (10 + 2).
//! - **Ch 17–19**: Elijah vs. 450 prophets of Baal on Mount Carmel & the "still small voice" at Horeb (7,000 remnant).

use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 11;
pub const NAME: &str = "1 Kings";
pub const CHAPTERS: u16 = 22;
pub const PATTERN: &str = "Solomon non-destructive probe / slice::split_at divided kingdom (10+2) / Carmel fire & still small voice";

// Chapter 3: Gibeon Dream & Two-Mothers Non-Destructive Probe (`solomon_judgment`)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GibeonPetition {
    LongLife,
    Riches,
    LifeOfEnemies,
    UnderstandingHeart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GibeonBlessing {
    pub wisdom_and_discernment: bool,
    pub riches_and_honor_added: bool,
    pub unparalleled_king: bool,
}

/// 1 Kings 3:11–13 — Choosing an understanding heart unlocks wisdom plus unsolicited riches and honor.
pub const fn gibeon_dream(petition: GibeonPetition) -> GibeonBlessing {
    match petition {
        GibeonPetition::UnderstandingHeart => GibeonBlessing {
            wisdom_and_discernment: true,
            riches_and_honor_added: true,
            unparalleled_king: true,
        },
        GibeonPetition::LongLife | GibeonPetition::Riches | GibeonPetition::LifeOfEnemies => {
            GibeonBlessing {
                wisdom_and_discernment: false,
                riches_and_honor_added: false,
                unparalleled_king: false,
            }
        }
    }
}

/// Linear, non-`Copy`, non-`Clone` living infant — cannot be duplicated or halved without death.
#[derive(Debug, PartialEq, Eq)]
pub struct LivingChild {
    pub alive: bool,
}

impl LivingChild {
    pub const fn living() -> Self {
        Self { alive: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwordProbeReaction {
    GiveHerTheLivingChild,
    DivideItNeitherMineNorThine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotherClaimant {
    pub name: &'static str,
    pub reaction: SwordProbeReaction,
}

/// 1 Kings 3:24–27 — Moves `LivingChild` in and returns the SAME living infant intact to the true mother.
pub fn solomon_judgment<'a>(
    child: LivingChild,
    first: &'a MotherClaimant,
    second: &'a MotherClaimant,
) -> Result<(&'a MotherClaimant, LivingChild), &'static str> {
    match (first.reaction, second.reaction) {
        (
            SwordProbeReaction::GiveHerTheLivingChild,
            SwordProbeReaction::DivideItNeitherMineNorThine,
        ) => Ok((first, child)),
        (
            SwordProbeReaction::DivideItNeitherMineNorThine,
            SwordProbeReaction::GiveHerTheLivingChild,
        ) => Ok((second, child)),
        _ => Err("Ambiguous testimony: compassion distinguishes the true mother"),
    }
}

// Chapters 6–8: First Temple Construction (7 Years) & Dedication Prayer

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Foundation;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Built;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dedicated;

/// Typestate model of Solomon's Temple on Mount Moriah (1 Kings 6–8).
#[derive(Debug, PartialEq, Eq)]
pub struct FirstTemple<Phase> {
    pub cubits_length: u16,
    pub cubits_width: u16,
    pub cubits_height: u16,
    pub years_in_building: u8,
    pub hammer_heard_on_site: bool,
    pub cloud_of_glory_filled: bool,
    _phase: PhantomData<Phase>,
}

impl FirstTemple<Foundation> {
    /// 1 Kings 6:2, 7 — 60×20×30 cubits; quarry-dressed stones so no iron tool sounds on site.
    pub const fn lay_foundation() -> Self {
        Self {
            cubits_length: 60,
            cubits_width: 20,
            cubits_height: 30,
            years_in_building: 0,
            hammer_heard_on_site: false,
            cloud_of_glory_filled: false,
            _phase: PhantomData,
        }
    }

    pub fn complete_construction(self, years: u8) -> Result<FirstTemple<Built>, &'static str> {
        if years != 7 {
            return Err("Solomon was seven years in building the house (1 Kings 6:38)");
        }
        Ok(FirstTemple {
            cubits_length: self.cubits_length,
            cubits_width: self.cubits_width,
            cubits_height: self.cubits_height,
            years_in_building: years,
            hammer_heard_on_site: self.hammer_heard_on_site,
            cloud_of_glory_filled: false,
            _phase: PhantomData,
        })
    }
}

impl FirstTemple<Built> {
    /// 1 Kings 8:10–11, 27 — Dedication confesses heaven of heavens cannot contain God; glory fills house.
    pub fn dedicate(
        self,
        confesses_transcendence: bool,
    ) -> Result<FirstTemple<Dedicated>, &'static str> {
        if !confesses_transcendence {
            return Err("Dedication must confess that heaven of heavens cannot contain the LORD");
        }
        Ok(FirstTemple {
            cubits_length: self.cubits_length,
            cubits_width: self.cubits_width,
            cubits_height: self.cubits_height,
            years_in_building: self.years_in_building,
            hammer_heard_on_site: self.hammer_heard_on_site,
            cloud_of_glory_filled: true,
            _phase: PhantomData,
        })
    }
}

// Chapters 10–12: Queen of Sheba, Solomon's Heart Turned, & `slice::split_at` (10 + 2)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShebaVerdict {
    pub all_questions_answered: bool,
    pub exclamation: &'static str,
}

pub const fn queen_of_sheba_visit(questions: u16, answers: u16) -> ShebaVerdict {
    if questions > 0 && answers >= questions {
        ShebaVerdict {
            all_questions_answered: true,
            exclamation: "Behold, the half was not told me",
        }
    } else {
        ShebaVerdict {
            all_questions_answered: false,
            exclamation: "Questions remained unanswered",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolomonsDecline {
    pub wives: u16,
    pub concubines: u16,
    pub heart_turned_after_other_gods: bool,
    pub lamp_preserved_for_david: bool,
}

impl SolomonsDecline {
    pub const fn assess(wives: u16, concubines: u16) -> Self {
        Self {
            wives,
            concubines,
            heart_turned_after_other_gods: wives >= 700 && concubines >= 300,
            lamp_preserved_for_david: true,
        }
    }
}

/// Twelve tribes arranged for the Chapter 12 schism: 10 Northern (Israel) + 2 Southern (Judah).
pub const TWELVE_TRIBES: [&str; 12] = [
    "Reuben", "Simeon", "Issachar", "Zebulun", "Dan", "Naphtali", "Gad", "Asher", "Ephraim",
    "Manasseh", "Judah", "Benjamin",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RehoboamCounsel {
    EldersGentleService,
    YoungMenScorpions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DividedKingdom<'a> {
    pub northern_israel: &'a [&'static str],
    pub southern_judah: &'a [&'static str],
}

/// 1 Kings 12:16–21 — Splits the twelve tribes via `slice::split_at(10)` into 10 Northern + 2 Southern.
pub fn divide_kingdom<'a>(
    tribes: &'a [&'static str],
    counsel: RehoboamCounsel,
) -> Result<DividedKingdom<'a>, &'static str> {
    if tribes.len() != 12 {
        return Err("All twelve tribes of Israel must be assembled at Shechem");
    }
    match counsel {
        RehoboamCounsel::EldersGentleService => {
            Err("Gentle counsel would have kept the twelve tribes united")
        }
        RehoboamCounsel::YoungMenScorpions => {
            let (northern_israel, southern_judah) = tribes.split_at(10);
            Ok(DividedKingdom {
                northern_israel,
                southern_judah,
            })
        }
    }
}

// Chapters 17–19: Mount Carmel Fire & Still Small Voice at Horeb

pub const PROPHETS_OF_BAAL: usize = 450;
pub const HOREB_UNBOWED_REMNANT: u16 = 7_000;

/// 1 Kings 18:30–39 — Twelve-stone altar drenched three times (12 barrels) yet consumed by fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarmelAltar {
    pub twelve_stones_repaired: bool,
    pub water_barrels_poured: u8,
    pub trench_filled: bool,
    pub fire_consumed_sacrifice_and_water: bool,
}

impl CarmelAltar {
    pub const fn repair() -> Self {
        Self {
            twelve_stones_repaired: true,
            water_barrels_poured: 0,
            trench_filled: false,
            fire_consumed_sacrifice_and_water: false,
        }
    }

    pub fn drench_three_times(&mut self) {
        for _ in 0..3 {
            self.water_barrels_poured += 4;
        }
        self.trench_filled = self.water_barrels_poured >= 12;
    }

    pub fn contest_fire(
        &mut self,
        baal_prophets: usize,
        elijah_prays: bool,
    ) -> Result<&'static str, &'static str> {
        let _ = baal_prophets;
        if !elijah_prays {
            return Err("Neither voice, nor any to answer, nor any that regarded");
        }
        if !self.trench_filled {
            return Err("Altar must first be drenched three times with twelve barrels of water");
        }
        self.fire_consumed_sacrifice_and_water = true;
        Ok("The LORD, he is the God; the LORD, he is the God")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorebSign {
    GreatStrongWind,
    Earthquake,
    Fire,
    StillSmallVoice,
}

pub const fn lord_present_in(sign: HorebSign) -> bool {
    matches!(sign, HorebSign::StillSmallVoice)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HorebRevelation {
    pub heard_still_small_voice: bool,
    pub unbowed_remnant: u16,
    pub successor_prophet: &'static str,
}

pub fn encounter_at_horeb(signs: &[HorebSign]) -> HorebRevelation {
    let heard = signs.iter().copied().any(lord_present_in);
    HorebRevelation {
        heard_still_small_voice: heard,
        unbowed_remnant: if heard { HOREB_UNBOWED_REMNANT } else { 0 },
        successor_prophet: "Elisha son of Shaphat",
    }
}

pub fn execute() -> BookWitness {
    let blessing = gibeon_dream(GibeonPetition::UnderstandingHeart);
    let true_mother = MotherClaimant {
        name: "True Mother",
        reaction: SwordProbeReaction::GiveHerTheLivingChild,
    };
    let rival = MotherClaimant {
        name: "Rival Claimant",
        reaction: SwordProbeReaction::DivideItNeitherMineNorThine,
    };
    let judgment_ok = solomon_judgment(LivingChild::living(), &true_mother, &rival)
        .is_ok_and(|(winner, child)| winner.name == "True Mother" && child.alive);

    let temple_dedicated = FirstTemple::<Foundation>::lay_foundation()
        .complete_construction(7)
        .and_then(|built| built.dedicate(true))
        .is_ok_and(|t| t.cloud_of_glory_filled && !t.hammer_heard_on_site);

    let sheba = queen_of_sheba_visit(12, 12);
    let decline = SolomonsDecline::assess(700, 300);
    let split_ok =
        divide_kingdom(&TWELVE_TRIBES, RehoboamCounsel::YoungMenScorpions).is_ok_and(|dk| {
            dk.northern_israel.len() == 10
                && dk.southern_judah.len() == 2
                && dk.southern_judah.contains(&"Judah")
                && dk.southern_judah.contains(&"Benjamin")
        });

    let mut altar = CarmelAltar::repair();
    altar.drench_three_times();
    let carmel_cry = altar.contest_fire(PROPHETS_OF_BAAL, true);
    let carmel_ok = carmel_cry.is_ok_and(|cry| cry.contains("he is the God"))
        && altar.fire_consumed_sacrifice_and_water;
    let horeb = encounter_at_horeb(&[
        HorebSign::GreatStrongWind,
        HorebSign::Earthquake,
        HorebSign::Fire,
        HorebSign::StillSmallVoice,
    ]);

    let passed = blessing.wisdom_and_discernment
        && blessing.riches_and_honor_added
        && judgment_ok
        && temple_dedicated
        && sheba.all_questions_answered
        && decline.heart_turned_after_other_gods
        && decline.lamp_preserved_for_david
        && split_ok
        && carmel_ok
        && horeb.heard_still_small_voice
        && horeb.unbowed_remnant == HOREB_UNBOWED_REMNANT;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn execute_verifies_first_kings() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(witness.name, NAME);
    }

    #[test]
    fn gibeon_and_solomon_judgment_edge_cases() {
        amen!(!gibeon_dream(GibeonPetition::Riches).unparalleled_king);
        let m1 = MotherClaimant {
            name: "First",
            reaction: SwordProbeReaction::DivideItNeitherMineNorThine,
        };
        let m2 = MotherClaimant {
            name: "Second",
            reaction: SwordProbeReaction::GiveHerTheLivingChild,
        };
        let (winner, child) = solomon_judgment(LivingChild::living(), &m1, &m2).unwrap();
        amen!(winner.name, "Second");
        amen!(child.alive);
        amen!(solomon_judgment(LivingChild::living(), &m1, &m1).is_err());
    }

    #[test]
    fn temple_and_divided_kingdom_invariants() {
        amen!(
            FirstTemple::<Foundation>::lay_foundation()
                .complete_construction(6)
                .is_err()
        );
        let built = FirstTemple::<Foundation>::lay_foundation()
            .complete_construction(7)
            .unwrap();
        amen!(built.dedicate(false).is_err());

        amen!(divide_kingdom(&TWELVE_TRIBES[..10], RehoboamCounsel::YoungMenScorpions).is_err());
        amen!(divide_kingdom(&TWELVE_TRIBES, RehoboamCounsel::EldersGentleService).is_err());
        let dk = divide_kingdom(&TWELVE_TRIBES, RehoboamCounsel::YoungMenScorpions).unwrap();
        amen!(dk.northern_israel.len(), 10);
        amen!(dk.southern_judah.len(), 2);
    }

    #[test]
    fn carmel_and_horeb_negative_cases() {
        let mut altar = CarmelAltar::repair();
        amen!(altar.contest_fire(PROPHETS_OF_BAAL, false).is_err());
        amen!(altar.contest_fire(PROPHETS_OF_BAAL, true).is_err());
        let spectacle = encounter_at_horeb(&[
            HorebSign::GreatStrongWind,
            HorebSign::Earthquake,
            HorebSign::Fire,
        ]);
        amen!(!spectacle.heard_still_small_voice);
        amen!(spectacle.unbowed_remnant, 0);
    }
}
