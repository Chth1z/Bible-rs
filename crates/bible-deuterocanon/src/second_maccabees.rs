//! # Book 73: 2 Maccabees (15 Chapters)
//!
//! - **Ch. 1–2**: Festival letters to Egypt and the epitome of Jason of Cyrene's five-book history.
//! - **Ch. 3**: Heliodorus repelled from the Jerusalem Temple treasury by a heavenly golden rider
//!   and two shining youths, protecting deposits held for widows and orphans.
//! - **Ch. 6**: Eleazar the ninety-year-old scribe refusing both actual apostasy and feigned
//!   compliance, leaving a noble example of steadfast fidelity to the youth.
//! - **Ch. 7**: The Mother and her Seven Sons confessing **Creation ex nihilo** (zero-sized
//!   [`Nothing`] -> [`CreatedCosmos`]) and **Bodily Resurrection Hope** ("the King of the universe
//!   will raise us up to an everlasting renewal of life").
//! - **Ch. 10–15**: Temple purification, resurrection-grounded intercession (Ch. 12), Jeremiah's
//!   golden sword vision, and Judas Maccabeus's decisive victory over Nicanor on 13 Adar.

use core::marker::PhantomData;
use core::mem::size_of;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 73;
pub const NAME: &str = "2 Maccabees";
pub const CHAPTERS: u16 = 15;
pub const PATTERN: &str = "Heliodorus treasury repulse / Eleazar anti-hypocrisy / Zero-sized Creation ex nihilo / Seven-Sons Bodily Resurrection typestate / Nicanor Day victory";

/// 2 Maccabees 7:9 — The second brother's confession of bodily resurrection.
pub const RESURRECTION_CONFESSION: &str =
    "the King of the universe will raise us up to an everlasting renewal of life";

/// 2 Maccabees 7:28 — The mother's confession of creation out of nothing (*ex nihilo*).
pub const CREATION_EX_NIHILO_CONFESSION: &str =
    "God did not make heaven and earth out of things that existed";

/// 2 Maccabees 15:36 — Annual festival celebrating the defeat of Nicanor.
pub const NICANOR_DAY: &str = "13 Adar";

// --- Chapter 3: Heliodorus Repelled from the Temple Treasury ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleTreasury {
    pub high_priest: &'static str,
    pub silver_talents: u32,
    pub gold_talents: u32,
    pub reserved_for_widows_and_orphans: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeavenlyScourging {
    pub intruder: &'static str,
    pub golden_rider_appeared: bool,
    pub shining_youths_count: u8,
    pub spared_by_onias_intercession: bool,
}

impl TempleTreasury {
    /// 2 Maccabees 3:10–12 — Sacred trust guarded under High Priest Onias III.
    pub const fn under_onias_iii() -> Self {
        Self {
            high_priest: "Onias III",
            silver_talents: 400,
            gold_talents: 200,
            reserved_for_widows_and_orphans: true,
        }
    }

    /// 2 Maccabees 3:24–34 — Any royal confiscation attempt is repelled by heavenly manifestation.
    pub const fn confiscate(&self, intruder: &'static str) -> Result<u32, HeavenlyScourging> {
        Err(HeavenlyScourging {
            intruder,
            golden_rider_appeared: true,
            shining_youths_count: 2,
            spared_by_onias_intercession: true,
        })
    }
}

// --- Chapter 6:18–31: Eleazar the Ninety-Year-Old Scribe ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoercionScheme {
    EatForbiddenSwine,
    FeignWithLawfulMeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteadfastRefusal {
    pub martyr: &'static str,
    pub age: u8,
    pub rejected_scheme: CoercionScheme,
    pub refused_hypocrisy: bool,
    pub noble_example_for_youth: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EleazarTheScribe {
    pub age: u8,
}

impl EleazarTheScribe {
    pub const fn aged_ninety() -> Self {
        Self { age: 90 }
    }

    /// 2 Maccabees 6:21–28 — Rejects both overt apostasy and deceptive pretense alike.
    pub const fn answer_coercion(&self, scheme: CoercionScheme) -> Result<(), SteadfastRefusal> {
        Err(SteadfastRefusal {
            martyr: "Eleazar",
            age: self.age,
            rejected_scheme: scheme,
            refused_hypocrisy: matches!(scheme, CoercionScheme::FeignWithLawfulMeat),
            noble_example_for_youth: true,
        })
    }
}

// --- Chapter 7: Creation Ex Nihilo & Mother with Seven Sons Bodily Resurrection Hope ---

/// Zero-sized type (`size_of::<Nothing>() == 0`) proving zero pre-existing material substrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nothing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatedCosmos {
    pub heaven_and_earth_formed: bool,
    pub substrate_bytes: usize,
    pub sovereign_creator: &'static str,
}

/// 2 Maccabees 7:28 — Consumes zero-sized [`Nothing`] to bring forth heaven and earth *ex nihilo*.
pub const fn create_ex_nihilo(_void: Nothing) -> CreatedCosmos {
    CreatedCosmos {
        heaven_and_earth_formed: true,
        substrate_bytes: size_of::<Nothing>(),
        sovereign_creator: "The Creator of the world",
    }
}

/// Typestate markers for a martyr's bodily destiny in 2 Maccabees 7.
#[derive(Debug)]
pub struct EarthlyBody;
#[derive(Debug)]
pub struct SlainInFaith;
#[derive(Debug)]
pub struct EverlastingRenewal;

#[derive(Debug, PartialEq, Eq)]
pub struct MartyrBody<State> {
    pub brother_number: u8,
    pub confession: &'static str,
    pub bodily_limbs_restored: bool,
    _state: PhantomData<State>,
}

impl MartyrBody<EarthlyBody> {
    pub const fn stand_before_antiochus(brother_number: u8, confession: &'static str) -> Self {
        Self {
            brother_number,
            confession,
            bodily_limbs_restored: false,
            _state: PhantomData,
        }
    }

    /// 2 Maccabees 7:1–40 — Steadfast refusal to break God's Law under torture.
    pub const fn endure_martyrdom(self) -> MartyrBody<SlainInFaith> {
        MartyrBody {
            brother_number: self.brother_number,
            confession: self.confession,
            bodily_limbs_restored: false,
            _state: PhantomData,
        }
    }
}

impl MartyrBody<SlainInFaith> {
    /// 2 Maccabees 7:9, 11, 14, 23 — The King of the universe raises the faithful to everlasting life.
    pub const fn raise_to_everlasting_life(self) -> MartyrBody<EverlastingRenewal> {
        MartyrBody {
            brother_number: self.brother_number,
            confession: self.confession,
            bodily_limbs_restored: true,
            _state: PhantomData,
        }
    }
}

impl MartyrBody<EverlastingRenewal> {
    pub const fn has_everlasting_life(&self) -> bool {
        self.bodily_limbs_restored
    }
}

/// 2 Maccabees 7:14 — Contrast between the martyrs and persecutor Antiochus IV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EternalDestiny {
    FaithfulMartyr,
    PersecutorAntiochus,
}

impl EternalDestiny {
    pub const fn resurrection_to_life(self) -> bool {
        matches!(self, Self::FaithfulMartyr)
    }
}

/// All seven sons' testimonies (2 Maccabees 7:2–38), crowned by their mother's steadfast exhortation (7:20–29, 41).
pub const SEVEN_SONS_TESTIMONIES: [(u8, &str); 7] = [
    (
        1,
        "We are ready to die rather than transgress the laws of our fathers",
    ),
    (2, RESURRECTION_CONFESSION),
    (
        3,
        "From Heaven I received these limbs, and from Him I hope to get them back",
    ),
    (
        4,
        "Cherish the hope given by God of being raised again by Him",
    ),
    (5, "Do not think our race has been forsaken by God"),
    (
        6,
        "We suffer because of our own sins, yet do not think you will go unpunished",
    ),
    (
        7,
        "I give up body and life for the laws of our fathers, appealing to God for mercy",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotherOfSeven {
    pub sons_exhorted: u8,
    pub confessed_ex_nihilo: bool,
    pub died_last_in_faith: bool,
}

impl MotherOfSeven {
    /// 2 Maccabees 7:20–29, 41 — Strengthened every son in the ancestral tongue and followed them in martyrdom.
    pub fn witness_all_seven() -> (Self, usize) {
        let mut raised_count = 0usize;
        for (num, words) in SEVEN_SONS_TESTIMONIES {
            let raised = MartyrBody::stand_before_antiochus(num, words)
                .endure_martyrdom()
                .raise_to_everlasting_life();
            if raised.has_everlasting_life() {
                raised_count += 1;
            }
        }
        let mother = Self {
            sons_exhorted: 7,
            confessed_ex_nihilo: true,
            died_last_in_faith: true,
        };
        (mother, raised_count)
    }
}

// --- Chapters 12 & 15: Resurrection Intercession, Jeremiah's Golden Sword, & Victory over Nicanor ---

/// 2 Maccabees 12:43–44 — Intercession for the fallen is coherent specifically because of resurrection hope.
pub const fn prayer_for_fallen_is_meaningful(believes_in_resurrection: bool) -> bool {
    believes_in_resurrection
}

/// 2 Maccabees 15:15–16 — Holy golden sword handed to Judas by the prophet Jeremiah in a dream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldenSword {
    pub giver: &'static str,
    pub recipient: &'static str,
}

impl GoldenSword {
    pub const fn received_in_vision() -> Self {
        Self {
            giver: "Jeremiah the prophet",
            recipient: "Judas Maccabeus",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NicanorVictory {
    pub sovereign_in_heaven_vindicated: bool,
    pub nicanor_troops_slain: u32,
    pub festival_date: &'static str,
    pub sword_giver: &'static str,
    pub sword_recipient: &'static str,
}

/// 2 Maccabees 15:1–36 — Judas invokes the angel who struck Sennacherib's camp and defeats Nicanor on 13 Adar.
pub const fn defeat_nicanor(
    sword: GoldenSword,
    invoked_sennacherib_deliverance: bool,
) -> Result<NicanorVictory, &'static str> {
    if !invoked_sennacherib_deliverance {
        return Err("2 Maccabees 15:22 - Victory rests on invoking the Sovereign of heaven");
    }
    Ok(NicanorVictory {
        sovereign_in_heaven_vindicated: true,
        nicanor_troops_slain: 35_000,
        festival_date: NICANOR_DAY,
        sword_giver: sword.giver,
        sword_recipient: sword.recipient,
    })
}

pub fn execute() -> BookWitness {
    let treasury = TempleTreasury::under_onias_iii();
    let raid = treasury.confiscate("Heliodorus");
    let ch3_ok = treasury.reserved_for_widows_and_orphans
        && matches!(
            raid,
            Err(HeavenlyScourging {
                intruder: "Heliodorus",
                golden_rider_appeared: true,
                shining_youths_count: 2,
                spared_by_onias_intercession: true,
            })
        );

    let eleazar = EleazarTheScribe::aged_ninety();
    let ch6_ok = eleazar
        .answer_coercion(CoercionScheme::EatForbiddenSwine)
        .is_err()
        && eleazar
            .answer_coercion(CoercionScheme::FeignWithLawfulMeat)
            .is_err_and(|r| r.age == 90 && r.refused_hypocrisy && r.noble_example_for_youth);

    let cosmos = create_ex_nihilo(Nothing);
    let (mother, raised_count) = MotherOfSeven::witness_all_seven();
    let ch7_ok = cosmos.heaven_and_earth_formed
        && cosmos.substrate_bytes == 0
        && mother.sons_exhorted == 7
        && mother.confessed_ex_nihilo
        && mother.died_last_in_faith
        && raised_count == 7
        && EternalDestiny::FaithfulMartyr.resurrection_to_life()
        && !EternalDestiny::PersecutorAntiochus.resurrection_to_life()
        && RESURRECTION_CONFESSION.contains("everlasting renewal of life")
        && CREATION_EX_NIHILO_CONFESSION.contains("not make heaven and earth");

    let sword = GoldenSword::received_in_vision();
    let victory = defeat_nicanor(sword, true);
    let ch12_15_ok = prayer_for_fallen_is_meaningful(true)
        && !prayer_for_fallen_is_meaningful(false)
        && victory.is_ok_and(|v| {
            v.sovereign_in_heaven_vindicated
                && v.nicanor_troops_slain == 35_000
                && v.festival_date == NICANOR_DAY
                && v.sword_giver == "Jeremiah the prophet"
                && v.sword_recipient == "Judas Maccabeus"
        });

    let passed = ch3_ok && ch6_ok && ch7_ok && ch12_15_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_maccabees_witness_and_creation_ex_nihilo() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 73);
        amen!(witness.name, "2 Maccabees");
        amen!(witness.chapters_modeled, 15);

        amen!(size_of::<Nothing>(), 0);
        let cosmos = create_ex_nihilo(Nothing);
        amen!(cosmos.heaven_and_earth_formed);
        amen!(cosmos.substrate_bytes, 0);
    }

    #[test]
    fn heliodorus_eleazar_seven_sons_and_nicanor_edge_cases() {
        let treasury = TempleTreasury::under_onias_iii();
        amen!(treasury.silver_talents, 400);
        amen!(treasury.gold_talents, 200);
        let repulse = treasury
            .confiscate("Heliodorus")
            .expect_err("heaven guards widows and orphans");
        amen!(repulse.shining_youths_count, 2);
        amen!(repulse.golden_rider_appeared);

        let eleazar = EleazarTheScribe::aged_ninety();
        let overt_refusal = eleazar
            .answer_coercion(CoercionScheme::EatForbiddenSwine)
            .expect_err("refuses forbidden swine");
        amen!(
            overt_refusal.rejected_scheme,
            CoercionScheme::EatForbiddenSwine
        );
        amen!(!overt_refusal.refused_hypocrisy);
        let refusal = eleazar
            .answer_coercion(CoercionScheme::FeignWithLawfulMeat)
            .expect_err("refuses even feigned apostasy");
        amen!(refusal.rejected_scheme, CoercionScheme::FeignWithLawfulMeat);
        amen!(refusal.refused_hypocrisy);
        amen!(refusal.noble_example_for_youth);

        let (mother, raised) = MotherOfSeven::witness_all_seven();
        amen!(mother.sons_exhorted, 7);
        amen!(raised, 7);
        amen!(SEVEN_SONS_TESTIMONIES[1].1, RESURRECTION_CONFESSION);
        amen!(EternalDestiny::FaithfulMartyr.resurrection_to_life());
        amen!(!EternalDestiny::PersecutorAntiochus.resurrection_to_life());

        let sword = GoldenSword::received_in_vision();
        amen!(defeat_nicanor(sword, false).is_err());
        let win = defeat_nicanor(sword, true).expect("Nicanor defeated");
        amen!(win.festival_date, "13 Adar");
        amen!(win.nicanor_troops_slain, 35_000);
    }
}
