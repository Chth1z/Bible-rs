//! # Book 31: Obadiah (1 Chapter, 21 Verses — Shortest Book of the Old Testament)
//!
//! - **Vv. 1–4**: The pride of Edom dwelling in the clefts of the rock (Sela) and setting its
//!   nest among the stars brought down to the ground (`EdomFortress<Exalted>` -> `BroughtLow`).
//! - **Vv. 5–9**: Complete stripping of Esau's hidden treasures (leaving less than thieves or
//!   grape-gatherers), betrayal by confederate allies, and collapse of Teman's wise men.
//! - **Vv. 10–14**: Eightfold indictment for brotherly violence against Jacob in Jerusalem's day
//!   of calamity.
//! - **Vv. 15–16**: Symmetric *lex talionis* ("As thou hast done, it shall be done unto thee:
//!   thy reward shall return upon thine own head").
//! - **Vv. 17–21**: Deliverance on Mount Zion, Jacob as fire and Joseph as flame consuming Esau
//!   as stubble, and the closing proclamation: "And the kingdom shall be the LORD'S."

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 31;
pub const NAME: &str = "Obadiah";
pub const CHAPTERS: u16 = 1;
pub const VERSES: u8 = 21;
pub const PATTERN: &str = "Shortest OT book (1 ch, 21 vv) / Rock-cleft pride humbled / Symmetric lex talionis / LORD's Kingdom";

/// Obadiah 1:15 — Exact symmetric principle of divine retribution.
pub const LEX_TALIONIS: &str =
    "As thou hast done, it shall be done unto thee: thy reward shall return upon thine own head.";

/// Obadiah 1:21 — Final sovereign verdict of the prophecy.
pub const KINGDOM_IS_THE_LORDS: &str = "And the kingdom shall be the LORD'S.";

// --- Verses 1–4: Pride of Edom in the Clefts of the Rock Brought Low ---

#[derive(Debug)]
pub struct Exalted;
#[derive(Debug)]
pub struct BroughtLow;

/// Obadiah 1:3–4 — Edom's rock-cleft stronghold brought down regardless of height or star-nest.
#[derive(Debug)]
pub struct EdomFortress<Elevation> {
    pub rock_cleft_altitude: u32,
    pub nest_among_stars: bool,
    pub proud_boast: &'static str,
    _elevation: PhantomData<Elevation>,
}

impl EdomFortress<Exalted> {
    pub const fn in_clefts_of_rock(rock_cleft_altitude: u32, nest_among_stars: bool) -> Self {
        Self {
            rock_cleft_altitude,
            nest_among_stars,
            proud_boast: "Who shall bring me down to the ground?",
            _elevation: PhantomData,
        }
    }

    /// Obadiah 1:4 — "Though thou set thy nest among the stars, thence will I bring thee down."
    pub const fn bring_down_to_ground(self) -> EdomFortress<BroughtLow> {
        let Self {
            rock_cleft_altitude: _,
            nest_among_stars: _,
            proud_boast: _,
            _elevation: _,
        } = self;
        EdomFortress {
            rock_cleft_altitude: 0,
            nest_among_stars: false,
            proud_boast: "Humbled by the LORD",
            _elevation: PhantomData,
        }
    }
}

impl EdomFortress<BroughtLow> {
    pub const fn is_humbled(&self) -> bool {
        self.rock_cleft_altitude == 0 && !self.nest_among_stars
    }
}

// --- Verses 5–9: Total Pillaging & Betrayed Confederates ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlunderAgent {
    NightThieves,
    GrapeGatherers,
    DivineJudgmentOnEsau,
}

/// Obadiah 1:5–6 — Ordinary thieves leave what exceeds their need; Esau is searched out clean.
pub const fn remaining_treasures(initial_store: u32, agent: PlunderAgent) -> u32 {
    match agent {
        PlunderAgent::NightThieves => initial_store / 2,
        PlunderAgent::GrapeGatherers => initial_store / 5,
        PlunderAgent::DivineJudgmentOnEsau => 0,
    }
}

/// Obadiah 1:7–9 — Allies who ate Edom's bread lay a snare; wise men of Teman fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfederateAlliance {
    pub ate_bread_together: bool,
    pub pushed_to_border: bool,
    pub teman_wisdom_remaining: u32,
}

impl ConfederateAlliance {
    pub const fn collapsed() -> Self {
        Self {
            ate_bread_together: true,
            pushed_to_border: true,
            teman_wisdom_remaining: 0,
        }
    }

    pub const fn deceived_by_allies(&self) -> bool {
        self.ate_bread_together && self.pushed_to_border && self.teman_wisdom_remaining == 0
    }
}

// --- Verses 10–14: Eightfold Indictment of Violence Against Brother Jacob ---

/// Obadiah 1:11–14 — All eight acts of treachery committed against Judah in its day of distress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrotherlyBetrayal {
    StoodOnOtherSide,
    GazedOnDayOfStranger,
    RejoicedOverJudah,
    SpokeProudlyInDistress,
    EnteredGateOfMyPeople,
    LaidHandsOnSubstance,
    StoodInCrossway,
    DeliveredUpSurvivors,
}

impl BrotherlyBetrayal {
    pub const ALL: [Self; 8] = [
        Self::StoodOnOtherSide,
        Self::GazedOnDayOfStranger,
        Self::RejoicedOverJudah,
        Self::SpokeProudlyInDistress,
        Self::EnteredGateOfMyPeople,
        Self::LaidHandsOnSubstance,
        Self::StoodInCrossway,
        Self::DeliveredUpSurvivors,
    ];
}

// --- Verses 15–16: Symmetric Lex Talionis ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggressionDeed {
    pub actor: &'static str,
    pub transgression: BrotherlyBetrayal,
    pub measure: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReturnedReward {
    pub recipient: &'static str,
    pub mirrored_transgression: BrotherlyBetrayal,
    pub exact_measure: u32,
    pub reference: &'static str,
}

/// Obadiah 1:15 — Returns the exact deed and measure upon the perpetrator's own head.
pub const fn lex_talionis(deed: AggressionDeed) -> ReturnedReward {
    ReturnedReward {
        recipient: deed.actor,
        mirrored_transgression: deed.transgression,
        exact_measure: deed.measure,
        reference: "Obadiah 1:15",
    }
}

/// Verifies strict 1:1 symmetry between the deed done and the reward returned.
pub fn is_symmetric_retribution(deed: &AggressionDeed, reward: &ReturnedReward) -> bool {
    deed.actor == reward.recipient
        && deed.transgression == reward.mirrored_transgression
        && deed.measure == reward.exact_measure
}

// --- Verses 17–21: Mount Zion Deliverance & The Kingdom Shall Be the LORD's ---

/// Obadiah 1:18 — House of Jacob is fire, House of Joseph is flame, House of Esau is stubble.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseOfEsauStubble {
    pub bundles: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumedStubble {
    pub bundles_burned: u32,
    pub survivor_remaining: bool,
}

pub const fn ignite_jacob_fire_and_joseph_flame(stubble: HouseOfEsauStubble) -> ConsumedStubble {
    ConsumedStubble {
        bundles_burned: stubble.bundles,
        survivor_remaining: false,
    }
}

/// Obadiah 1:17–21 — Holiness upon Mount Zion, saviours judging Esau, and eternal divine reign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LordsKingdom {
    pub deliverance_on_mount_zion: bool,
    pub holiness_restored: bool,
    pub saviours_judge_esau: bool,
    pub sovereign: &'static str,
}

impl LordsKingdom {
    pub const fn established() -> Self {
        Self {
            deliverance_on_mount_zion: true,
            holiness_restored: true,
            saviours_judge_esau: true,
            sovereign: "The LORD",
        }
    }

    pub const fn is_complete(&self) -> bool {
        self.deliverance_on_mount_zion && self.holiness_restored && self.saviours_judge_esau
    }
}

pub fn execute() -> BookWitness {
    let exalted = EdomFortress::in_clefts_of_rock(u32::MAX, true);
    let humbled = exalted.bring_down_to_ground();
    let pride_ok = humbled.is_humbled();

    let plunder_ok = remaining_treasures(100, PlunderAgent::NightThieves) == 50
        && remaining_treasures(100, PlunderAgent::GrapeGatherers) == 20
        && remaining_treasures(100, PlunderAgent::DivineJudgmentOnEsau) == 0
        && ConfederateAlliance::collapsed().deceived_by_allies();

    let symmetry_ok = BrotherlyBetrayal::ALL.len() == 8
        && BrotherlyBetrayal::ALL
            .iter()
            .enumerate()
            .all(|(idx, &sin)| {
                let deed = AggressionDeed {
                    actor: "Edom",
                    transgression: sin,
                    measure: (idx as u32) + 1,
                };
                let reward = lex_talionis(deed);
                is_symmetric_retribution(&deed, &reward)
            })
        && LEX_TALIONIS.contains("return upon thine own head");

    let burned = ignite_jacob_fire_and_joseph_flame(HouseOfEsauStubble { bundles: 21 });
    let kingdom = LordsKingdom::established();
    let zion_ok = burned.bundles_burned == 21
        && !burned.survivor_remaining
        && kingdom.is_complete()
        && kingdom.sovereign == "The LORD"
        && KINGDOM_IS_THE_LORDS.contains("LORD'S")
        && VERSES == 21;

    let passed = pride_ok && plunder_ok && symmetry_ok && zion_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn shortest_ot_book_and_rock_cleft_pride_humbled() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, 1);
        amen!(VERSES, 21);

        let petra = EdomFortress::in_clefts_of_rock(5_000, true);
        amen!(petra.nest_among_stars);
        let brought_low = petra.bring_down_to_ground();
        amen!(brought_low.is_humbled());
        amen!(brought_low.rock_cleft_altitude, 0);

        amen!(remaining_treasures(500, PlunderAgent::NightThieves) > 0);
        amen!(remaining_treasures(500, PlunderAgent::GrapeGatherers) > 0);
        amen!(
            remaining_treasures(500, PlunderAgent::DivineJudgmentOnEsau),
            0
        );
    }

    #[test]
    fn symmetric_lex_talionis_and_lords_kingdom() {
        let deed = AggressionDeed {
            actor: "Edom",
            transgression: BrotherlyBetrayal::DeliveredUpSurvivors,
            measure: 77,
        };
        let reward = lex_talionis(deed);
        amen!(is_symmetric_retribution(&deed, &reward));
        amen!(reward.recipient, "Edom");
        amen!(reward.exact_measure, 77);

        let mismatched = ReturnedReward {
            recipient: "Edom",
            mirrored_transgression: BrotherlyBetrayal::StoodOnOtherSide,
            exact_measure: 10,
            reference: "Obadiah 1:15",
        };
        amen!(!is_symmetric_retribution(&deed, &mismatched));

        let consumed = ignite_jacob_fire_and_joseph_flame(HouseOfEsauStubble { bundles: 12 });
        amen!(!consumed.survivor_remaining);
        amen!(LordsKingdom::established().is_complete());
    }
}
