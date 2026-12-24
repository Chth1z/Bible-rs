//! # Book 12: 2 Kings (25 Chapters)
//!
//! From Elijah's fiery translation without seeing death to the fall of Samaria and Jerusalem,
//! ending with Jehoiachin's elevation in Babylon as a spark of Davidic hope:
//! - **Ch 2**: Elijah translated in whirlwind chariot (`ManuallyDrop<Human>`) & Elisha's `2x` mantle.
//! - **Ch 4–5**: Widow's multiplying oil jar (`Iterator`) & Naaman healed on exact 7th Jordan dip (`Result`).
//! - **Ch 6**: Elisha's servant's eyes opened at Dothan ("they that be with us are more than they that be with them").
//! - **Ch 17, 19, 22–23, 25**: Fall of Israel to Assyria (722 BC), Hezekiah's deliverance from
//!   Sennacherib, Josiah's reform, and Fall of Jerusalem to Babylon (586 BC).

use alloc::vec::Vec;
use bible_core::{BookWitness, Human};
use core::cmp::Ordering;
use core::mem::ManuallyDrop;

pub const BOOK_ID: u8 = 12;
pub const NAME: &str = "2 Kings";
pub const CHAPTERS: u16 = 25;
pub const PATTERN: &str = "ManuallyDrop<Human> Elijah translation / Elisha 2x mantle / Naaman 7 Jordan dips / Exile chronicles";

// Chapter 2: Elijah Translated (`ManuallyDrop<Human>`) & Elisha's 2x Mantle

/// Canonical baseline of Elijah's miracles; Elisha inherits a double portion (2 × 8 = 16).
pub const ELIJAH_MIRACLES: u8 = 8;

/// 2 Kings 2:11 — Wrapping [`Human`] in [`ManuallyDrop`] guarantees `needs_drop::<TranslatedProphet>() == false`,
/// statically proving mortal `Human::drop` ("unto dust shalt thou return") never executes for Elijah.
#[derive(Debug)]
pub struct TranslatedProphet {
    prophet: ManuallyDrop<Human>,
    pub chariot: &'static str,
}

impl TranslatedProphet {
    pub fn name(&self) -> &'static str {
        self.prophet.name
    }

    pub fn was_mortal(&self) -> bool {
        self.prophet.mortal
    }

    pub fn into_manually_drop(self) -> ManuallyDrop<Human> {
        self.prophet
    }
}

pub fn translate_in_whirlwind(elijah: Human) -> TranslatedProphet {
    TranslatedProphet {
        prophet: ManuallyDrop::new(elijah),
        chariot: "Chariot of fire and horses of fire by a whirlwind",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElishaMantle {
    pub bearer: &'static str,
    pub miracle_portion: u8,
    pub jordan_parted: bool,
}

/// 2 Kings 2:9–14 — Double portion (`2x`) granted on condition that Elisha beholds Elijah taken up.
pub fn inherit_double_portion(
    elijah_miracles: u8,
    beheld_ascension: bool,
) -> Result<ElishaMantle, &'static str> {
    if !beheld_ascension {
        return Err("Condition unmet: Elisha had to behold Elijah taken from him (2 Kings 2:10)");
    }
    Ok(ElishaMantle {
        bearer: "Elisha",
        miracle_portion: elijah_miracles.saturating_mul(2),
        jordan_parted: true,
    })
}

// Chapters 4–5: Widow's Multiplying Oil Jar & Naaman's Exact 7th Jordan Dip

/// 2 Kings 4:1–6 — Multiplies oil for every borrowed empty vessel and stops only when none remain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidowOilJar {
    empty_vessels_remaining: usize,
}

impl WidowOilJar {
    pub const fn with_borrowed_vessels(empty_vessels_remaining: usize) -> Self {
        Self {
            empty_vessels_remaining,
        }
    }
}

impl Iterator for WidowOilJar {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        if self.empty_vessels_remaining == 0 {
            None
        } else {
            self.empty_vessels_remaining -= 1;
            Some("Vessel filled with oil")
        }
    }
}

pub fn pour_widows_oil(borrowed_empty_vessels: usize) -> Vec<&'static str> {
    WidowOilJar::with_borrowed_vessels(borrowed_empty_vessels).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum River {
    Abana,
    Pharpar,
    Jordan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NaamanError {
    WrongRiver(&'static str),
    IncompleteObedience { dips_completed: u8, required: u8 },
    BeyondCommand { dips_completed: u8, required: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleansedNaaman {
    pub dips_completed: u8,
    pub flesh_like_little_child: bool,
    pub confession: &'static str,
}

/// 2 Kings 5:10–15 — Leprosy is cleansed exclusively on the exact 7th dip in the Jordan.
pub fn wash_in_river(river: River, dips: u8) -> Result<CleansedNaaman, NaamanError> {
    match river {
        River::Abana | River::Pharpar => Err(NaamanError::WrongRiver(
            "Waters of Damascus cannot heal; obey the prophet's word in Jordan",
        )),
        River::Jordan => match dips.cmp(&7) {
            Ordering::Less => Err(NaamanError::IncompleteObedience {
                dips_completed: dips,
                required: 7,
            }),
            Ordering::Greater => Err(NaamanError::BeyondCommand {
                dips_completed: dips,
                required: 7,
            }),
            Ordering::Equal => Ok(CleansedNaaman {
                dips_completed: 7,
                flesh_like_little_child: true,
                confession: "Behold, now I know that there is no God in all the earth, but in Israel",
            }),
        },
    }
}

// Chapter 6: Elisha's Servant's Eyes Opened at Dothan

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DothanSiege {
    pub syrian_host: usize,
    pub angelic_chariots_of_fire: usize,
    eyes_opened: bool,
}

impl DothanSiege {
    pub const fn surrounded(syrian_host: usize, angelic_chariots_of_fire: usize) -> Self {
        Self {
            syrian_host,
            angelic_chariots_of_fire,
            eyes_opened: false,
        }
    }

    pub const fn visible_allies(&self) -> usize {
        if self.eyes_opened {
            self.angelic_chariots_of_fire + 2
        } else {
            2
        }
    }

    pub const fn allies_outnumber_enemies(&self) -> bool {
        self.visible_allies() > self.syrian_host
    }

    pub fn open_servants_eyes(&mut self) -> &'static str {
        self.eyes_opened = true;
        "Fear not: for they that be with us are more than they that be with them"
    }
}

// Chapters 17, 19, 22–23, 25: Assyria (722 BC), Hezekiah, Josiah, & Babylon (586 BC)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExileChronicle {
    pub kingdom: &'static str,
    pub empire: &'static str,
    pub year_bc: u16,
    pub covenant_forsaken: bool,
}

/// 2 Kings 17:6–7 — Fall of the Northern Kingdom (Samaria) to Assyria in 722 BC.
pub const FALL_OF_ISRAEL_ASSYRIA: ExileChronicle = ExileChronicle {
    kingdom: "Northern Kingdom (Israel)",
    empire: "Assyria (Shalmaneser)",
    year_bc: 722,
    covenant_forsaken: true,
};

/// 2 Kings 25:8–11 — Fall of Jerusalem and the First Temple to Babylon in 586 BC.
pub const FALL_OF_JUDAH_BABYLON: ExileChronicle = ExileChronicle {
    kingdom: "Southern Kingdom (Judah)",
    empire: "Babylon (Nebuchadnezzar)",
    year_bc: 586,
    covenant_forsaken: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SennacheribDeliverance {
    pub assyrians_smitten: u32,
    pub arrows_shot_into_city: u32,
    pub defended_for_davids_sake: bool,
}

/// 2 Kings 19:14–35 — Hezekiah spreads Sennacherib's letter before the LORD; 185,000 Assyrians fall.
pub const fn hezekiah_prayer_deliverance(
    spread_letter_before_lord: bool,
) -> SennacheribDeliverance {
    if spread_letter_before_lord {
        SennacheribDeliverance {
            assyrians_smitten: 185_000,
            arrows_shot_into_city: 0,
            defended_for_davids_sake: true,
        }
    } else {
        SennacheribDeliverance {
            assyrians_smitten: 0,
            arrows_shot_into_city: 1_000,
            defended_for_davids_sake: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JosiahReform {
    pub book_of_law_rediscovered: bool,
    pub idols_and_high_places_removed: bool,
    pub passover_restored: bool,
    pub judgment_deferred_in_his_days: bool,
}

/// 2 Kings 22–23 — Book of the Law rediscovered; idolatry purged and Passover restored.
pub const fn josiah_covenant_reform(humbled_at_scroll: bool) -> JosiahReform {
    JosiahReform {
        book_of_law_rediscovered: humbled_at_scroll,
        idols_and_high_places_removed: humbled_at_scroll,
        passover_restored: humbled_at_scroll,
        judgment_deferred_in_his_days: humbled_at_scroll,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BabylonianExile {
    pub chronicle: ExileChronicle,
    pub temple_burned: bool,
    pub jehoiachin_elevated_in_babylon: bool,
}

/// 2 Kings 25:9, 27–30 — Jerusalem falls in 586 BC, yet King Jehoiachin is lifted from prison.
pub const fn close_with_babylonian_exile() -> BabylonianExile {
    BabylonianExile {
        chronicle: FALL_OF_JUDAH_BABYLON,
        temple_burned: true,
        jehoiachin_elevated_in_babylon: true,
    }
}

pub fn execute() -> BookWitness {
    let mut elijah = Human::from_dust("Elijah");
    elijah.mortal = true;
    let translated = translate_in_whirlwind(elijah);
    let human_normally_drops = core::mem::needs_drop::<Human>();
    let translated_skips_drop = !core::mem::needs_drop::<TranslatedProphet>();
    let elijah_ok = translated.name() == "Elijah" && translated.was_mortal();
    let _kept_alive = translated.into_manually_drop();

    let mantle_ok = inherit_double_portion(ELIJAH_MIRACLES, true)
        .is_ok_and(|m| m.miracle_portion == ELIJAH_MIRACLES * 2 && m.jordan_parted);

    let filled_jars = pour_widows_oil(12);
    let naaman_ok = wash_in_river(River::Jordan, 7)
        .is_ok_and(|n| n.flesh_like_little_child && n.dips_completed == 7);

    let mut dothan = DothanSiege::surrounded(10_000, 100_000);
    let outnumbered_before = !dothan.allies_outnumber_enemies();
    let promise = dothan.open_servants_eyes();
    let outnumbers_after = dothan.allies_outnumber_enemies();

    let hezekiah = hezekiah_prayer_deliverance(true);
    let josiah = josiah_covenant_reform(true);
    let exile = close_with_babylonian_exile();

    let passed = human_normally_drops
        && translated_skips_drop
        && elijah_ok
        && mantle_ok
        && filled_jars.len() == 12
        && naaman_ok
        && outnumbered_before
        && promise.contains("more than they that be with them")
        && outnumbers_after
        && FALL_OF_ISRAEL_ASSYRIA.year_bc == 722
        && hezekiah.assyrians_smitten == 185_000
        && hezekiah.arrows_shot_into_city == 0
        && josiah.passover_restored
        && exile.chronicle.year_bc == 586
        && exile.temple_burned
        && exile.jehoiachin_elevated_in_babylon;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn execute_verifies_second_kings() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(witness.name, NAME);
    }

    #[test]
    fn elijah_manually_drop_and_elisha_double_portion() {
        let human_drops = core::mem::needs_drop::<Human>();
        let translated_drops = core::mem::needs_drop::<TranslatedProphet>();
        amen!(human_drops);
        amen!(!translated_drops);

        let mut elijah = Human::from_dust("Elijah");
        elijah.mortal = true;
        let ascended = translate_in_whirlwind(elijah);
        amen!(ascended.name(), "Elijah");
        amen!(inherit_double_portion(ELIJAH_MIRACLES, false).is_err());
        amen!(
            inherit_double_portion(ELIJAH_MIRACLES, true)
                .unwrap()
                .miracle_portion,
            16
        );
    }

    #[test]
    fn widow_oil_and_naaman_seven_dips() {
        amen!(pour_widows_oil(0).is_empty());
        amen!(pour_widows_oil(24).len(), 24);
        amen!(matches!(
            wash_in_river(River::Abana, 7),
            Err(NaamanError::WrongRiver(_))
        ));
        amen!(matches!(
            wash_in_river(River::Pharpar, 7),
            Err(NaamanError::WrongRiver(_))
        ));
        for dips in 0..7 {
            amen!(matches!(
                wash_in_river(River::Jordan, dips),
                Err(NaamanError::IncompleteObedience { .. })
            ));
        }
        amen!(matches!(
            wash_in_river(River::Jordan, 8),
            Err(NaamanError::BeyondCommand { .. })
        ));
        amen!(
            wash_in_river(River::Jordan, 7)
                .unwrap()
                .flesh_like_little_child
        );
    }

    #[test]
    fn dothan_eyes_and_exile_chronicles() {
        let mut siege = DothanSiege::surrounded(5_000, 50_000);
        amen!(siege.visible_allies(), 2);
        amen!(!siege.allies_outnumber_enemies());
        amen!(
            siege
                .open_servants_eyes()
                .contains("more than they that be with them")
        );
        amen!(siege.allies_outnumber_enemies());

        let exile = close_with_babylonian_exile();
        amen!(exile.chronicle.year_bc, 586);
        amen!(
            FALL_OF_ISRAEL_ASSYRIA.year_bc - exile.chronicle.year_bc,
            136
        );
        amen!(!hezekiah_prayer_deliverance(false).defended_for_davids_sake);
        amen!(!josiah_covenant_reform(false).passover_restored);
    }
}
