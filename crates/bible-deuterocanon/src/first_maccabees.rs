//! # Book 72: 1 Maccabees (16 Chapters)
//!
//! - **Ch. 1**: Antiochus IV Epiphanes profaning the Jerusalem sanctuary with the desolating
//!   sacrilege on 15 Chislev 145 SE, transitioning the Temple into `TempleState<Profaned>`.
//! - **Ch. 2**: Mattathias's zeal at Modein, covenant fidelity, and the Sabbath self-defense ruling.
//! - **Ch. 3–4**: Judas Maccabeus ("The Hammer") defeating larger Seleucid armies by strength
//!   from Heaven, followed by the Ch. 4 Cleansing and Rededication of the Temple
//!   (`TempleState<Profaned> -> cleanse_altar() -> TempleState<Rededicated>`) and the 8-day
//!   Feast of Dedication ([`HANUKKAH_DAYS`]).
//! - **Ch. 5–16**: Rescue campaigns, Judas's heroic stand at Elasa, Jonathan's diplomacy, and
//!   Simon capturing the Akra citadel to lift the yoke of the Gentiles and secure Hasmonean independence.

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 72;
pub const NAME: &str = "1 Maccabees";
pub const CHAPTERS: u16 = 16;
pub const PATTERN: &str = "TempleState<Profaned> -> Rededicated typestate & 8-day Hanukkah / Modein covenant stand / Heavenly-strength guerrilla victories / Hasmonean independence";

/// 1 Maccabees 4:56 — Eight days of joyful Temple Rededication (Hanukkah) from 25 Chislev.
pub const HANUKKAH_DAYS: u8 = 8;

/// 1 Maccabees 1:54 — Profanation date (15 Chislev, 145 Seleucid Era = 167 BC).
pub const PROFANATION_DATE: &str = "15 Chislev, 145 SE";
/// 1 Maccabees 4:52 — Rededication date (25 Chislev, 148 Seleucid Era = 164 BC).
pub const REDEDICATION_DATE: &str = "25 Chislev, 148 SE";
/// 1 Maccabees 13:41 — Year the yoke of the Gentiles was lifted from Israel (170 SE = 142 BC).
pub const INDEPENDENCE_YEAR_SE: u16 = 170;

// --- Chapter 1 & Chapter 4: Temple Profanation & Rededication Typestate ---

/// Typestate marker: Temple altar defiled by Antiochus IV Epiphanes (1 Maccabees 1:54).
#[derive(Debug)]
pub struct Profaned;

/// Typestate marker: Temple cleansed with new unhewn altar stones and holy vessels (1 Maccabees 4:47–54).
#[derive(Debug)]
pub struct Rededicated;

/// 1 Maccabees 4:52–59 — Annual 8-day Festival of Dedication (Hanukkah).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HanukkahFeast {
    pub days: u8,
    pub start_date: &'static str,
    pub lamps_kindled: bool,
    pub annual_ordinance: bool,
}

/// Sanctuary state machine enforcing 1 Maccabees 4:36–59 at compile time.
///
/// A [`Profaned`] sanctuary cannot call `celebrate_hanukkah()` until Judas Maccabeus
/// tears down the defiled altar and restores unhewn stones via [`TempleState::cleanse_altar`]:
///
/// ```compile_fail
/// use bible_deuterocanon::first_maccabees::{Profaned, TempleState};
///
/// let profaned: TempleState<Profaned> = TempleState::profaned();
/// let _feast = profaned.celebrate_hanukkah();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct TempleState<State> {
    pub profaner: &'static str,
    pub altar_unhewn_stones: bool,
    pub defiled_stones_stored_for_prophet: bool,
    pub date_marker: &'static str,
    _state: PhantomData<State>,
}

impl TempleState<Profaned> {
    /// 1 Maccabees 1:54 — Antiochus IV erects the desolating sacrilege upon the altar.
    pub const fn profaned() -> Self {
        Self {
            profaner: "Antiochus IV Epiphanes",
            altar_unhewn_stones: false,
            defiled_stones_stored_for_prophet: false,
            date_marker: PROFANATION_DATE,
            _state: PhantomData,
        }
    }

    /// 1 Maccabees 4:43–54 — Removes defiled stones until a prophet arises and builds a new unhewn altar.
    pub const fn cleanse_altar(self) -> TempleState<Rededicated> {
        TempleState {
            profaner: self.profaner,
            altar_unhewn_stones: true,
            defiled_stones_stored_for_prophet: true,
            date_marker: REDEDICATION_DATE,
            _state: PhantomData,
        }
    }
}

impl TempleState<Rededicated> {
    /// 1 Maccabees 4:56–59 — Celebrates the 8-day Feast of Dedication (Hanukkah).
    pub const fn celebrate_hanukkah(&self) -> HanukkahFeast {
        HanukkahFeast {
            days: HANUKKAH_DAYS,
            start_date: self.date_marker,
            lamps_kindled: self.altar_unhewn_stones,
            annual_ordinance: true,
        }
    }
}

// --- Chapter 2: Mattathias at Modein & Sabbath Self-Defense ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoyalDemand {
    PaganSacrifice,
    BurnTorahScrolls,
    AbandonSabbath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeinResponse {
    WalkInCovenantOfFathers,
    Apostasy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MattathiasStand {
    pub town: &'static str,
    pub five_sons_count: u8,
    pub sabbath_self_defense_permitted: bool,
}

impl MattathiasStand {
    /// 1 Maccabees 2:1–28, 40–41 — Mattathias refuses Antiochus's officers and decrees Sabbath defense.
    pub const fn at_modein() -> Self {
        Self {
            town: "Modein",
            five_sons_count: 5,
            sabbath_self_defense_permitted: true,
        }
    }

    pub const fn answer_commissioner(&self, demand: RoyalDemand) -> ModeinResponse {
        match demand {
            RoyalDemand::PaganSacrifice
            | RoyalDemand::BurnTorahScrolls
            | RoyalDemand::AbandonSabbath => ModeinResponse::WalkInCovenantOfFathers,
        }
    }

    /// 1 Maccabees 2:40–41 — If attacked on the Sabbath, defend life lest Israel be destroyed from earth.
    pub const fn may_fight_on_sabbath(&self, under_direct_attack: bool) -> bool {
        under_direct_attack && self.sabbath_self_defense_permitted
    }
}

// --- Chapters 3–7: Judas Maccabeus ("The Hammer") Guerrilla Victories ---

/// 1 Maccabees 3:19 — "It is not on the size of the army that victory in battle depends, but strength comes from Heaven."
pub const STRENGTH_FROM_HEAVEN: &str =
    "Victory in battle does not depend on the size of the army, but strength comes from Heaven";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuerrillaEngagement {
    pub chapter: u8,
    pub battlefield: &'static str,
    pub enemy_commander: &'static str,
    pub judas_troops: u32,
    pub seleucid_troops: u32,
    pub relies_on_heaven: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleOutcome {
    JudasVictoryAgainstOdds { outnumbered_ratio: u32 },
    OverwhelmedWithoutHeaven,
}

impl GuerrillaEngagement {
    pub const fn resolve(&self) -> BattleOutcome {
        if self.relies_on_heaven && self.judas_troops > 0 {
            let ratio = self.seleucid_troops / self.judas_troops;
            BattleOutcome::JudasVictoryAgainstOdds {
                outnumbered_ratio: if ratio == 0 { 1 } else { ratio },
            }
        } else {
            BattleOutcome::OverwhelmedWithoutHeaven
        }
    }
}

/// Core guerrilla campaign of Judas Maccabeus (Chapters 3–4 & 7).
pub const JUDAS_CAMPAIGN: [GuerrillaEngagement; 5] = [
    GuerrillaEngagement {
        chapter: 3,
        battlefield: "Samaria Road",
        enemy_commander: "Apollonius",
        judas_troops: 1_000,
        seleucid_troops: 4_000,
        relies_on_heaven: true,
    },
    GuerrillaEngagement {
        chapter: 3,
        battlefield: "Ascent of Beth-horon",
        enemy_commander: "Seron",
        judas_troops: 1_500,
        seleucid_troops: 6_000,
        relies_on_heaven: true,
    },
    GuerrillaEngagement {
        chapter: 4,
        battlefield: "Emmaus",
        enemy_commander: "Gorgias",
        judas_troops: 3_000,
        seleucid_troops: 47_000,
        relies_on_heaven: true,
    },
    GuerrillaEngagement {
        chapter: 4,
        battlefield: "Beth-zur",
        enemy_commander: "Lysias",
        judas_troops: 10_000,
        seleucid_troops: 65_000,
        relies_on_heaven: true,
    },
    GuerrillaEngagement {
        chapter: 7,
        battlefield: "Adasa",
        enemy_commander: "Nicanor",
        judas_troops: 3_000,
        seleucid_troops: 35_000,
        relies_on_heaven: true,
    },
];

// --- Chapters 9–16: Jonathan & Simon Securing Hasmonean Independence ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HasmoneanEra {
    MattathiasZeal,
    JudasTheHammer,
    JonathanHighPriest,
    SimonEthnarchAndIndependence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HasmoneanCommonwealth {
    pub era: HasmoneanEra,
    pub akra_citadel_cleansed: bool,
    pub gentile_yoke_lifted: bool,
    pub roman_alliance_renewed: bool,
    pub year_se: u16,
}

impl HasmoneanCommonwealth {
    /// 1 Maccabees 9:28–12:53 — Jonathan assumes command after Elasa, secures the high priesthood,
    /// and renews diplomacy with Rome and Sparta.
    pub const fn under_jonathan() -> Self {
        Self {
            era: HasmoneanEra::JonathanHighPriest,
            akra_citadel_cleansed: false,
            gentile_yoke_lifted: false,
            roman_alliance_renewed: true,
            year_se: 160,
        }
    }

    /// 1 Maccabees 13:41–14:49 — Simon captures the Akra, removes Seleucid taxation, and establishes
    /// sovereign Hasmonean peace ("every man sat under his vine and fig tree").
    pub const fn secure_independence_under_simon(self) -> Self {
        Self {
            era: HasmoneanEra::SimonEthnarchAndIndependence,
            akra_citadel_cleansed: true,
            gentile_yoke_lifted: true,
            roman_alliance_renewed: self.roman_alliance_renewed,
            year_se: INDEPENDENCE_YEAR_SE,
        }
    }

    pub const fn is_sovereign(&self) -> bool {
        matches!(self.era, HasmoneanEra::SimonEthnarchAndIndependence)
            && self.akra_citadel_cleansed
            && self.gentile_yoke_lifted
            && self.year_se >= INDEPENDENCE_YEAR_SE
    }
}

pub fn execute() -> BookWitness {
    let profaned = TempleState::profaned();
    let rededicated = profaned.cleanse_altar();
    let feast = rededicated.celebrate_hanukkah();
    let temple_ok = rededicated.altar_unhewn_stones
        && rededicated.defiled_stones_stored_for_prophet
        && feast.days == HANUKKAH_DAYS
        && feast.days == 8
        && feast.lamps_kindled
        && feast.annual_ordinance
        && feast.start_date == REDEDICATION_DATE;

    let modein = MattathiasStand::at_modein();
    let modein_ok = modein.five_sons_count == 5
        && modein.answer_commissioner(RoyalDemand::PaganSacrifice)
            == ModeinResponse::WalkInCovenantOfFathers
        && modein.may_fight_on_sabbath(true)
        && !modein.may_fight_on_sabbath(false);

    let campaign_ok = JUDAS_CAMPAIGN.iter().all(|battle| {
        matches!(
            battle.resolve(),
            BattleOutcome::JudasVictoryAgainstOdds { outnumbered_ratio } if outnumbered_ratio >= 4
        )
    }) && STRENGTH_FROM_HEAVEN.contains("Heaven");

    let jonathan = HasmoneanCommonwealth::under_jonathan();
    let simon = jonathan.secure_independence_under_simon();
    let hasmonean_ok = !jonathan.is_sovereign()
        && jonathan.roman_alliance_renewed
        && simon.is_sovereign()
        && simon.year_se == 170;

    let passed = temple_ok && modein_ok && campaign_ok && hasmonean_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_maccabees_witness_and_hanukkah_rededication() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 72);
        amen!(witness.name, "1 Maccabees");
        amen!(witness.chapters_modeled, 16);
        amen!(HANUKKAH_DAYS, 8);

        let profaned = TempleState::profaned();
        amen!(profaned.date_marker, PROFANATION_DATE);
        amen!(!profaned.altar_unhewn_stones);

        let cleansed = profaned.cleanse_altar();
        amen!(cleansed.altar_unhewn_stones);
        amen!(cleansed.defiled_stones_stored_for_prophet);

        let hanukkah = cleansed.celebrate_hanukkah();
        amen!(hanukkah.days, HANUKKAH_DAYS);
        amen!(hanukkah.lamps_kindled);
        amen!(hanukkah.annual_ordinance);
    }

    #[test]
    fn modein_guerrilla_battles_and_hasmonean_independence() {
        let modein = MattathiasStand::at_modein();
        for demand in [
            RoyalDemand::PaganSacrifice,
            RoyalDemand::BurnTorahScrolls,
            RoyalDemand::AbandonSabbath,
        ] {
            let response = modein.answer_commissioner(demand);
            amen!(response, ModeinResponse::WalkInCovenantOfFathers);
            amen!(response != ModeinResponse::Apostasy);
        }
        amen!(modein.may_fight_on_sabbath(true));
        amen!(!modein.may_fight_on_sabbath(false));

        let faithless = GuerrillaEngagement {
            chapter: 5,
            battlefield: "Jamnia",
            enemy_commander: "Gorgias",
            judas_troops: 2_000,
            seleucid_troops: 4_000,
            relies_on_heaven: false,
        };
        amen!(faithless.resolve(), BattleOutcome::OverwhelmedWithoutHeaven);

        let emmaus = JUDAS_CAMPAIGN[2];
        amen!(
            emmaus.resolve(),
            BattleOutcome::JudasVictoryAgainstOdds {
                outnumbered_ratio: 15
            }
        );

        let jonathan = HasmoneanCommonwealth::under_jonathan();
        amen!(!jonathan.is_sovereign());
        amen!(
            [
                HasmoneanEra::MattathiasZeal,
                HasmoneanEra::JudasTheHammer,
                jonathan.era,
            ]
            .len(),
            3
        );
        let simon = jonathan.secure_independence_under_simon();
        amen!(simon.is_sovereign());
        amen!(simon.akra_citadel_cleansed);
        amen!(simon.gentile_yoke_lifted);
    }
}
