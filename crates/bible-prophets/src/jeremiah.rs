//! # Book 24: Jeremiah (52 Chapters)
//!
//! All 52 chapters of the Weeping Prophet: prenatal ordination & the Almond Rod / Boiling Pot
//! visions (Ch 1), broken cisterns vs. living waters (Ch 2) & trees planted by waters (Ch 17),
//! the Potter's Wheel reshaping a marred `&mut ClayVessel` into a noble vessel (Ch 18),
//! the Righteous Branch (Ch 23), the exact 70-year Babylonian captivity timer rebuking false
//! haste and unveiling plans for hope and a future (Ch 25, 28, 29:10-11), the New Covenant
//! inscribed upon hearts rather than breakable stone tablets (Ch 31:31-34), buying the field
//! at Anathoth under siege (Ch 32), Baruch rewriting Jehoiakim's burned scroll with added
//! words (Ch 36), Ebed-melech's cistern rescue (Ch 38), and Jehoiachin's release (Ch 52).

use alloc::vec;
use alloc::vec::Vec;

use bible_core::{BookWitness, Covenant, Human, NewCovenantPromise, Prophecy, Sin};

pub const BOOK_ID: u8 = 24;
pub const NAME: &str = "Jeremiah";
pub const CHAPTERS: u16 = 52;
pub const PATTERN: &str = "Prenatal call / Potter &mut ClayVessel reshape / Exact 70-year captivity timer / New Covenant on heart / Anathoth siege deed & Baruch rewritten scroll";

pub const CAPTIVITY_YEARS: u16 = 70;
pub const ANATHOTH_PRICE_SHEKELS: u16 = 17;
pub const RIGHTEOUS_BRANCH_NAME: &str = "THE LORD OUR RIGHTEOUSNESS";
pub const SIXFOLD_MANDATE: [&str; 6] = [
    "root out",
    "pull down",
    "destroy",
    "throw down",
    "build",
    "plant",
];

// --- 1. Ch 1: Prenatal Call & Almond Rod / Boiling Pot Visions ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrenatalCall {
    pub prophet: &'static str,
    pub known_before_womb: bool,
    pub sanctified_before_birth: bool,
    pub youth_objection_overruled: bool,
    pub mandate: [&'static str; 6],
}

impl PrenatalCall {
    /// Jeremiah 1:5-10 - Ordained a prophet to the nations before birth.
    pub const fn ordain_before_birth(prophet: &'static str) -> Self {
        Self {
            prophet,
            known_before_womb: true,
            sanctified_before_birth: true,
            youth_objection_overruled: true,
            mandate: SIXFOLD_MANDATE,
        }
    }
    pub const fn uprooting_tasks(&self) -> usize {
        4
    }
    pub const fn planting_tasks(&self) -> usize {
        2
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InauguralVision {
    AlmondRod,
    BoilingPotFromNorth,
}

impl InauguralVision {
    pub const fn reference(self) -> &'static str {
        match self {
            Self::AlmondRod => "Jeremiah 1:11-12",
            Self::BoilingPotFromNorth => "Jeremiah 1:13-15",
        }
    }
    pub const fn interpretation(self) -> &'static str {
        match self {
            Self::AlmondRod => "The LORD watches over His word to perform it",
            Self::BoilingPotFromNorth => "Judgment pours forth upon Judah from the north",
        }
    }
}

// --- 2. Ch 2 & 17: Broken Cisterns vs. Living Waters & Heart Trust ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterSource {
    FountainOfLivingWaters,
    BrokenCistern { capacity_liters: u32 },
}

impl WaterSource {
    /// Jeremiah 2:13 - Broken cisterns hold no water regardless of nominal capacity.
    pub const fn holds_water(self) -> bool {
        matches!(self, Self::FountainOfLivingWaters)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustOutcome {
    DesertShrub {
        sees_good_when_it_comes: bool,
    },
    TreeByWaters {
        leaf_stays_green: bool,
        fears_drought: bool,
    },
}

/// Jeremiah 17:5-8 - Contrast between trusting flesh and trusting the LORD.
pub const fn evaluate_trust(trusts_in_lord: bool) -> TrustOutcome {
    if trusts_in_lord {
        TrustOutcome::TreeByWaters {
            leaf_stays_green: true,
            fears_drought: false,
        }
    } else {
        TrustOutcome::DesertShrub {
            sees_good_when_it_comes: false,
        }
    }
}

// --- 3. Ch 18: The Potter's Wheel (&mut ClayVessel Marred -> Noble Vessel) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VesselCondition {
    RawClay,
    Marred,
    NobleVessel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClayVessel {
    pub house_name: &'static str,
    pub condition: VesselCondition,
    pub purpose: &'static str,
    pub wheel_passes: u8,
}

impl ClayVessel {
    pub const fn marred_on_wheel(house_name: &'static str) -> Self {
        Self {
            house_name,
            condition: VesselCondition::Marred,
            purpose: "Unformed marred clay",
            wheel_passes: 1,
        }
    }
    pub const fn is_noble(&self) -> bool {
        matches!(self.condition, VesselCondition::NobleVessel)
    }
}

/// Jeremiah 18:1-6 - The Sovereign Potter reshapes a marred `&mut ClayVessel` in place.
#[derive(Debug, Clone, Copy, Default)]
pub struct Potter;

impl Potter {
    pub fn reshape(&self, vessel: &mut ClayVessel, new_purpose: &'static str) -> bool {
        if vessel.is_noble() {
            return false;
        }
        vessel.condition = VesselCondition::NobleVessel;
        vessel.purpose = new_purpose;
        vessel.wheel_passes = vessel.wheel_passes.saturating_add(1);
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NationalResponse {
    RepentsFromEvil,
    TurnsToEvil,
}

/// Jeremiah 18:7-10 - Repentance turns away threatened judgment; apostasy forfeits blessing.
pub const fn sovereign_decree(response: NationalResponse) -> &'static str {
    match response {
        NationalResponse::RepentsFromEvil => "Relent of the evil thought to do unto it",
        NationalResponse::TurnsToEvil => "Relent of the good wherewith He said He would benefit it",
    }
}

// --- 4. Ch 25, 28, & 29:10-11: Exact 70-Year Babylonian Captivity Timer ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HopeAndFuture {
    pub plans_of_peace: bool,
    pub plans_of_evil: bool,
    pub expected_end: bool,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptivityError {
    PrematureReturnClaim { years_remaining: u16 },
}

/// Jeremiah 25:11 & 29:10-11 - Exact 70-year timer refuting Hananiah's 2-year claim (Ch 28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BabylonianExileTimer {
    elapsed_years: u16,
}

impl BabylonianExileTimer {
    pub const fn new() -> Self {
        Self { elapsed_years: 0 }
    }
    pub fn advance_years(&mut self, years: u16) {
        self.elapsed_years = self.elapsed_years.saturating_add(years);
    }
    pub const fn elapsed_years(&self) -> u16 {
        self.elapsed_years
    }
    pub const fn remaining_years(&self) -> u16 {
        CAPTIVITY_YEARS.saturating_sub(self.elapsed_years)
    }
    pub const fn is_complete(&self) -> bool {
        self.elapsed_years >= CAPTIVITY_YEARS
    }

    /// Jeremiah 29:10-11 - Unlocks plans of peace and a future only when 70 years are completed.
    pub const fn claim_return_promise(&self) -> Result<HopeAndFuture, CaptivityError> {
        if self.elapsed_years < CAPTIVITY_YEARS {
            return Err(CaptivityError::PrematureReturnClaim {
                years_remaining: self.remaining_years(),
            });
        }
        Ok(HopeAndFuture {
            plans_of_peace: true,
            plans_of_evil: false,
            expected_end: true,
            reference: "Jeremiah 29:10-11",
        })
    }
}

// --- 5. Ch 31:31-34: The New Covenant Written Upon Hearts ---

/// Jeremiah 31:31-33 - Cross-Bible New Covenant prophecy fulfilled in Luke 22:20 & Hebrews 8.
pub const fn prophesy_new_covenant() -> Prophecy<NewCovenantPromise> {
    Prophecy::issue(
        "Jeremiah 31:31-33",
        "I will put my law in their inward parts, and write it in their hearts",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LawMedium {
    StoneTablets {
        broken_by_israel: bool,
    },
    InscribedHeart {
        inward_parts: bool,
        sins_remembered: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewCovenantSeal {
    pub covenant: Covenant<NewCovenantPromise>,
    pub medium: LawMedium,
    pub forgiven_sins: usize,
    pub oracle_ref: &'static str,
}

/// Jeremiah 31:31-34 - Writes the Law upon hearts instead of stone and remembers sins no more.
pub fn inscribe_new_covenant(
    prophecy: Prophecy<NewCovenantPromise>,
    confessed_sins: Vec<Sin>,
) -> NewCovenantSeal {
    let forgiven_sins = confessed_sins.len();
    drop(confessed_sins);
    let fulfilled = prophecy.fulfill("Jeremiah 31:33; Hebrews 8:8-10");
    NewCovenantSeal {
        covenant: Covenant::establish("Jeremiah 31:33", "Law written upon hearts"),
        medium: LawMedium::InscribedHeart {
            inward_parts: true,
            sins_remembered: 0,
        },
        forgiven_sins,
        oracle_ref: fulfilled.issued_at,
    }
}

// --- 6. Ch 32, 36, 38 & 52: Anathoth Siege Deed, Baruch's Scroll, Cistern & Hope ---

/// Jeremiah 32:6-15 - Faith investment purchasing ancestral land while Babylon besieges Jerusalem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnathothDeed {
    pub buyer: &'static str,
    pub seller: &'static str,
    pub price_shekels: u16,
    pub bought_during_siege: bool,
    pub witness_copies: u8,
    pub preserved_in_earthen_vessel: bool,
}

pub const fn buy_field_at_anathoth(under_siege: bool) -> AnathothDeed {
    AnathothDeed {
        buyer: "Jeremiah",
        seller: "Hanameel",
        price_shekels: ANATHOTH_PRICE_SHEKELS,
        bought_during_siege: under_siege,
        witness_copies: 2,
        preserved_in_earthen_vessel: true,
    }
}

/// Jeremiah 36:21-32 - Physical scroll burned by King Jehoiakim, then rewritten with added words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropheticScroll {
    pub scribe: &'static str,
    pub edition: u8,
    oracles: Vec<&'static str>,
}

impl PropheticScroll {
    pub fn dictate(scribe: &'static str, oracles: Vec<&'static str>) -> Self {
        Self {
            scribe,
            edition: 1,
            oracles,
        }
    }
    pub fn oracle_count(&self) -> usize {
        self.oracles.len()
    }
    pub fn oracles(&self) -> &[&'static str] {
        &self.oracles
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct BurnedScrollAshes {
    pub burned_by: &'static str,
    preserved_words: Vec<&'static str>,
}

/// Jeremiah 36:23 - Jehoiakim slices and burns the parchment by move; the spoken words endure.
pub fn burn_scroll_in_hearth(scroll: PropheticScroll) -> BurnedScrollAshes {
    BurnedScrollAshes {
        burned_by: "King Jehoiakim",
        preserved_words: scroll.oracles,
    }
}

/// Jeremiah 36:32 - Baruch rewrites every prior oracle and appends many like words.
pub fn baruch_rewrite_scroll(
    ashes: BurnedScrollAshes,
    added_oracles: &[&'static str],
) -> PropheticScroll {
    let mut oracles = ashes.preserved_words;
    oracles.extend_from_slice(added_oracles);
    PropheticScroll {
        scribe: "Baruch",
        edition: 2,
        oracles,
    }
}

/// Jeremiah 38:7-13 & 52:31-34 - Cistern rescue by Ebed-melech and Jehoiachin's royal release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExileEndWitness {
    pub rescued_from_cistern_by: &'static str,
    pub jehoiachin_release_year: u8,
    pub davidic_lamp_preserved: bool,
}

pub const fn final_chapters_witness() -> ExileEndWitness {
    ExileEndWitness {
        rescued_from_cistern_by: "Ebed-melech",
        jehoiachin_release_year: 37,
        davidic_lamp_preserved: true,
    }
}

const _: () = {
    if CAPTIVITY_YEARS != 70 || ANATHOTH_PRICE_SHEKELS != 17 || SIXFOLD_MANDATE.len() != 6 {
        panic!("Jeremiah chronological, deed, and mandate constants must match Scripture");
    }
};

pub fn execute() -> BookWitness {
    let call = PrenatalCall::ordain_before_birth("Jeremiah");
    let ch01_ok = call.known_before_womb
        && call.sanctified_before_birth
        && call.youth_objection_overruled
        && call.uprooting_tasks() + call.planting_tasks() == call.mandate.len()
        && InauguralVision::AlmondRod
            .interpretation()
            .contains("watches")
        && InauguralVision::BoilingPotFromNorth.reference() == "Jeremiah 1:13-15"
        && WaterSource::FountainOfLivingWaters.holds_water()
        && !WaterSource::BrokenCistern {
            capacity_liters: 10_000,
        }
        .holds_water()
        && evaluate_trust(true)
            == TrustOutcome::TreeByWaters {
                leaf_stays_green: true,
                fears_drought: false,
            };

    let potter = Potter;
    let mut vessel = ClayVessel::marred_on_wheel("House of Israel");
    let potter_ok = potter.reshape(&mut vessel, "Vessel of honor")
        && vessel.is_noble()
        && vessel.wheel_passes == 2
        && !potter.reshape(&mut vessel, "Unchanged")
        && sovereign_decree(NationalResponse::RepentsFromEvil).contains("Relent of the evil");

    let mut timer = BabylonianExileTimer::new();
    timer.advance_years(2);
    let premature = timer.claim_return_promise()
        == Err(CaptivityError::PrematureReturnClaim {
            years_remaining: 68,
        });
    timer.advance_years(68);
    let timer_ok = premature
        && timer.is_complete()
        && timer.elapsed_years() == 70
        && timer
            .claim_return_promise()
            .is_ok_and(|h| h.plans_of_peace && !h.plans_of_evil && h.expected_end);

    let mut judah = Human::from_dust("House of Judah");
    judah.commit_sin("Jeremiah 31:32", "Broke the covenant of stone tablets");
    let prophecy = prophesy_new_covenant();
    let oracle_ok = prophecy.oracle.contains("hearts");
    let seal = inscribe_new_covenant(prophecy, judah.surrender_sins());
    let covenant_ok = oracle_ok
        && RIGHTEOUS_BRANCH_NAME.contains("RIGHTEOUSNESS")
        && seal.forgiven_sins == 1
        && seal.oracle_ref == "Jeremiah 31:31-33"
        && seal.medium
            == LawMedium::InscribedHeart {
                inward_parts: true,
                sins_remembered: 0,
            };

    let deed = buy_field_at_anathoth(true);
    let first = PropheticScroll::dictate("Baruch", vec!["Repentance", "Babylon warning"]);
    let first_len = first.oracle_count();
    let rewritten = baruch_rewrite_scroll(
        burn_scroll_in_hearth(first),
        &["Judgment on Jehoiakim", "Many like words"],
    );
    let end = final_chapters_witness();
    let finale_ok = deed.price_shekels == 17
        && deed.bought_during_siege
        && deed.preserved_in_earthen_vessel
        && deed.witness_copies == 2
        && rewritten.edition == 2
        && rewritten.oracle_count() > first_len
        && end.davidic_lamp_preserved;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch01_ok && potter_ok && timer_ok && covenant_ok && finale_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn jeremiah_potter_timer_and_new_covenant() {
        let witness = execute();
        amen!(witness.passed);
        amen!((witness.id, witness.chapters_modeled), (BOOK_ID, CHAPTERS));

        let potter = Potter;
        let mut clay = ClayVessel::marred_on_wheel("Judah");
        amen!(!clay.is_noble());
        amen!(potter.reshape(&mut clay, "Noble sanctuary vessel"));
        amen!(clay.is_noble() && clay.wheel_passes == 2);
        amen!(clay.purpose, "Noble sanctuary vessel");

        let mut exile = BabylonianExileTimer::new();
        amen!(exile.remaining_years(), 70);
        exile.advance_years(69);
        amen!(
            exile.claim_return_promise(),
            Err(CaptivityError::PrematureReturnClaim { years_remaining: 1 })
        );
        exile.advance_years(1);
        let hope = exile.claim_return_promise().expect("70 years fulfilled");
        amen!(hope.plans_of_peace && !hope.plans_of_evil && hope.expected_end);
        amen!(hope.reference, "Jeremiah 29:10-11");

        let fulfilled = prophesy_new_covenant().fulfill("Luke 22:20");
        amen!(
            (fulfilled.issued_at, fulfilled.fulfilled_at),
            ("Jeremiah 31:31-33", "Luke 22:20")
        );
        let stone = LawMedium::StoneTablets {
            broken_by_israel: true,
        };
        let seal = inscribe_new_covenant(
            prophesy_new_covenant(),
            vec![Sin::new("Jeremiah 31:34", "Iniquity forgiven")],
        );
        amen!(seal.medium != stone && seal.forgiven_sins == 1);
    }

    #[test]
    fn jeremiah_anathoth_deed_baruch_scroll_and_cisterns() {
        amen!(
            !WaterSource::BrokenCistern {
                capacity_liters: 500
            }
            .holds_water()
        );
        amen!(WaterSource::FountainOfLivingWaters.holds_water());
        amen!(
            evaluate_trust(false),
            TrustOutcome::DesertShrub {
                sees_good_when_it_comes: false
            }
        );

        let deed = buy_field_at_anathoth(true);
        amen!(
            (deed.buyer, deed.seller, deed.price_shekels),
            ("Jeremiah", "Hanameel", 17)
        );
        amen!(deed.bought_during_siege && deed.preserved_in_earthen_vessel);

        let scroll = PropheticScroll::dictate("Baruch", vec!["Oracle I", "Oracle II"]);
        let ashes = burn_scroll_in_hearth(scroll);
        amen!(ashes.burned_by, "King Jehoiakim");
        let second = baruch_rewrite_scroll(ashes, &["Oracle III"]);
        amen!((second.edition, second.oracle_count()), (2, 3));
        amen!(second.oracles().contains(&"Oracle I") && second.oracles().contains(&"Oracle III"));

        let end = final_chapters_witness();
        amen!(
            (end.rescued_from_cistern_by, end.jehoiachin_release_year),
            ("Ebed-melech", 37)
        );
        amen!(end.davidic_lamp_preserved);
    }
}
