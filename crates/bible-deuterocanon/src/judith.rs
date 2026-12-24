//! # Book 68: Judith (16 Chapters)
//!
//! - **Ch. 1–6**: Holofernes's 132,000-strong Assyrian invasion ([`AssyrianHost`])
//!   and Achior the Ammonite's counsel ([`achior_theological_counsel`]).
//! - **Ch. 7–8**: Holofernes's 34-day siege of Bethulia cutting off its springs,
//!   Uzziah's 5-day water ultimatum ([`BethuliaSiege`]), and Judith's stern rebuke
//!   ("put not the Lord to the test", [`evaluate_five_day_ultimatum`]).
//! - **Ch. 9–13**: Judith's fasting, prayer, and faithful strategy typestate
//!   (`WidowInSackcloth -> PrayedAndFasted -> InAssyrianCamp -> BethuliaDeliverance`),
//!   preserving kosher purity and striking Holofernes with his own scimitar.
//! - **Ch. 14–15**: Achior's conversion and the panicked rout of Assyria delivering
//!   Bethulia without shedding Israelite blood ([`rout_assyrian_host`]).
//! - **Ch. 16**: The victorious Song of Judith ([`SONG_OF_JUDITH`]) and lifelong peace.

use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 68;
pub const NAME: &str = "Judith";
pub const CHAPTERS: u16 = 16;
pub const PATTERN: &str = "5-day water ultimatum rebuke / Judith fast-prayer-deliverance typestate / zero Israelite blood shed / Song of Judith";

pub const ASSYRIAN_INFANTRY: u32 = 120_000;
pub const ASSYRIAN_CAVALRY: u32 = 12_000;
pub const SIEGE_WATER_DAYS: u8 = 34;
pub const ULTIMATUM_DAYS: u8 = 5;
pub const JUDITH_LIFESPAN_YEARS: u8 = 105;

/// Judith 8:12 — Judith's rebuke of Bethulia's elders for setting a deadline on God.
pub const DO_NOT_TEST_THE_LORD: &str = "Put not the Lord to the test";
/// Judith 13:15 — Judith's testimony at the gate of Bethulia.
pub const HAND_OF_A_WOMAN: &str = "The Lord has struck him down by the hand of a woman";

// --- Chapters 1–6: Holofernes's Invasion & Achior's Counsel ---

#[derive(Debug, PartialEq, Eq)]
pub struct AssyrianHost {
    pub general: &'static str,
    pub infantry: u32,
    pub cavalry: u32,
    pub demands_king_worship: bool,
}
impl AssyrianHost {
    pub const fn under_holofernes() -> Self {
        Self {
            general: "Holofernes",
            infantry: ASSYRIAN_INFANTRY,
            cavalry: ASSYRIAN_CAVALRY,
            demands_king_worship: true,
        }
    }
    pub const fn total_soldiers(&self) -> u32 {
        self.infantry + self.cavalry
    }
}

/// Judith 5:20–21 — Israel is unconquerable unless they sin against their God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsraelDefenseVerdict {
    UnconquerableUnderGod,
    VulnerableThroughSin,
}

pub const fn achior_theological_counsel(israel_sinned_against_god: bool) -> IsraelDefenseVerdict {
    if israel_sinned_against_god {
        IsraelDefenseVerdict::VulnerableThroughSin
    } else {
        IsraelDefenseVerdict::UnconquerableUnderGod
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AchiorState {
    AmmoniteCounselor,
    BoundAtBethulia,
    CircumcisedInIsrael,
}

// --- Chapters 7–8: Siege of Bethulia & 5-Day Water Ultimatum Rebuke ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BethuliaSiege {
    pub springs_seized_days: u8,
    pub cisterns_remaining_liters: u16,
    pub uzziah_ultimatum_days: u8,
}
impl BethuliaSiege {
    pub const fn thirty_fourth_day() -> Self {
        Self {
            springs_seized_days: SIEGE_WATER_DAYS,
            cisterns_remaining_liters: 0,
            uzziah_ultimatum_days: ULTIMATUM_DAYS,
        }
    }
    pub const fn water_exhausted(&self) -> bool {
        self.cisterns_remaining_liters == 0 && self.springs_seized_days >= SIEGE_WATER_DAYS
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UltimatumRebuke {
    PutNotTheLordToTest { deadline_days: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulWatch {
    pub refuses_human_deadline: bool,
    pub trusts_divine_timing: bool,
}

/// Judith 8:12–17 — Setting a 5-day (or any positive) deadline puts the Lord to the test.
pub const fn evaluate_five_day_ultimatum(
    deadline_days: u8,
) -> Result<FaithfulWatch, UltimatumRebuke> {
    if deadline_days > 0 {
        return Err(UltimatumRebuke::PutNotTheLordToTest { deadline_days });
    }
    Ok(FaithfulWatch {
        refuses_human_deadline: true,
        trusts_divine_timing: true,
    })
}

// --- Chapters 9–13: Judith's Fasting, Prayer, & Faithful Strategy Typestate ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidowInSackcloth;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrayedAndFasted;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InAssyrianCamp;

/// Judith 10:5, 12:2 — Kosher provisions ensuring Judith never eats Gentile food.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KosherProvisions {
    pub parched_grain: bool,
    pub figs_and_pure_bread: bool,
    pub olive_oil_and_wine: bool,
    pub touched_gentile_table: bool,
}
impl KosherProvisions {
    pub const fn packed_by_maid() -> Self {
        Self {
            parched_grain: true,
            figs_and_pure_bread: true,
            olive_oil_and_wine: true,
            touched_gentile_table: false,
        }
    }
    pub const fn is_pure(&self) -> bool {
        self.parched_grain
            && self.figs_and_pure_bread
            && self.olive_oil_and_wine
            && !self.touched_gentile_table
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolofernesCondition {
    GuardedAndSober,
    DrunkAndAloneInTent,
}

/// Non-`Copy` weapon: Holofernes's own scimitar taken from his bedpost (Judith 13:6–8).
#[derive(Debug, PartialEq, Eq)]
pub struct HolofernesScimitar {
    pub origin: &'static str,
}
impl HolofernesScimitar {
    pub const fn on_bedpost() -> Self {
        Self {
            origin: "Holofernes's bedpost",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BethuliaDeliverance {
    pub heroine: &'static str,
    pub struck_by_hand_of_woman: bool,
    pub chastity_undefiled: bool,
    pub canopy_taken: bool,
    israelite_blood_shed: u32,
}
impl BethuliaDeliverance {
    pub const fn israelite_blood_shed(&self) -> u32 {
        self.israelite_blood_shed
    }
}

/// Linear typestate: `WidowInSackcloth -> PrayedAndFasted -> InAssyrianCamp -> BethuliaDeliverance`.
#[derive(Debug, PartialEq, Eq)]
pub struct JudithMission<State> {
    pub heroine: &'static str,
    pub widowhood_months: u8,
    pub nightly_prayer_days: u8,
    _state: PhantomData<State>,
}
impl JudithMission<WidowInSackcloth> {
    /// Judith 8:4–6 — Widow of Manasseh for 3 years and 4 months (40 months).
    pub const fn from_rooftop_tent() -> Self {
        Self {
            heroine: "Judith",
            widowhood_months: 40,
            nightly_prayer_days: 0,
            _state: PhantomData,
        }
    }
    /// Judith 9:1–14 — Fasting in sackcloth and ashes at the evening incense hour.
    pub fn fast_and_pray(
        self,
        sackcloth_and_ashes: bool,
        at_evening_incense: bool,
    ) -> Result<JudithMission<PrayedAndFasted>, &'static str> {
        if !sackcloth_and_ashes || !at_evening_incense {
            return Err("Judith 9:1 - Humble fasting and prayer must precede the strategy");
        }
        Ok(JudithMission {
            heroine: self.heroine,
            widowhood_months: self.widowhood_months,
            nightly_prayer_days: 0,
            _state: PhantomData,
        })
    }
}
impl JudithMission<PrayedAndFasted> {
    /// Judith 10–12 — Entering the Assyrian camp with pure kosher food and 3 nights of prayer.
    pub fn enter_assyrian_camp(
        self,
        provisions: KosherProvisions,
        nightly_prayer_days: u8,
    ) -> Result<JudithMission<InAssyrianCamp>, &'static str> {
        if !provisions.is_pure() {
            return Err("Judith 12:2 - Judith refused to defile herself at Holofernes's table");
        }
        if nightly_prayer_days < 3 {
            return Err("Judith 12:7 - Three nights of valley prayer established the escape path");
        }
        Ok(JudithMission {
            heroine: self.heroine,
            widowhood_months: self.widowhood_months,
            nightly_prayer_days,
            _state: PhantomData,
        })
    }
}
impl JudithMission<InAssyrianCamp> {
    /// Judith 13:4–16 — Praying for strength and striking Holofernes with his own scimitar,
    /// delivering Bethulia without shedding Israelite blood.
    pub fn deliver_bethulia(
        self,
        condition: HolofernesCondition,
        scimitar: HolofernesScimitar,
        prayed_for_strength: bool,
    ) -> Result<BethuliaDeliverance, &'static str> {
        if !prayed_for_strength {
            return Err("Judith 13:7 - Strengthen me today, O Lord God of Israel");
        }
        if !matches!(condition, HolofernesCondition::DrunkAndAloneInTent) {
            return Err("Judith 13:2 - Deliverance came when Holofernes lay drunk alone");
        }
        let _ = scimitar;
        Ok(BethuliaDeliverance {
            heroine: self.heroine,
            struck_by_hand_of_woman: true,
            chastity_undefiled: true,
            canopy_taken: true,
            israelite_blood_shed: 0,
        })
    }
}

// --- Chapters 14–16: Panic Rout, Song of Judith, & Lifelong Peace ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiegeVictory {
    pub enemies_routed: u32,
    pub israelite_blood_shed: u32,
    pub achior_state: AchiorState,
    pub high_priest_blessing: &'static str,
}

/// Judith 14–15 — Panic breaks the 132,000-strong army; Achior converts; zero Israelite blood shed.
pub fn rout_assyrian_host(deliverance: &BethuliaDeliverance, host: AssyrianHost) -> SiegeVictory {
    SiegeVictory {
        enemies_routed: host.total_soldiers(),
        israelite_blood_shed: deliverance.israelite_blood_shed(),
        achior_state: AchiorState::CircumcisedInIsrael,
        high_priest_blessing: "You are the glory of Jerusalem, the great boast of Israel",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SongStanza {
    pub reference: &'static str,
    pub line: &'static str,
}

/// Judith 16:1–17 — The Song of Judith echoing Exodus 15 and Judges 5.
pub const SONG_OF_JUDITH: [SongStanza; 6] = [
    SongStanza {
        reference: "Judith 16:1",
        line: "Begin a song to my God with tambourines, sing to my Lord with cymbals",
    },
    SongStanza {
        reference: "Judith 16:2",
        line: "For the Lord is a God who crushes wars",
    },
    SongStanza {
        reference: "Judith 16:3-4",
        line: "Asshur boasted he would burn my territory and dash my infants to the ground",
    },
    SongStanza {
        reference: "Judith 16:5-6",
        line: "The Lord Almighty has foiled them by the hand of a woman",
    },
    SongStanza {
        reference: "Judith 16:15",
        line: "The mountains shall shake and rocks melt like wax before you",
    },
    SongStanza {
        reference: "Judith 16:17",
        line: "Woe to the nations that rise up against my people",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JudithLegacy {
    pub canopy_dedicated_at_jerusalem: bool,
    pub maidservant_freed: bool,
    pub age_at_death: u8,
    pub peace_all_her_days: bool,
}
impl JudithLegacy {
    pub const RECORD: Self = Self {
        canopy_dedicated_at_jerusalem: true,
        maidservant_freed: true,
        age_at_death: JUDITH_LIFESPAN_YEARS,
        peace_all_her_days: true,
    };
}

pub fn execute() -> BookWitness {
    let host = AssyrianHost::under_holofernes();
    let ch1_6_ok = host.total_soldiers() == 132_000
        && host.demands_king_worship
        && achior_theological_counsel(false) == IsraelDefenseVerdict::UnconquerableUnderGod
        && achior_theological_counsel(true) == IsraelDefenseVerdict::VulnerableThroughSin;

    let siege = BethuliaSiege::thirty_fourth_day();
    let ch7_8_ok = siege.water_exhausted()
        && evaluate_five_day_ultimatum(siege.uzziah_ultimatum_days)
            == Err(UltimatumRebuke::PutNotTheLordToTest { deadline_days: 5 })
        && evaluate_five_day_ultimatum(0)
            .is_ok_and(|w| w.refuses_human_deadline && w.trusts_divine_timing)
        && DO_NOT_TEST_THE_LORD.contains("test");

    let ch9_15_ok = JudithMission::<WidowInSackcloth>::from_rooftop_tent()
        .fast_and_pray(true, true)
        .and_then(|p| p.enter_assyrian_camp(KosherProvisions::packed_by_maid(), 3))
        .and_then(|c| {
            c.deliver_bethulia(
                HolofernesCondition::DrunkAndAloneInTent,
                HolofernesScimitar::on_bedpost(),
                true,
            )
        })
        .is_ok_and(|deliv| {
            let victory = rout_assyrian_host(&deliv, host);
            deliv.struck_by_hand_of_woman
                && deliv.chastity_undefiled
                && deliv.canopy_taken
                && deliv.israelite_blood_shed() == 0
                && victory.enemies_routed == 132_000
                && victory.israelite_blood_shed == 0
                && victory.achior_state == AchiorState::CircumcisedInIsrael
                && HAND_OF_A_WOMAN.contains("woman")
        });

    let ch16_ok = SONG_OF_JUDITH.len() == 6
        && SONG_OF_JUDITH[1].line.contains("crushes wars")
        && SONG_OF_JUDITH[3].line.contains("hand of a woman")
        && JudithLegacy::RECORD.canopy_dedicated_at_jerusalem
        && JudithLegacy::RECORD.maidservant_freed
        && JudithLegacy::RECORD.age_at_death == 105
        && JudithLegacy::RECORD.peace_all_her_days;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_6_ok && ch7_8_ok && ch9_15_ok && ch16_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn judith_witness_and_ultimatum_rebuke() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(SONG_OF_JUDITH.len(), 6);
        amen!(SONG_OF_JUDITH[5].reference, "Judith 16:17");
        amen!(
            evaluate_five_day_ultimatum(5),
            Err(UltimatumRebuke::PutNotTheLordToTest { deadline_days: 5 })
        );
        amen!(evaluate_five_day_ultimatum(1).is_err());
        amen!(evaluate_five_day_ultimatum(0).is_ok());
    }

    #[test]
    fn mission_guards_and_bloodless_deliverance() {
        let defiled = KosherProvisions {
            touched_gentile_table: true,
            ..KosherProvisions::packed_by_maid()
        };
        amen!(
            JudithMission::from_rooftop_tent()
                .fast_and_pray(false, true)
                .is_err()
        );
        amen!(
            JudithMission::from_rooftop_tent()
                .fast_and_pray(true, true)
                .and_then(|p| p.enter_assyrian_camp(defiled, 3))
                .is_err()
        );
        amen!(
            JudithMission::from_rooftop_tent()
                .fast_and_pray(true, true)
                .and_then(|p| p.enter_assyrian_camp(KosherProvisions::packed_by_maid(), 2))
                .is_err()
        );
        amen!(
            JudithMission::from_rooftop_tent()
                .fast_and_pray(true, true)
                .and_then(|p| p.enter_assyrian_camp(KosherProvisions::packed_by_maid(), 3))
                .and_then(|c| c.deliver_bethulia(
                    HolofernesCondition::GuardedAndSober,
                    HolofernesScimitar::on_bedpost(),
                    true
                ))
                .is_err()
        );

        let deliv = JudithMission::from_rooftop_tent()
            .fast_and_pray(true, true)
            .and_then(|p| p.enter_assyrian_camp(KosherProvisions::packed_by_maid(), 3))
            .and_then(|c| {
                c.deliver_bethulia(
                    HolofernesCondition::DrunkAndAloneInTent,
                    HolofernesScimitar::on_bedpost(),
                    true,
                )
            })
            .expect("deliverance succeeds");
        let victory = rout_assyrian_host(&deliv, AssyrianHost::under_holofernes());
        amen!(victory.israelite_blood_shed, 0);
        amen!(victory.enemies_routed, 132_000);
        amen!(victory.achior_state, AchiorState::CircumcisedInIsrael);
        amen!(
            achior_theological_counsel(false),
            IsraelDefenseVerdict::UnconquerableUnderGod
        );
    }
}
