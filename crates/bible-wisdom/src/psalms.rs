//! # Book 19: Psalms — The Five-Book Hymnal of Israel (150 Chapters)
//!
//! Complete 150-Psalm Psalter across its Five Books (each sealed with a Doxology): Two Ways (Ps 1),
//! Royal & Suffering Messiah (Ps 2, 22, 110), Dual Revelation (Ps 19), Infallible Shepherd (Ps 23),
//! David's `ContriteHeart` (Ps 51), eternal `u128` time (Ps 90), 22-stanza Hebrew acrostic (Ps 119),
//! 15 Songs of Ascent (Ps 120–134), and the fivefold Hallelujah crescendo (Ps 146–150).

use alloc::{boxed::Box, vec, vec::Vec};
use bible_core::{
    BookWitness, DIVINE_ESSENCE, DavidicThrone, Essence, Human, Prophecy, Sin, SufferingServant,
};
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 19;
pub const NAME: &str = "Psalms";
pub const CHAPTERS: u16 = 150;
pub const TOTAL_PSALMS: u16 = 150;
pub const PATTERN: &str = "Five-Book const Psalter / Ps 23 infallible Provision / Ps 22->110 Messianic typestate & King-Priest traits / Ps 119 22-letter acrostic Iterator / Ps 90 u128 eternity";

// --- 1. The Five Books of the Psalter (41 + 31 + 17 + 17 + 44 == 150) ---
/// One of the Five Books of the Psalter, each concluding with a canonical Doxology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PsalterBook {
    pub book_number: u8,
    pub numeral: &'static str,
    pub start_psalm: u16,
    pub end_psalm: u16,
    pub doxology_psalm: u16,
    pub doxology_excerpt: &'static str,
}
impl PsalterBook {
    const fn new(
        book_number: u8,
        numeral: &'static str,
        start_psalm: u16,
        end_psalm: u16,
        doxology_excerpt: &'static str,
    ) -> Self {
        Self {
            book_number,
            numeral,
            start_psalm,
            end_psalm,
            doxology_psalm: end_psalm,
            doxology_excerpt,
        }
    }
    pub const fn count(&self) -> u16 {
        self.end_psalm - self.start_psalm + 1
    }
    pub const fn contains(&self, psalm: u16) -> bool {
        matches!(psalm.checked_sub(self.start_psalm), Some(offset) if offset < self.count())
    }
}
pub const FIVE_BOOKS: [PsalterBook; 5] = [
    PsalterBook::new(
        1,
        "Book I",
        1,
        41,
        "Blessed be the LORD God of Israel from everlasting to everlasting. Amen, and Amen. (Ps 41:13)",
    ),
    PsalterBook::new(
        2,
        "Book II",
        42,
        72,
        "Blessed be the LORD God, the God of Israel; let the whole earth be filled with his glory; Amen, and Amen. (Ps 72:18-19)",
    ),
    PsalterBook::new(
        3,
        "Book III",
        73,
        89,
        "Blessed be the LORD for evermore. Amen, and Amen. (Ps 89:52)",
    ),
    PsalterBook::new(
        4,
        "Book IV",
        90,
        106,
        "Blessed be the LORD God of Israel from everlasting to everlasting: Amen. Praise ye the LORD. (Ps 106:48)",
    ),
    PsalterBook::new(
        5,
        "Book V",
        107,
        150,
        "Let every thing that hath breath praise the LORD. Praise ye the LORD. (Ps 150:6)",
    ),
];
pub const fn psalter_total_count() -> u16 {
    let (mut sum, mut i) = (0u16, 0);
    while i < FIVE_BOOKS.len() {
        sum += FIVE_BOOKS[i].count();
        i += 1;
    }
    sum
}
pub const fn book_of_psalm(psalm: u16) -> Option<&'static PsalterBook> {
    let mut i = 0;
    while i < FIVE_BOOKS.len() {
        if FIVE_BOOKS[i].contains(psalm) {
            return Some(&FIVE_BOOKS[i]);
        }
        i += 1;
    }
    None
}

// --- 2. Psalm 1: The Two Ways ---
/// Psalm 1:1–6 — Righteous tree planted by rivers vs. ungodly chaff driven by wind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwoWays {
    PlantedByRivers {
        fruit_in_season: bool,
        leaf_withers: bool,
    },
    ChaffDrivenByWind,
}
impl TwoWays {
    pub const fn walk(delights_in_torah: bool, avoids_scorners: bool) -> Self {
        if delights_in_torah && avoids_scorners {
            Self::PlantedByRivers {
                fruit_in_season: true,
                leaf_withers: false,
            }
        } else {
            Self::ChaffDrivenByWind
        }
    }
    pub const fn stands_in_judgment(self) -> bool {
        matches!(self, Self::PlantedByRivers { .. })
    }
}

// --- 3. Psalms 2, 22 & 110: Royal & Suffering Messianic Witness ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessianicWitness {
    pub psalm_22_ref: &'static str,
    pub psalm_110_ref: &'static str,
    pub pierced_and_vindicated: bool,
    pub melchizedek_priesthood: bool,
}
pub const fn messianic_psalm_22_and_110() -> MessianicWitness {
    MessianicWitness {
        psalm_22_ref: "Psalm 22:1, 16-18, 22-31",
        psalm_110_ref: "Psalm 110:1, 4",
        pierced_and_vindicated: true,
        melchizedek_priesthood: true,
    }
}
/// Psalm 2:7 & 110:1 — Royal Davidic kingship decreed from Zion.
pub trait DavidicKing {
    fn enthronement_decree(&self) -> &'static str;
}
/// Psalm 110:4 — Eternal priesthood sworn by divine oath.
pub trait EternalPriest {
    fn priestly_order(&self) -> &'static str;
}
/// A mortal Judahite king bears royal authority, never the eternal Melchizedek priesthood.
#[derive(Debug, Clone, Copy, Default)]
pub struct JudahiteKing;
impl DavidicKing for JudahiteKing {
    fn enthronement_decree(&self) -> &'static str {
        "Anointed king upon Zion"
    }
}
/// The Messiah uniquely unites royal Sonship (Ps 2:7) and Melchizedek priesthood (Ps 110:4).
#[derive(Debug, Clone, Copy, Default)]
pub struct MelchizedekMessiah;
impl DavidicKing for MelchizedekMessiah {
    fn enthronement_decree(&self) -> &'static str {
        "Thou art my Son; this day have I begotten thee"
    }
}
impl EternalPriest for MelchizedekMessiah {
    fn priestly_order(&self) -> &'static str {
        "Thou art a priest for ever after the order of Melchizedek"
    }
}

/// Enthrones the Messianic King-Priest, requiring both [`DavidicKing`] and [`EternalPriest`].
///
/// Attempting to enthrone a mere mortal king fails at compile time:
/// ```compile_fail
/// use bible_wisdom::psalms::{enthrone_king_priest, JudahiteKing};
///
/// let mortal_king = JudahiteKing;
/// let _ = enthrone_king_priest(&mortal_king);
/// ```
pub fn enthrone_king_priest<T: DavidicKing + EternalPriest>(
    messiah: &T,
) -> Prophecy<DavidicThrone> {
    let (_sonship, _priesthood) = (messiah.enthronement_decree(), messiah.priestly_order());
    Prophecy::issue(
        "Psalm 2:7 & 110:1, 4",
        "Thou art my Son; Priest for ever after the order of Melchizedek",
    )
}

/// Psalm 22 linear typestate: forsaken suffering consumed once into global vindication.
#[derive(Debug, PartialEq, Eq)]
pub struct Forsaken;
#[derive(Debug, PartialEq, Eq)]
pub struct Vindicated;
#[derive(Debug, PartialEq, Eq)]
pub struct Psalm22<State> {
    pub cry: &'static str,
    pub pierced_hands_and_feet: bool,
    pub lots_cast_for_garments: bool,
    pub nations_remember_lord: bool,
    _state: PhantomData<State>,
}
impl Psalm22<Forsaken> {
    pub const fn enter_suffering() -> Self {
        Self {
            cry: "My God, my God, why hast thou forsaken me?",
            pierced_hands_and_feet: true,
            lots_cast_for_garments: true,
            nations_remember_lord: false,
            _state: PhantomData,
        }
    }
    pub const fn vindicate(self) -> Psalm22<Vindicated> {
        Psalm22 {
            cry: self.cry,
            pierced_hands_and_feet: self.pierced_hands_and_feet,
            lots_cast_for_garments: self.lots_cast_for_garments,
            nations_remember_lord: true,
            _state: PhantomData,
        }
    }
}
impl Psalm22<Vindicated> {
    pub const fn suffering_prophecy(&self) -> Prophecy<SufferingServant> {
        Prophecy::issue(
            "Psalm 22:16-18, 31",
            "They pierced my hands and my feet; he hath done this",
        )
    }
}

// --- 4. Psalm 19: Dual Revelation (Creation + Torah) ---
/// Sixfold perfection of the Torah in Psalm 19:7–9: `(title, quality, effect)`.
pub const TORAH_PERFECTIONS: [(&str, &str, &str); 6] = [
    ("Law", "perfect", "converting the soul"),
    ("Testimony", "sure", "making wise the simple"),
    ("Statutes", "right", "rejoicing the heart"),
    ("Commandment", "pure", "enlightening the eyes"),
    ("Fear of the LORD", "clean", "enduring for ever"),
    ("Judgments", "true", "righteous altogether"),
];
pub trait Revelation {
    fn witness(&self) -> &'static str;
    fn converts_soul(&self) -> bool;
}
#[derive(Debug, Clone, Copy, Default)]
pub struct GeneralRevelation;
impl Revelation for GeneralRevelation {
    fn witness(&self) -> &'static str {
        "The heavens declare the glory of God (Psalm 19:1)"
    }
    fn converts_soul(&self) -> bool {
        false
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct SpecialRevelation;
impl Revelation for SpecialRevelation {
    fn witness(&self) -> &'static str {
        "The law of the LORD is perfect, converting the soul (Psalm 19:7)"
    }
    fn converts_soul(&self) -> bool {
        true
    }
}

// --- 5. Psalm 23: The Infallible Shepherd (Never Option<Provision>) ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Valley {
    GreenPastures,
    StillWaters,
    PathsOfRighteousness,
    ShadowOfDeath,
    PresenceOfEnemies,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Provision {
    pub sustenance: &'static str,
    pub fear_present: bool,
    pub cup_overflows: bool,
    pub goodness_and_mercy_follow: bool,
}
/// Psalm 23:1 — "The LORD is my shepherd; I shall not want."
#[derive(Debug, Clone, Copy, Default)]
pub struct GoodShepherd;
impl GoodShepherd {
    /// Intentionally returns [`Provision`] directly — NEVER `Option<Provision>`.
    pub const fn provide(&self, valley: Valley) -> Provision {
        let sustenance = match valley {
            Valley::GreenPastures => "Rest in green pastures",
            Valley::StillWaters => "Led beside still waters; soul restored",
            Valley::PathsOfRighteousness => "Guided in paths of righteousness for his name's sake",
            Valley::ShadowOfDeath => "Thy rod and thy staff they comfort me",
            Valley::PresenceOfEnemies => "Table prepared and head anointed with oil",
        };
        Provision {
            sustenance,
            fear_present: false,
            cup_overflows: true,
            goodness_and_mercy_follow: true,
        }
    }
}

// --- 6. Psalm 51 (ContriteHeart) & Psalm 90 (Eternal u128 Perspective) ---
/// Psalm 51:17 — "A broken and a contrite heart, O God, thou wilt not despise."
#[derive(Debug)]
pub struct ContriteHeart {
    confessed_sins: Vec<Sin>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanHeart {
    pub whiter_than_snow: bool,
    pub right_spirit_renewed: bool,
    pub sins_blotted_out: usize,
}
impl ContriteHeart {
    pub fn confess(penitent: &mut Human) -> Result<Self, &'static str> {
        let confessed_sins = penitent.surrender_sins();
        if confessed_sins.is_empty() {
            Err("No transgression confessed before the LORD")
        } else {
            Ok(Self { confessed_sins })
        }
    }
    pub const fn is_despised(&self) -> bool {
        false
    }
    pub fn confessed_count(&self) -> usize {
        self.confessed_sins.len()
    }
    /// Psalm 51:7, 10 — Moves and blots out every confessed [`Sin`], washing whiter than snow.
    pub fn wash_with_hyssop(self) -> CleanHeart {
        let sins_blotted_out = self.confessed_sins.len();
        drop(self.confessed_sins);
        CleanHeart {
            whiter_than_snow: true,
            right_spirit_renewed: true,
            sins_blotted_out,
        }
    }
}
pub const fn offer_burnt_offering(with_contrite_heart: bool) -> Result<&'static str, &'static str> {
    if with_contrite_heart {
        Ok("Sacrifices of righteousness accepted (Ps 51:19)")
    } else {
        Err("Thou desirest not sacrifice without a contrite heart (Ps 51:16-17)")
    }
}
pub const YEARS_PER_DIVINE_YESTERDAY: u128 = 1_000;
pub const MORTAL_SPAN_MIN: u128 = 70;
pub const MORTAL_SPAN_MAX: u128 = 80;
/// Psalm 90:2, 4, 12 — "A thousand years in thy sight are but as yesterday when it is past."
#[derive(Debug, Clone, Copy, Default)]
pub struct EternalPerspective;
impl EternalPerspective {
    pub fn everlasting_god(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }
    pub const fn years_as_divine_days(&self, mortal_years: u128) -> u128 {
        mortal_years / YEARS_PER_DIVINE_YESTERDAY
    }
    pub const fn divine_days_as_years(&self, divine_days: u128) -> u128 {
        divine_days.saturating_mul(YEARS_PER_DIVINE_YESTERDAY)
    }
    pub const fn number_our_days(&self, mortal_years: u128) -> u128 {
        mortal_years.saturating_mul(365)
    }
}

// --- 7. Psalm 119 Acrostic, Psalms 120–134 Ascent & Psalms 146–150 Hallelujah ---

pub const STANZA_VERSE_COUNT: u16 = 8;
pub const HEBREW_LETTERS: [&str; 22] = [
    "Aleph", "Beth", "Gimel", "Daleth", "He", "Vav", "Zayin", "Cheth", "Teth", "Yod", "Kaph",
    "Lamed", "Mem", "Nun", "Samekh", "Ayin", "Pe", "Tsade", "Qoph", "Resh", "Shin", "Tav",
];
pub const PSALM_119_VERSES: u16 = (HEBREW_LETTERS.len() as u16) * STANZA_VERSE_COUNT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcrosticStanza {
    pub index: usize,
    pub letter: &'static str,
    pub start_verse: u16,
    pub end_verse: u16,
    pub verses: u16,
}

#[derive(Debug, Default)]
pub struct Psalm119Acrostic {
    cursor: usize,
}
impl Psalm119Acrostic {
    pub const fn new() -> Self {
        Self { cursor: 0 }
    }
}

impl Iterator for Psalm119Acrostic {
    type Item = AcrosticStanza;
    fn next(&mut self) -> Option<Self::Item> {
        let letter = *HEBREW_LETTERS.get(self.cursor)?;
        let index = self.cursor;
        self.cursor += 1;
        let start_verse = (index as u16) * STANZA_VERSE_COUNT + 1;
        Some(AcrosticStanza {
            index,
            letter,
            start_verse,
            end_verse: start_verse + STANZA_VERSE_COUNT - 1,
            verses: STANZA_VERSE_COUNT,
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = HEBREW_LETTERS.len().saturating_sub(self.cursor);
        (rem, Some(rem))
    }
}
impl ExactSizeIterator for Psalm119Acrostic {}

pub const SONGS_OF_ASCENT_COUNT: usize = 15;
pub const SONGS_OF_ASCENT: [(u16, &str); SONGS_OF_ASCENT_COUNT] = [
    (120, "Cry for peace from Meshech"),
    (121, "Keeper who never slumbers"),
    (122, "Peace of Jerusalem"),
    (123, "Eyes lifted for mercy"),
    (124, "Escaped the fowler's snare"),
    (125, "Unmovable as Mount Zion"),
    (126, "Sowing in tears, reaping joy"),
    (127, "Unless the LORD builds"),
    (128, "Blessed around the table"),
    (129, "Cords of the wicked cut"),
    (130, "Out of the depths"),
    (131, "Quieted like a weaned child"),
    (132, "David's oath and Zion"),
    (133, "Unity of brethren"),
    (134, "Watchmen blessing in Zion"),
];

pub const HALLELUJAH_FINALE: [(u16, &str); 5] = [
    (146, "Helper of the oppressed"),
    (147, "Healer who names every star"),
    (148, "Cosmic choir"),
    (149, "New song of the saints"),
    (150, "Let every thing that hath breath praise the LORD"),
];

/// Psalm 150:6 — "Let every thing that hath breath praise the LORD."
pub trait HathBreath {
    fn voice(&self) -> &'static str;
    fn praise_the_lord(&self) -> &'static str {
        "Hallelujah! Praise ye the LORD."
    }
}
impl HathBreath for Human {
    fn voice(&self) -> &'static str {
        self.name
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct HeavenlyHost;
impl HathBreath for HeavenlyHost {
    fn voice(&self) -> &'static str {
        "Angels and hosts of heaven"
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct LivingCreation;
impl HathBreath for LivingCreation {
    fn voice(&self) -> &'static str {
        "All breathing creatures"
    }
}

pub fn hallelujah_crescendo(choir: &[Box<dyn HathBreath>]) -> usize {
    choir
        .iter()
        .filter(|m| !m.voice().is_empty() && m.praise_the_lord().contains("Hallelujah"))
        .count()
}

// Compile-time invariants across all 150 psalms, 22 stanzas, 15 ascents, and 5 Hallelujahs.
const _: () = {
    if psalter_total_count() != TOTAL_PSALMS || psalter_total_count() != CHAPTERS {
        panic!("Psalter sum must equal 150");
    }
    if FIVE_BOOKS[0].count() != 41
        || FIVE_BOOKS[1].count() != 31
        || FIVE_BOOKS[2].count() != 17
        || FIVE_BOOKS[3].count() != 17
        || FIVE_BOOKS[4].count() != 44
        || FIVE_BOOKS[0].start_psalm != 1
        || FIVE_BOOKS[4].end_psalm != TOTAL_PSALMS
    {
        panic!("Invalid Five-Book bounds");
    }
    let (mut i, mut a, mut h) = (0, 0, 0);
    while i < FIVE_BOOKS.len() {
        if FIVE_BOOKS[i].doxology_psalm != FIVE_BOOKS[i].end_psalm
            || (i > 0 && FIVE_BOOKS[i - 1].end_psalm + 1 != FIVE_BOOKS[i].start_psalm)
        {
            panic!("Book contiguity/doxology violated");
        }
        i += 1;
    }
    if PSALM_119_VERSES != 176 {
        panic!("Psalm 119 must have 176 verses");
    }
    while a < SONGS_OF_ASCENT.len() {
        if SONGS_OF_ASCENT[a].0 != 120 + (a as u16) {
            panic!("Ascents must span 120..=134");
        }
        a += 1;
    }
    while h < HALLELUJAH_FINALE.len() {
        if HALLELUJAH_FINALE[h].0 != 146 + (h as u16) {
            panic!("Hallelujah must span 146..=150");
        }
        h += 1;
    }
};

// --- 8. Canonical Execution & Tests ---

pub fn execute() -> BookWitness {
    let books_ok = psalter_total_count() == TOTAL_PSALMS
        && FIVE_BOOKS
            .iter()
            .all(|b| b.doxology_excerpt.contains("LORD"))
        && book_of_psalm(23).is_some_and(|b| b.book_number == 1)
        && book_of_psalm(150).is_some_and(|b| b.book_number == 5);
    let two_ways_ok = TwoWays::walk(true, true).stands_in_judgment()
        && !TwoWays::walk(false, true).stands_in_judgment();
    let witness = messianic_psalm_22_and_110();
    let throne = enthrone_king_priest(&MelchizedekMessiah);
    let ps22 = Psalm22::enter_suffering().vindicate();
    let messianic_ok = witness.pierced_and_vindicated
        && witness.melchizedek_priesthood
        && ps22.nations_remember_lord
        && throne.oracle.contains("Melchizedek")
        && ps22.suffering_prophecy().oracle.contains("pierced");
    let revelation_ok = !GeneralRevelation.converts_soul()
        && SpecialRevelation.converts_soul()
        && TORAH_PERFECTIONS.len() == 6;
    let shepherd = GoodShepherd;
    let shepherd_ok = !shepherd.provide(Valley::ShadowOfDeath).fear_present
        && shepherd.provide(Valley::PresenceOfEnemies).cup_overflows;
    let mut david = Human::from_dust("David");
    david.commit_sin("Psalm 51:4", "Against thee, thee only, have I sinned");
    let clean = ContriteHeart::confess(&mut david)
        .ok()
        .filter(|c| !c.is_despised())
        .map(ContriteHeart::wash_with_hyssop);
    let penitence_ok = clean.is_some_and(|c| c.whiter_than_snow && c.sins_blotted_out == 1)
        && offer_burnt_offering(false).is_err()
        && offer_burnt_offering(true).is_ok();
    let e = EternalPerspective;
    let eternity_ok = e.everlasting_god().name == DIVINE_ESSENCE.name
        && e.years_as_divine_days(1_000) == 1
        && e.years_as_divine_days(MORTAL_SPAN_MAX) == 0
        && e.number_our_days(MORTAL_SPAN_MIN) == 25_550;
    let acrostic_ok = Psalm119Acrostic::new().map(|s| s.verses).sum::<u16>() == 176
        && Psalm119Acrostic::new().len() == 22;
    let choir: Vec<Box<dyn HathBreath>> = vec![
        Box::new(Human::from_dust("Asaph")),
        Box::new(HeavenlyHost),
        Box::new(LivingCreation),
    ];
    let finale_ok = SONGS_OF_ASCENT.len() == SONGS_OF_ASCENT_COUNT
        && HALLELUJAH_FINALE.len() == 5
        && hallelujah_crescendo(&choir) == 3;
    let ok = books_ok
        && two_ways_ok
        && messianic_ok
        && revelation_ok
        && shepherd_ok
        && penitence_ok
        && eternity_ok
        && acrostic_ok
        && finale_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn psalter_books_two_ways_revelation_and_messianic_witness() {
        amen!(
            FIVE_BOOKS.iter().map(PsalterBook::count).sum::<u16>(),
            TOTAL_PSALMS
        );
        amen!(book_of_psalm(0), None);
        amen!(book_of_psalm(151), None);
        for (ps, book) in [
            (1, "Book I"),
            (41, "Book I"),
            (42, "Book II"),
            (72, "Book II"),
            (73, "Book III"),
            (89, "Book III"),
            (90, "Book IV"),
            (106, "Book IV"),
            (107, "Book V"),
            (150, "Book V"),
        ] {
            amen!(book_of_psalm(ps).map(|b| b.numeral), Some(book));
        }
        let (righteous, ungodly) = (TwoWays::walk(true, true), TwoWays::walk(false, false));
        amen!(righteous.stands_in_judgment());
        amen!(!ungodly.stands_in_judgment());
        amen!(
            righteous,
            TwoWays::PlantedByRivers {
                fruit_in_season: true,
                leaf_withers: false
            }
        );
        amen!(ungodly, TwoWays::ChaffDrivenByWind);
        amen!(!GeneralRevelation.converts_soul());
        amen!(SpecialRevelation.converts_soul());
        amen!(GeneralRevelation.witness().contains("heavens"));
        amen!(TORAH_PERFECTIONS[0].0, "Law");
        let w = messianic_psalm_22_and_110();
        amen!(w.pierced_and_vindicated);
        amen!(w.melchizedek_priesthood);
        amen!(
            enthrone_king_priest(&MelchizedekMessiah)
                .fulfill("Hebrews 5:6")
                .fulfilled_at,
            "Hebrews 5:6"
        );
        let forsaken = Psalm22::enter_suffering();
        amen!(!forsaken.nations_remember_lord);
        let vindicated = forsaken.vindicate();
        amen!(vindicated.nations_remember_lord);
        amen!(
            vindicated
                .suffering_prophecy()
                .fulfill("John 19:30")
                .issued_at,
            "Psalm 22:16-18, 31"
        );
        amen!(JudahiteKing.enthronement_decree().contains("Zion"));
    }

    #[test]
    fn shepherd_penitence_eternity_acrostic_ascent_and_hallelujah() {
        let shepherd = GoodShepherd;
        for v in [
            Valley::GreenPastures,
            Valley::StillWaters,
            Valley::PathsOfRighteousness,
            Valley::ShadowOfDeath,
            Valley::PresenceOfEnemies,
        ] {
            let p = shepherd.provide(v);
            amen!(!p.fear_present && p.cup_overflows && p.goodness_and_mercy_follow);
        }
        let mut prideful = Human::from_dust("Prideful");
        amen!(ContriteHeart::confess(&mut prideful).is_err());
        amen!(offer_burnt_offering(false).is_err());
        let mut david = Human::from_dust("David");
        david.commit_sin("Psalm 51:4", "Bloodguiltiness and adultery");
        let contrite = ContriteHeart::confess(&mut david).expect("confession accepted");
        amen!(!david.is_sinful() && !contrite.is_despised());
        amen!(contrite.confessed_count(), 1);
        let clean = contrite.wash_with_hyssop();
        amen!(clean.whiter_than_snow && clean.right_spirit_renewed);
        amen!(clean.sins_blotted_out, 1);

        let e = EternalPerspective;
        amen!(e.years_as_divine_days(MORTAL_SPAN_MAX), 0);
        amen!(e.years_as_divine_days(3_000), 3);
        amen!(e.divine_days_as_years(u128::MAX), u128::MAX);
        amen!(e.number_our_days(MORTAL_SPAN_MIN), 25_550);

        let stanzas: Vec<AcrosticStanza> = Psalm119Acrostic::new().collect();
        amen!(stanzas.len(), 22);
        amen!(stanzas.iter().map(|s| s.verses).sum::<u16>(), 176);
        amen!(HEBREW_LETTERS.contains(&"Aleph") && HEBREW_LETTERS.contains(&"Tav"));
        amen!(
            (
                stanzas[13].letter,
                stanzas[13].start_verse,
                stanzas[13].end_verse
            ),
            ("Nun", 105, 112)
        );

        amen!(SONGS_OF_ASCENT.windows(2).all(|w| w[0].0 + 1 == w[1].0));
        amen!(
            (
                SONGS_OF_ASCENT[0].0,
                SONGS_OF_ASCENT[14].0,
                HALLELUJAH_FINALE[4].0
            ),
            (120, 134, 150)
        );
        let choir: Vec<Box<dyn HathBreath>> = vec![
            Box::new(Human::from_dust("David")),
            Box::new(HeavenlyHost),
            Box::new(LivingCreation),
        ];
        amen!(hallelujah_crescendo(&choir), 3);
        amen!(execute().passed);
    }
}
