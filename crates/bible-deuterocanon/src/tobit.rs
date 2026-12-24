//! # Book 67: Tobit (14 Chapters)
//!
//! - **Ch. 1–2**: Tobit's righteous burial of slain exiles in Nineveh ([`ExileBurialLedger`])
//!   and sparrow-induced blindness ([`TobitVision`], [`TobitEyes`]) incurable by physicians.
//! - **Ch. 3–4**: Simultaneous prayers of Tobit and Sarah; Sarah's sevenfold tragedy under
//!   [`Asmodeus`]; Tobit's Golden Rule ([`GOLDEN_RULE`], Tob 4:15) and Rages silver bond.
//! - **Ch. 5–6**: Archangel Raphael traveling incognito as Azarias ([`ArchangelGuide`]);
//!   catching [`TigrisFish`] and harvesting non-`Copy` [`FishHeart`], [`FishLiver`], [`FishGall`].
//! - **Ch. 7–11**: Exorcism alchemy (`bind_asmodeus`), Gabael's 10 talents, and sight
//!   restored (`heal_with_fish_gall(&mut TobitVision)` + `Blind -> SightRestored` typestate).
//! - **Ch. 12–14**: Raphael revealed as one of seven angels, almsgiving above gold,
//!   Tobit's Hymn of Praise ([`TobitHymn`]), and final warning before Nineveh's fall.

use alloc::vec::Vec;
use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 67;
pub const NAME: &str = "Tobit";
pub const CHAPTERS: u16 = 14;
pub const PATTERN: &str = "Exilic burial & blindness / Asmodeus binding / Raphael incognito typestate / Tigris fish-gall Blind->SightRestored / Golden Rule";

/// Tobit 4:15 — Tobit's Golden Rule delivered to his son Tobias.
pub const GOLDEN_RULE: &str = "What you hate, do not do to anyone";
pub const SEVEN_ARCHANGELS: u8 = 7;
pub const SEVEN_SLAIN_HUSBANDS: u8 = 7;
pub const SILVER_TALENTS_AT_RAGES: u16 = 10;

/// Tobit 13:16–17 — Precious stones of the rebuilt Jerusalem in Tobit's canticle.
pub const NEW_JERUSALEM_GEMS: [&str; 6] = [
    "Sapphire",
    "Emerald",
    "Precious stone",
    "Pure gold",
    "Beryl",
    "Ruby",
];

// --- Chapters 1–2: Righteous Burial of Exiles & Tobit's Blindness ---

#[derive(Debug, PartialEq, Eq)]
pub struct ExileBurialLedger {
    buried_exiles: Vec<&'static str>,
    refused_gentile_bread: bool,
    alms_given: u32,
}
impl ExileBurialLedger {
    pub fn in_nineveh() -> Self {
        Self {
            buried_exiles: Vec::new(),
            refused_gentile_bread: true,
            alms_given: 0,
        }
    }
    pub fn bury_slain_exile(&mut self, exile: &'static str) {
        self.buried_exiles.push(exile);
    }
    pub fn give_alms(&mut self, drachmas: u32) {
        self.alms_given = self.alms_given.saturating_add(drachmas);
    }
    pub fn buried_count(&self) -> usize {
        self.buried_exiles.len()
    }
    pub fn is_faithful_in_exile(&self) -> bool {
        self.refused_gentile_bread && !self.buried_exiles.is_empty() && self.alms_given > 0
    }
}

/// Typestate markers for Tobit's eyesight (`Blind -> SightRestored`, Tobit 2:10 -> 11:13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blind;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SightRestored;

#[derive(Debug, PartialEq, Eq)]
pub struct TobitEyes<State> {
    pub holder: &'static str,
    white_films: bool,
    _state: PhantomData<State>,
}
impl TobitEyes<Blind> {
    pub const fn struck_under_courtyard_wall(holder: &'static str) -> Self {
        Self {
            holder,
            white_films: true,
            _state: PhantomData,
        }
    }
    pub const fn has_white_films(&self) -> bool {
        self.white_films
    }
    /// Tobit 11:11–13 — Consumes [`FishGall`] to transition `Blind -> SightRestored`.
    pub fn anoint_with_gall(self, gall: FishGall) -> TobitEyes<SightRestored> {
        let _ = gall;
        TobitEyes {
            holder: self.holder,
            white_films: false,
            _state: PhantomData,
        }
    }
}
impl TobitEyes<SightRestored> {
    pub const fn sees_son_and_bride(&self) -> bool {
        !self.white_films
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionState {
    Sighted,
    Blind { white_films: bool },
    SightRestored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TobitVision {
    pub holder: &'static str,
    pub state: VisionState,
    pub failed_physicians: u8,
}
impl TobitVision {
    pub const fn sighted(holder: &'static str) -> Self {
        Self {
            holder,
            state: VisionState::Sighted,
            failed_physicians: 0,
        }
    }
    pub fn suffer_sparrow_blindness(&mut self) {
        self.state = VisionState::Blind { white_films: true };
    }
    pub fn consult_physicians(&mut self, count: u8) {
        self.failed_physicians = self.failed_physicians.saturating_add(count);
    }
    pub const fn is_blind(&self) -> bool {
        matches!(self.state, VisionState::Blind { .. })
    }
    pub const fn is_restored(&self) -> bool {
        matches!(self.state, VisionState::SightRestored)
    }
}

// --- Chapters 3–4: Simultaneous Prayers, Sarah's Tragedy, & Golden Rule ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimultaneousPrayers {
    pub tobit_in_nineveh: bool,
    pub sarah_in_ecbatana: bool,
}
impl SimultaneousPrayers {
    pub const fn heard_before_glory(&self) -> bool {
        self.tobit_in_nineveh && self.sarah_in_ecbatana
    }
}

/// Non-`Copy` demon afflicting Sarah in Ecbatana; must be bound by Tigris fish alchemy.
#[derive(Debug, PartialEq, Eq)]
pub struct Asmodeus {
    slain_husbands: u8,
}
impl Asmodeus {
    pub const fn afflicting_ecbatana() -> Self {
        Self {
            slain_husbands: SEVEN_SLAIN_HUSBANDS,
        }
    }
    pub const fn slain_husbands(&self) -> u8 {
        self.slain_husbands
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundAsmodeus {
    pub banished_to: &'static str,
    pub bound_by: &'static str,
    pub tragedies_ended: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SarahAffliction {
    pub bride: &'static str,
    pub father: &'static str,
    pub demon: Asmodeus,
}
impl SarahAffliction {
    pub const fn in_ecbatana() -> Self {
        Self {
            bride: "Sarah",
            father: "Raguel",
            demon: Asmodeus::afflicting_ecbatana(),
        }
    }
}

/// Tobit 4:15 — What you hate for yourself may never be done to another.
pub const fn golden_rule_permits(hated_by_self: bool, proposed_for_neighbor: bool) -> bool {
    !(hated_by_self && proposed_for_neighbor)
}

#[derive(Debug, PartialEq, Eq)]
pub struct SilverDepositBond {
    pub custodian: &'static str,
    pub city: &'static str,
    pub talents: u16,
}
impl SilverDepositBond {
    pub const fn gabael_at_rages() -> Self {
        Self {
            custodian: "Gabael",
            city: "Rages in Media",
            talents: SILVER_TALENTS_AT_RAGES,
        }
    }
}

// --- Chapters 5–6: Archangel Raphael Incognito & Tigris Fish Alchemy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncognitoAzarias;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealedRaphael;

/// Linear typestate for Raphael: hired as Azarias (Ch. 5), revealed in glory (Ch. 12).
#[derive(Debug, PartialEq, Eq)]
pub struct ArchangelGuide<State> {
    alias: &'static str,
    true_name: &'static str,
    angelic_order_count: u8,
    _state: PhantomData<State>,
}
impl ArchangelGuide<IncognitoAzarias> {
    pub const fn hire_as_azarias() -> Self {
        Self {
            alias: "Azarias son of Hananiah",
            true_name: "Raphael",
            angelic_order_count: SEVEN_ARCHANGELS,
            _state: PhantomData,
        }
    }
    pub const fn traveling_alias(&self) -> &'static str {
        self.alias
    }
    pub fn reveal_identity(self) -> ArchangelGuide<RevealedRaphael> {
        ArchangelGuide {
            alias: self.alias,
            true_name: self.true_name,
            angelic_order_count: self.angelic_order_count,
            _state: PhantomData,
        }
    }
}
impl ArchangelGuide<RevealedRaphael> {
    pub const fn true_name(&self) -> &'static str {
        self.true_name
    }
    pub const fn stands_among_seven(&self) -> bool {
        self.angelic_order_count == SEVEN_ARCHANGELS
    }
    pub const fn name_meaning(&self) -> &'static str {
        "God heals"
    }
}

/// Linear (non-`Copy`) remedies harvested from the great fish of the Tigris (Tobit 6:4–8).
#[derive(Debug, PartialEq, Eq)]
pub struct FishHeart;
#[derive(Debug, PartialEq, Eq)]
pub struct FishLiver;
#[derive(Debug, PartialEq, Eq)]
pub struct FishGall;
#[derive(Debug, PartialEq, Eq)]
pub struct IncenseCoals;

#[derive(Debug, PartialEq, Eq)]
pub struct TigrisFish {
    pub river: &'static str,
}
impl TigrisFish {
    pub const fn leap_from_river() -> Self {
        Self { river: "Tigris" }
    }
    pub fn harvest_remedies(
        self,
        _guide: &ArchangelGuide<IncognitoAzarias>,
    ) -> (FishHeart, FishLiver, FishGall) {
        let _ = self;
        (FishHeart, FishLiver, FishGall)
    }
}

// --- Chapters 7–14: Exorcism, Fish-Gall Healing, Hymn of Praise, & Legacy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlessedMarriage {
    pub groom: &'static str,
    pub bride: &'static str,
    pub bound_demon: BoundAsmodeus,
    pub secret_grave_filled_unused: bool,
    pub wedding_feast_days: u8,
}

/// Tobit 8:2–3 — Fish heart and liver smoke drives Asmodeus to Upper Egypt, where Raphael binds him.
pub fn bind_asmodeus(
    affliction: SarahAffliction,
    heart: FishHeart,
    liver: FishLiver,
    coals: IncenseCoals,
    guide: &ArchangelGuide<IncognitoAzarias>,
) -> BlessedMarriage {
    let _ = (heart, liver, coals);
    let tragedies_ended = affliction.demon.slain_husbands();
    BlessedMarriage {
        groom: "Tobias",
        bride: affliction.bride,
        bound_demon: BoundAsmodeus {
            banished_to: "Upper Egypt",
            bound_by: guide.true_name,
            tragedies_ended,
        },
        secret_grave_filled_unused: true,
        wedding_feast_days: 14,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectedSilver {
    pub talents: u16,
    pub custodian: &'static str,
    pub city: &'static str,
}

pub fn collect_silver_at_rages(
    bond: SilverDepositBond,
    _guide: &ArchangelGuide<IncognitoAzarias>,
) -> CollectedSilver {
    CollectedSilver {
        talents: bond.talents,
        custodian: bond.custodian,
        city: bond.city,
    }
}

/// Tobit 11:11–13 — Anoints `&mut TobitVision` with [`FishGall`], advancing `Blind -> SightRestored`.
pub fn heal_with_fish_gall(
    vision: &mut TobitVision,
    gall: FishGall,
) -> Result<TobitEyes<SightRestored>, &'static str> {
    if !matches!(vision.state, VisionState::Blind { white_films: true }) {
        return Err("Tobit 11:11 - Fish gall is appointed for white films of blindness");
    }
    let restored =
        TobitEyes::<Blind>::struck_under_courtyard_wall(vision.holder).anoint_with_gall(gall);
    vision.state = VisionState::SightRestored;
    Ok(restored)
}

/// Tobit 12:8 — Almsgiving with righteousness outranks hoarded gold and fasting alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PietyRanking {
    HoardedGold,
    PrayerWithFasting,
    AlmsgivingWithRighteousness,
}

/// Tobit 13–14 — Hymn of Praise foreseeing radiant Jerusalem and peaceful exilic legacy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TobitHymn {
    pub blesses_eternal_king: bool,
    pub afflicts_and_shows_mercy: bool,
    pub jerusalem_gems: &'static [&'static str],
    pub warned_of_nineveh_fall: bool,
    pub tobit_age_at_death: u16,
}
impl TobitHymn {
    pub const CANTICLE: Self = Self {
        blesses_eternal_king: true,
        afflicts_and_shows_mercy: true,
        jerusalem_gems: &NEW_JERUSALEM_GEMS,
        warned_of_nineveh_fall: true,
        tobit_age_at_death: 112,
    };
    pub const fn is_complete(&self) -> bool {
        self.blesses_eternal_king
            && self.afflicts_and_shows_mercy
            && self.jerusalem_gems.len() == 6
            && self.warned_of_nineveh_fall
    }
}

pub fn execute() -> BookWitness {
    let mut ledger = ExileBurialLedger::in_nineveh();
    ledger.bury_slain_exile("Strangled Israelite at Pentecost");
    ledger.give_alms(100);

    let mut vision = TobitVision::sighted("Tobit");
    vision.suffer_sparrow_blindness();
    vision.consult_physicians(4);
    let was_blind = vision.is_blind();

    let prayers = SimultaneousPrayers {
        tobit_in_nineveh: true,
        sarah_in_ecbatana: true,
    };
    let guide = ArchangelGuide::<IncognitoAzarias>::hire_as_azarias();
    let alias_ok = guide.traveling_alias().contains("Azarias");
    let (heart, liver, gall) = TigrisFish::leap_from_river().harvest_remedies(&guide);
    let marriage = bind_asmodeus(
        SarahAffliction::in_ecbatana(),
        heart,
        liver,
        IncenseCoals,
        &guide,
    );
    let silver = collect_silver_at_rages(SilverDepositBond::gabael_at_rages(), &guide);
    let sight_ok = heal_with_fish_gall(&mut vision, gall)
        .is_ok_and(|restored| restored.sees_son_and_bride() && vision.is_restored());
    let raphael = guide.reveal_identity();

    let passed = ledger.is_faithful_in_exile()
        && ledger.buried_count() == 1
        && was_blind
        && vision.failed_physicians == 4
        && prayers.heard_before_glory()
        && !golden_rule_permits(true, true)
        && golden_rule_permits(false, true)
        && GOLDEN_RULE.contains("do not do")
        && alias_ok
        && marriage.bound_demon.tragedies_ended == 7
        && marriage.bound_demon.bound_by == "Raphael"
        && marriage.secret_grave_filled_unused
        && silver.talents == 10
        && sight_ok
        && raphael.true_name() == "Raphael"
        && raphael.stands_among_seven()
        && raphael.name_meaning() == "God heals"
        && PietyRanking::AlmsgivingWithRighteousness > PietyRanking::PrayerWithFasting
        && PietyRanking::PrayerWithFasting > PietyRanking::HoardedGold
        && TobitHymn::CANTICLE.is_complete();

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn tobit_witness_and_sight_edge_cases() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut vision = TobitVision::sighted("Tobit");
        amen!(!vision.is_blind());
        amen!(heal_with_fish_gall(&mut vision, FishGall).is_err());

        vision.suffer_sparrow_blindness();
        vision.consult_physicians(10);
        amen!(vision.is_blind());
        amen!(vision.failed_physicians, 10);

        let restored = heal_with_fish_gall(&mut vision, FishGall).expect("gall heals white films");
        amen!(restored.sees_son_and_bride());
        amen!(vision.is_restored());
        amen!(heal_with_fish_gall(&mut vision, FishGall).is_err());

        let blind = TobitEyes::<Blind>::struck_under_courtyard_wall("Tobit");
        amen!(blind.has_white_films());
        amen!(blind.anoint_with_gall(FishGall).sees_son_and_bride());
    }

    #[test]
    fn golden_rule_asmodeus_and_hymn_invariants() {
        amen!(!golden_rule_permits(true, true));
        amen!(golden_rule_permits(true, false));
        amen!(golden_rule_permits(false, true));
        amen!(!ExileBurialLedger::in_nineveh().is_faithful_in_exile());
        let one_sided = SimultaneousPrayers {
            tobit_in_nineveh: true,
            sarah_in_ecbatana: false,
        };
        amen!(!one_sided.heard_before_glory());

        let guide = ArchangelGuide::<IncognitoAzarias>::hire_as_azarias();
        let (heart, liver, _gall) = TigrisFish::leap_from_river().harvest_remedies(&guide);
        let marriage = bind_asmodeus(
            SarahAffliction::in_ecbatana(),
            heart,
            liver,
            IncenseCoals,
            &guide,
        );
        amen!(marriage.bound_demon.banished_to, "Upper Egypt");
        amen!(marriage.wedding_feast_days, 14);
        amen!(NEW_JERUSALEM_GEMS.contains(&"Sapphire"));
    }
}
