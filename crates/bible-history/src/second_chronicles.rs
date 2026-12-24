//! # Book 14: 2 Chronicles (`Divrei HaYamim II`, 36 Chapters)
//!
//! Solomon's Temple glory and the Ch 7:14 conditional promise of healing (Ch 1-9);
//! Judah's kings audit highlighting the great reforming kings - Asa, Jehoshaphat's
//! choir-led battle, Hezekiah's Passover, and Josiah's rediscovery of the lost
//! Book of the Law in the Temple (Ch 10-35); the 70-year Babylonian Sabbath rest
//! for the land and Cyrus's Decree of Return closing the Hebrew Tanakh (Ch 36).

use alloc::vec::Vec;

use bible_core::{BookWitness, Fulfilled, Prophecy};

pub const BOOK_ID: u8 = 14;
pub const NAME: &str = "2 Chronicles";
pub const CHAPTERS: u16 = 36;
pub const PATTERN: &str = "2 Chr 7:14 conditional promise / Judah kings audit / Jehoshaphat choir vanguard / Josiah Option::take Scroll / 70-year Sabbath & Cyrus Decree";

/// 2 Chronicles 7:14 - Four-fold conditional promise of national healing.
pub const SEVEN_FOURTEEN_PROMISE: &str = "If my people, which are called by my name, shall humble themselves, and pray, and seek my face, and turn from their wicked ways; then will I hear from heaven, and will forgive their sin, and will heal their land";

/// 2 Chronicles 36:23 - The climactic final summons of the Hebrew Tanakh.
pub const TANAKH_CLOSING_DECREE: &str =
    "Who is there among you of all his people? The LORD his God be with him, and let him go up";

/// 2 Chronicles 36:21 - 490 neglected years yield 70 Sabbath rest years for the land.
pub const NEGLECTED_SABBATH_SPAN_YEARS: u16 = 490;
pub const BABYLONIAN_SABBATH_REST_YEARS: u16 = 70;

// --- Ch 1-9: Solomon's Wisdom, Temple Glory, & Ch 7:14 Conditional Promise ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GibeonRequest {
    RichesAndWealth,
    LongLifeAndVictory,
    WisdomAndKnowledge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GibeonGrant {
    pub wisdom_granted: bool,
    pub unasked_riches_and_honor: bool,
}

/// 2 Chronicles 1:7-12 - Choosing wisdom to judge God's people brings both wisdom and unasked honor.
pub const fn answer_gibeon_prayer(request: GibeonRequest) -> GibeonGrant {
    match request {
        GibeonRequest::WisdomAndKnowledge => GibeonGrant {
            wisdom_granted: true,
            unasked_riches_and_honor: true,
        },
        GibeonRequest::RichesAndWealth | GibeonRequest::LongLifeAndVictory => GibeonGrant {
            wisdom_granted: false,
            unasked_riches_and_honor: false,
        },
    }
}

/// 2 Chronicles 5:13-14 & 7:1-3 - Fire descends from heaven and glory fills the Temple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleGloryEvent {
    pub unified_praise_as_one: bool,
    pub fire_consumed_sacrifice: bool,
    pub priests_could_not_stand: bool,
}

impl TempleGloryEvent {
    pub const DEDICATION: Self = Self {
        unified_praise_as_one: true,
        fire_consumed_sacrifice: true,
        priests_could_not_stand: true,
    };
}

/// 2 Chronicles 7:14 - All four conditions must be fulfilled for divine healing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SevenFourteenResponse {
    pub humbled_themselves: bool,
    pub prayed: bool,
    pub sought_my_face: bool,
    pub turned_from_wicked_ways: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandHealing {
    pub heard_from_heaven: bool,
    pub sin_forgiven: bool,
    pub land_healed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnmetRevivalCondition {
    UnbrokenPride,
    Prayerless,
    NotSeekingGod,
    UnrepentantWickedWays,
}

pub const fn evaluate_seven_fourteen(
    response: &SevenFourteenResponse,
) -> Result<LandHealing, UnmetRevivalCondition> {
    if !response.humbled_themselves {
        return Err(UnmetRevivalCondition::UnbrokenPride);
    }
    if !response.prayed {
        return Err(UnmetRevivalCondition::Prayerless);
    }
    if !response.sought_my_face {
        return Err(UnmetRevivalCondition::NotSeekingGod);
    }
    if !response.turned_from_wicked_ways {
        return Err(UnmetRevivalCondition::UnrepentantWickedWays);
    }
    Ok(LandHealing {
        heard_from_heaven: true,
        sin_forgiven: true,
        land_healed: true,
    })
}

// --- Ch 10-35: Judah's Kings Audit & the Great Reforming Monarchs ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonarchVerdict {
    FaithfulReformer,
    StartedWellLaterStumbled,
    RepentantInCaptivity,
    DidEvil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JudahMonarch {
    pub name: &'static str,
    pub chapter_start: u8,
    pub reign_years: u8,
    pub verdict: MonarchVerdict,
    pub hallmark: &'static str,
}

impl JudahMonarch {
    const fn record(
        name: &'static str,
        chapter_start: u8,
        reign_years: u8,
        verdict: MonarchVerdict,
        hallmark: &'static str,
    ) -> Self {
        Self {
            name,
            chapter_start,
            reign_years,
            verdict,
            hallmark,
        }
    }
}

/// Representative audit of Judah's Davidic line across 2 Chronicles 10-36.
pub const JUDAH_KINGS_AUDIT: [JudahMonarch; 10] = [
    JudahMonarch::record(
        "Rehoboam",
        10,
        17,
        MonarchVerdict::DidEvil,
        "Forsook elders; split kingdom",
    ),
    JudahMonarch::record(
        "Asa",
        14,
        41,
        MonarchVerdict::FaithfulReformer,
        "Removed high places; trusted LORD",
    ),
    JudahMonarch::record(
        "Jehoshaphat",
        17,
        25,
        MonarchVerdict::FaithfulReformer,
        "Choir-led victory at Berachah",
    ),
    JudahMonarch::record(
        "Joash",
        24,
        40,
        MonarchVerdict::StartedWellLaterStumbled,
        "Repaired Temple; stoned Zechariah",
    ),
    JudahMonarch::record(
        "Uzziah",
        26,
        52,
        MonarchVerdict::StartedWellLaterStumbled,
        "Intruded into incense altar",
    ),
    JudahMonarch::record(
        "Ahaz",
        28,
        16,
        MonarchVerdict::DidEvil,
        "Shut up the doors of the Temple",
    ),
    JudahMonarch::record(
        "Hezekiah",
        29,
        29,
        MonarchVerdict::FaithfulReformer,
        "Reopened doors; united Passover",
    ),
    JudahMonarch::record(
        "Manasseh",
        33,
        55,
        MonarchVerdict::RepentantInCaptivity,
        "Humbled himself in Babylon",
    ),
    JudahMonarch::record(
        "Josiah",
        34,
        31,
        MonarchVerdict::FaithfulReformer,
        "Rediscovered lost Book of the Law",
    ),
    JudahMonarch::record(
        "Zedekiah",
        36,
        11,
        MonarchVerdict::DidEvil,
        "Refused Jeremiah; Jerusalem fell",
    ),
];

pub fn reforming_kings() -> Vec<JudahMonarch> {
    JUDAH_KINGS_AUDIT
        .iter()
        .copied()
        .filter(|king| king.verdict == MonarchVerdict::FaithfulReformer)
        .collect()
}

/// 2 Chronicles 14:11 - Asa trusts the LORD against Zerah's million-strong host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsaBattleTest {
    pub judah_force: u32,
    pub zerah_ethiopian_host: u32,
    pub relied_on_lord: bool,
}

impl AsaBattleTest {
    pub const fn victory_granted(&self) -> bool {
        self.relied_on_lord && self.zerah_ethiopian_host > self.judah_force
    }
}

/// 2 Chronicles 20:15-26 - Jehoshaphat stations Levitical singers BEFORE the army.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleFormation {
    SingersBeforeArmy,
    SoldiersLeadingInFlesh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BerachahOutcome {
    pub battle_belonged_to_god: bool,
    pub divine_ambush_set: bool,
    pub judah_casualties: u32,
    pub days_gathering_spoil: u8,
}

pub const fn march_to_berachah(formation: BattleFormation) -> BerachahOutcome {
    match formation {
        BattleFormation::SingersBeforeArmy => BerachahOutcome {
            battle_belonged_to_god: true,
            divine_ambush_set: true,
            judah_casualties: 0,
            days_gathering_spoil: 3,
        },
        BattleFormation::SoldiersLeadingInFlesh => BerachahOutcome {
            battle_belonged_to_god: false,
            divine_ambush_set: false,
            judah_casualties: 1,
            days_gathering_spoil: 0,
        },
    }
}

/// 2 Chronicles 29-30 - Hezekiah reopens Temple doors, cleanses in 16 days, and invites all Israel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HezekiahPassover {
    pub temple_doors_reopened: bool,
    pub sanctification_days: u8,
    pub invited_northern_remnant: bool,
    pub prayed_for_pardon_of_prepared_hearts: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitedPassoverJoy {
    pub healed_people: bool,
    pub joy_since_solomon: bool,
}

impl HezekiahPassover {
    pub const fn celebrate(&self) -> Result<UnitedPassoverJoy, &'static str> {
        if !self.temple_doors_reopened {
            return Err("2 Chronicles 29:3 - First open and repair the doors of the Temple");
        }
        if self.sanctification_days < 16 {
            return Err("2 Chronicles 29:17 - Sixteen days required to sanctify the house");
        }
        if !self.invited_northern_remnant || !self.prayed_for_pardon_of_prepared_hearts {
            return Err("2 Chronicles 30:18-20 - Heart-prepared remnant must be welcomed");
        }
        Ok(UnitedPassoverJoy {
            healed_people: true,
            joy_since_solomon: true,
        })
    }
}

/// 2 Chronicles 34:14-33 - Hilkiah rediscovers the lost Book of the Law during Temple repairs.
#[derive(Debug, PartialEq, Eq)]
pub struct BookOfTheLaw {
    pub given_by: &'static str,
    pub discovered_by: &'static str,
    pub read_to_king_by: &'static str,
    pub chapter: u8,
}

#[derive(Debug)]
pub struct TempleTreasuryVault {
    hidden_scroll: Option<BookOfTheLaw>,
}

impl TempleTreasuryVault {
    pub const fn sealed_under_apostasy() -> Self {
        Self {
            hidden_scroll: Some(BookOfTheLaw {
                given_by: "Moses",
                discovered_by: "Hilkiah the priest",
                read_to_king_by: "Shaphan the scribe",
                chapter: 34,
            }),
        }
    }

    /// Extracts the unique lost scroll via `Option::take()` during Josiah's 18th-year repairs.
    pub fn repair_and_rediscover(&mut self) -> Option<BookOfTheLaw> {
        self.hidden_scroll.take()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JosiahReformation {
    pub rent_clothes_in_humility: bool,
    pub huldah_oracle_heeded: bool,
    pub covenant_renewed_publicly: bool,
    pub unmatched_passover_kept: bool,
}

/// Consumes the rediscovered scroll by value to launch Judah's deepest covenant revival.
pub const fn enact_josiah_reformation(scroll: BookOfTheLaw) -> JosiahReformation {
    let valid = scroll.chapter == 34;
    JosiahReformation {
        rent_clothes_in_humility: valid,
        huldah_oracle_heeded: valid,
        covenant_renewed_publicly: valid,
        unmatched_passover_kept: valid,
    }
}

// --- Ch 36: 70-Year Land Sabbath Rest & Cyrus's Decree Closing the Hebrew Tanakh ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JeremiahSeventyYears;

pub const fn issue_jeremiah_exile_oracle() -> Prophecy<JeremiahSeventyYears> {
    Prophecy::issue(
        "Jeremiah 25:11 / 2 Chronicles 36:21",
        "Until the land had enjoyed her sabbaths: to fulfil threescore and ten years",
    )
}

pub const fn compute_land_sabbath_years(neglected_years: u16) -> u16 {
    neglected_years / 7
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CyrusRestorationDecree {
    pub persian_regnal_year: u8,
    pub proclamation: &'static str,
    pub closes_hebrew_tanakh: bool,
}

impl CyrusRestorationDecree {
    pub const fn proclaim(
        prophecy: Prophecy<JeremiahSeventyYears>,
        land_sabbath_years_completed: u16,
    ) -> Result<(Self, Fulfilled<JeremiahSeventyYears>), &'static str> {
        if land_sabbath_years_completed < BABYLONIAN_SABBATH_REST_YEARS {
            return Err("2 Chronicles 36:21 - The land has not yet fulfilled 70 sabbath years");
        }
        let fulfilled = prophecy.fulfill("2 Chronicles 36:22-23");
        let decree = Self {
            persian_regnal_year: 1,
            proclamation: TANAKH_CLOSING_DECREE,
            closes_hebrew_tanakh: true,
        };
        Ok((decree, fulfilled))
    }
}

pub fn execute() -> BookWitness {
    let gibeon = answer_gibeon_prayer(GibeonRequest::WisdomAndKnowledge);
    let glory = TempleGloryEvent::DEDICATION;
    let revival_ok = evaluate_seven_fourteen(&SevenFourteenResponse {
        humbled_themselves: true,
        prayed: true,
        sought_my_face: true,
        turned_from_wicked_ways: true,
    })
    .is_ok_and(|h| h.heard_from_heaven && h.sin_forgiven && h.land_healed);
    let solomon_ok = gibeon.wisdom_granted
        && gibeon.unasked_riches_and_honor
        && glory.fire_consumed_sacrifice
        && glory.priests_could_not_stand
        && revival_ok
        && SEVEN_FOURTEEN_PROMISE.contains("heal their land");

    let asa = AsaBattleTest {
        judah_force: 580_000,
        zerah_ethiopian_host: 1_000_000,
        relied_on_lord: true,
    };
    let berachah = march_to_berachah(BattleFormation::SingersBeforeArmy);
    let passover_ok = HezekiahPassover {
        temple_doors_reopened: true,
        sanctification_days: 16,
        invited_northern_remnant: true,
        prayed_for_pardon_of_prepared_hearts: true,
    }
    .celebrate()
    .is_ok();

    let mut vault = TempleTreasuryVault::sealed_under_apostasy();
    let scroll = vault.repair_and_rediscover();
    let second_search_empty = vault.repair_and_rediscover().is_none();
    let josiah_ok = scroll.is_some_and(|found| {
        let reform = enact_josiah_reformation(found);
        second_search_empty
            && reform.rent_clothes_in_humility
            && reform.covenant_renewed_publicly
            && reform.unmatched_passover_kept
    });

    let kings_ok = reforming_kings().len() == 4
        && asa.victory_granted()
        && berachah.divine_ambush_set
        && berachah.judah_casualties == 0
        && berachah.days_gathering_spoil == 3
        && passover_ok
        && josiah_ok;

    let rest_years = compute_land_sabbath_years(NEGLECTED_SABBATH_SPAN_YEARS);
    let ch36_ok = CyrusRestorationDecree::proclaim(issue_jeremiah_exile_oracle(), rest_years)
        .is_ok_and(|(decree, fulfilled)| {
            rest_years == 70
                && decree.closes_hebrew_tanakh
                && decree.proclamation.contains("let him go up")
                && fulfilled.fulfilled_at == "2 Chronicles 36:22-23"
        });

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        solomon_ok && kings_ok && ch36_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_chronicles_witness_and_reforming_kings() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        let names: Vec<&'static str> = reforming_kings().iter().map(|k| k.name).collect();
        amen!(
            names.as_slice(),
            ["Asa", "Jehoshaphat", "Hezekiah", "Josiah"].as_slice()
        );
    }

    #[test]
    fn seven_fourteen_josiah_scroll_and_cyrus_edge_cases() {
        let proud = SevenFourteenResponse {
            humbled_themselves: false,
            prayed: true,
            sought_my_face: true,
            turned_from_wicked_ways: true,
        };
        amen!(
            evaluate_seven_fourteen(&proud),
            Err(UnmetRevivalCondition::UnbrokenPride)
        );
        let unrepentant = SevenFourteenResponse {
            turned_from_wicked_ways: false,
            humbled_themselves: true,
            ..proud
        };
        amen!(
            evaluate_seven_fourteen(&unrepentant),
            Err(UnmetRevivalCondition::UnrepentantWickedWays)
        );
        amen!(!march_to_berachah(BattleFormation::SoldiersLeadingInFlesh).divine_ambush_set);

        let closed_temple = HezekiahPassover {
            temple_doors_reopened: false,
            sanctification_days: 16,
            invited_northern_remnant: true,
            prayed_for_pardon_of_prepared_hearts: true,
        };
        amen!(closed_temple.celebrate().is_err());

        let mut vault = TempleTreasuryVault::sealed_under_apostasy();
        amen!(vault.repair_and_rediscover().is_some());
        amen!(vault.repair_and_rediscover().is_none());

        amen!(CyrusRestorationDecree::proclaim(issue_jeremiah_exile_oracle(), 69).is_err());
        amen!(compute_land_sabbath_years(490), 70);
    }
}
