//! # Book 42: The Gospel According to Luke (24 Chapters)
//!
//! Luke's orderly account to most excellent Theophilus (Luke 1:1-4):
//! - **Ch 1-3**: Zacharias & Elizabeth (muteness broken at naming John), Gabriel's Annunciation,
//!   Mary's *Magnificat*, Bethlehem Census, Angels' *Gloria*, and Simeon's *Nunc Dimittis*.
//! - **Ch 4**: Nazareth Manifesto reading Isaiah 61 in the synagogue.
//! - **Ch 10**: Good Samaritan (`Priest` and `Levite` pass by; `Samaritan` shows mercy ->
//!   [`is_true_neighbor`]).
//! - **Ch 15**: Trilogy of the Lost (`LostSheep` 1/100, `LostCoin` 1/10, linear `ProdigalSon`
//!   typestate `InFathersHouse -> DistantCountry -> RepentantReturn -> RestoredWithRobeAndRing`).
//! - **Ch 18-21**: Pharisee vs. Tax Collector humility check, Zacchaeus's 4x restitution, and
//!   the Widow's two mites outweighing surplus offerings.
//! - **Ch 22-24**: [`institute_new_covenant_cup`] fulfilling [`bible_core::NewCovenantPromise`],
//!   penitent thief's same-day paradise assurance, Road to Emmaus burning hearts, and Ascension.

use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 42;
pub const NAME: &str = "Luke";
pub const CHAPTERS: u16 = 24;
pub const PATTERN: &str = "ProdigalSon linear typestate, Good Samaritan mercy trait, Zacchaeus 4x restitution, NewCovenantPromise fulfillment, Emmaus Scripture opening";

pub const ISAIAH_61_PROCLAMATIONS: [&str; 5] = [
    "Preach the gospel to the poor",
    "Heal the brokenhearted",
    "Preach deliverance to the captives",
    "Recovering of sight to the blind",
    "Set at liberty them that are bruised",
];

// --- Chapters 1-3: Infancy Canticles, Zacharias, Bethlehem Census, Simeon ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfancyCanticle {
    Magnificat,
    Benedictus,
    GloriaInExcelsis,
    NuncDimittis,
}

impl InfancyCanticle {
    pub const fn speaker(self) -> &'static str {
        match self {
            Self::Magnificat => "Mary",
            Self::Benedictus => "Zacharias",
            Self::GloriaInExcelsis => "Heavenly Host",
            Self::NuncDimittis => "Simeon",
        }
    }

    pub const fn opening_line(self) -> &'static str {
        match self {
            Self::Magnificat => "My soul doth magnify the Lord",
            Self::Benedictus => "Blessed be the Lord God of Israel",
            Self::GloriaInExcelsis => "Glory to God in the highest, and on earth peace",
            Self::NuncDimittis => "Lord, now lettest thou thy servant depart in peace",
        }
    }
}

/// Luke 1:18-64 -- Zacharias stays mute until writing "His name is John", loosing his Benedictus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZachariasSpeech {
    pub muted: bool,
    pub inscribed_name: Option<&'static str>,
}

impl ZachariasSpeech {
    pub const fn silenced_by_gabriel() -> Self {
        Self {
            muted: true,
            inscribed_name: None,
        }
    }
    pub fn write_on_tablet(&mut self, name: &'static str) -> Option<InfancyCanticle> {
        if name == "John" {
            self.muted = false;
            self.inscribed_name = Some("John");
            Some(InfancyCanticle::Benedictus)
        } else {
            None
        }
    }
}

/// Luke 1:26-2:32 -- Annunciation, Augustus's Bethlehem census, Gloria, and Simeon's Nunc Dimittis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BethlehemCensus {
    pub emperor: &'static str,
    pub birthplace: &'static str,
    pub laid_in_manger: bool,
    pub annunciation_song: InfancyCanticle,
    pub angels_song: InfancyCanticle,
    pub simeon_saw_salvation: bool,
}

impl BethlehemCensus {
    pub const fn decree_and_nativity() -> Self {
        Self {
            emperor: "Caesar Augustus",
            birthplace: "Bethlehem",
            laid_in_manger: true,
            annunciation_song: InfancyCanticle::Magnificat,
            angels_song: InfancyCanticle::GloriaInExcelsis,
            simeon_saw_salvation: false,
        }
    }
    pub fn present_in_temple(&mut self) -> InfancyCanticle {
        self.simeon_saw_salvation = true;
        InfancyCanticle::NuncDimittis
    }
}

// --- Chapters 4-9: Nazareth Manifesto (Isaiah 61) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NazarethManifesto {
    pub scroll: &'static str,
    pub proclamations: &'static [&'static str],
    pub fulfillment_word: &'static str,
}

impl NazarethManifesto {
    pub const fn read_isaiah_61() -> Self {
        Self {
            scroll: "Isaiah 61:1-2",
            proclamations: &ISAIAH_61_PROCLAMATIONS,
            fulfillment_word: "This day is this scripture fulfilled in your ears",
        }
    }
}

// --- Chapter 10: The Good Samaritan ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WoundedTraveler {
    pub wounded: bool,
    pub wounds_bound: bool,
    pub inn_care_pence: u8,
}

impl WoundedTraveler {
    pub const fn on_jericho_road() -> Self {
        Self {
            wounded: true,
            wounds_bound: false,
            inn_care_pence: 0,
        }
    }
}

pub trait JerichoRoadPasserby {
    fn showed_mercy(&self) -> bool;
    fn encounter(&self, traveler: &mut WoundedTraveler) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Priest;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Levite;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Samaritan;

impl JerichoRoadPasserby for Priest {
    fn showed_mercy(&self) -> bool {
        false
    }
    fn encounter(&self, _traveler: &mut WoundedTraveler) -> bool {
        false
    }
}

impl JerichoRoadPasserby for Levite {
    fn showed_mercy(&self) -> bool {
        false
    }
    fn encounter(&self, _traveler: &mut WoundedTraveler) -> bool {
        false
    }
}

impl JerichoRoadPasserby for Samaritan {
    fn showed_mercy(&self) -> bool {
        true
    }
    fn encounter(&self, traveler: &mut WoundedTraveler) -> bool {
        traveler.wounded = false;
        traveler.wounds_bound = true;
        traveler.inn_care_pence = 2;
        true
    }
}

/// Luke 10:36-37 -- "He that shewed mercy on him."
pub fn is_true_neighbor<P: JerichoRoadPasserby>(p: &P, traveler: &mut WoundedTraveler) -> bool {
    p.encounter(traveler) && p.showed_mercy()
}

// --- Chapters 15-17: Trilogy of the Lost ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LostSheep {
    pub flock_total: u16,
    pub in_wilderness: u16,
    pub recovered: bool,
}

impl LostSheep {
    pub const fn leave_ninety_nine() -> Self {
        Self {
            flock_total: 100,
            in_wilderness: 99,
            recovered: false,
        }
    }
    pub fn seek_until_found(&mut self) {
        self.recovered = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LostCoin {
    pub total_pieces: u8,
    pub held_pieces: u8,
    pub recovered: bool,
}

impl LostCoin {
    pub const fn light_candle_and_sweep() -> Self {
        Self {
            total_pieces: 10,
            held_pieces: 9,
            recovered: false,
        }
    }
    pub fn find_piece(&mut self) {
        self.recovered = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InFathersHouse;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DistantCountry;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepentantReturn;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoredWithRobeAndRing;

/// Luke 15:11-32 -- Linear typestate: `InFathersHouse -> DistantCountry -> RepentantReturn -> RestoredWithRobeAndRing`.
#[derive(Debug, PartialEq, Eq)]
pub struct ProdigalSon<State> {
    pub inheritance: u32,
    pub robe_and_ring: bool,
    pub fatted_calf: bool,
    _state: PhantomData<State>,
}

impl ProdigalSon<InFathersHouse> {
    pub const fn with_inheritance(portion: u32) -> Self {
        Self {
            inheritance: portion,
            robe_and_ring: false,
            fatted_calf: false,
            _state: PhantomData,
        }
    }
    pub const fn depart_to_distant_country(self) -> ProdigalSon<DistantCountry> {
        ProdigalSon {
            inheritance: 0,
            robe_and_ring: false,
            fatted_calf: false,
            _state: PhantomData,
        }
    }
}

impl ProdigalSon<DistantCountry> {
    pub const fn come_to_himself(self) -> ProdigalSon<RepentantReturn> {
        ProdigalSon {
            inheritance: self.inheritance,
            robe_and_ring: false,
            fatted_calf: false,
            _state: PhantomData,
        }
    }
}

impl ProdigalSon<RepentantReturn> {
    pub const fn welcomed_by_father(self) -> ProdigalSon<RestoredWithRobeAndRing> {
        ProdigalSon {
            inheritance: self.inheritance,
            robe_and_ring: true,
            fatted_calf: true,
            _state: PhantomData,
        }
    }
}

impl ProdigalSon<RestoredWithRobeAndRing> {
    pub const fn is_fully_restored(&self) -> bool {
        self.robe_and_ring && self.fatted_calf
    }
}

// --- Chapters 18-21: Prayer Humility, Zacchaeus 4x Restitution, Widow's Mites ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrayerPosture {
    SelfExaltingBoast,
    HumbleMercyPlea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplePrayer {
    pub worshipper: &'static str,
    pub posture: PrayerPosture,
    pub plea: &'static str,
}

impl TemplePrayer {
    pub const fn pharisee() -> Self {
        Self {
            worshipper: "Pharisee",
            posture: PrayerPosture::SelfExaltingBoast,
            plea: "I thank thee I am not as other men",
        }
    }
    pub const fn tax_collector() -> Self {
        Self {
            worshipper: "Publican",
            posture: PrayerPosture::HumbleMercyPlea,
            plea: "God be merciful to me a sinner",
        }
    }
    pub const fn went_down_justified(&self) -> bool {
        matches!(self.posture, PrayerPosture::HumbleMercyPlea)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZacchaeusLedger {
    pub total_goods: u64,
    pub defrauded: u64,
    pub given_to_poor: u64,
    pub restitution_paid: u64,
}

impl ZacchaeusLedger {
    pub const fn descend_from_sycomore(total_goods: u64, defrauded: u64) -> Self {
        Self {
            total_goods,
            defrauded,
            given_to_poor: total_goods / 2,
            restitution_paid: defrauded.saturating_mul(4),
        }
    }
    pub const fn fulfills_fourfold_restitution(&self) -> bool {
        self.given_to_poor >= self.total_goods / 2
            && self.restitution_paid >= self.defrauded.saturating_mul(4)
    }
}

/// Luke 21:1-4 -- Exact integer proportion check proving the widow's 2 mites outweigh surplus gifts.
pub const fn widow_sacrifice_outweighs(
    widow_coins: u64,
    widow_living: u64,
    rich_coins: u64,
    rich_living: u64,
) -> bool {
    widow_living > 0
        && rich_living > 0
        && (widow_coins as u128) * (rich_living as u128)
            > (rich_coins as u128) * (widow_living as u128)
}

// --- Chapters 22-24: New Covenant Cup, Penitent Thief, Emmaus, Ascension ---

/// Luke 22:20 -- "This cup is the new testament in my blood, which is shed for you."
pub const fn institute_new_covenant_cup(
    promise: bible_core::Prophecy<bible_core::NewCovenantPromise>,
) -> bible_core::Fulfilled<bible_core::NewCovenantPromise> {
    promise.fulfill("Luke 22:20")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrucifixionThief {
    Railing,
    Penitent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParadisePromise {
    pub assurance: &'static str,
    pub same_day: bool,
}

pub const fn answer_thief(thief: CrucifixionThief) -> Option<ParadisePromise> {
    match thief {
        CrucifixionThief::Penitent => Some(ParadisePromise {
            assurance: "Today shalt thou be with me in paradise",
            same_day: true,
        }),
        CrucifixionThief::Railing => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmmausAndAscension {
    pub hearts_burning: bool,
    pub eyes_opened_at_bread: bool,
    pub scriptures_opened: [&'static str; 3],
    pub ascended_at_bethany: bool,
}

impl EmmausAndAscension {
    pub const fn depart_jerusalem() -> Self {
        Self {
            hearts_burning: false,
            eyes_opened_at_bread: false,
            scriptures_opened: ["Law of Moses", "The Prophets", "The Psalms"],
            ascended_at_bethany: false,
        }
    }
    pub fn open_scriptures_and_break_bread(&mut self) {
        self.hearts_burning = true;
        self.eyes_opened_at_bread = true;
    }
    pub fn ascend_into_heaven(&mut self) {
        self.ascended_at_bethany = true;
    }
}

pub fn execute() -> BookWitness {
    let mut zacharias = ZachariasSpeech::silenced_by_gabriel();
    let benedictus = zacharias.write_on_tablet("John");
    let mut birth = BethlehemCensus::decree_and_nativity();
    let nunc_dimittis = birth.present_in_temple();
    let manifesto = NazarethManifesto::read_isaiah_61();

    let mut traveler = WoundedTraveler::on_jericho_road();
    let (priest_ok, levite_ok, samaritan_ok) = (
        is_true_neighbor(&Priest, &mut traveler),
        is_true_neighbor(&Levite, &mut traveler),
        is_true_neighbor(&Samaritan, &mut traveler),
    );
    let (mut sheep, mut coin) = (
        LostSheep::leave_ninety_nine(),
        LostCoin::light_candle_and_sweep(),
    );
    sheep.seek_until_found();
    coin.find_piece();
    let prodigal = ProdigalSon::with_inheritance(1_000)
        .depart_to_distant_country()
        .come_to_himself()
        .welcomed_by_father();
    let zacchaeus = ZacchaeusLedger::descend_from_sycomore(10_000, 250);
    let cup = institute_new_covenant_cup(
        bible_core::Prophecy::<bible_core::NewCovenantPromise>::issue(
            "Jeremiah 31:31",
            "New covenant written on the heart",
        ),
    );
    let mut finale = EmmausAndAscension::depart_jerusalem();
    finale.open_scriptures_and_break_bread();
    finale.ascend_into_heaven();

    let passed = !zacharias.muted
        && benedictus == Some(InfancyCanticle::Benedictus)
        && birth.annunciation_song.speaker() == "Mary"
        && birth.angels_song == InfancyCanticle::GloriaInExcelsis
        && nunc_dimittis.opening_line().contains("depart in peace")
        && manifesto.proclamations.len() == 5
        && !priest_ok
        && !levite_ok
        && samaritan_ok
        && traveler.wounds_bound
        && traveler.inn_care_pence == 2
        && sheep.recovered
        && coin.recovered
        && prodigal.is_fully_restored()
        && !TemplePrayer::pharisee().went_down_justified()
        && TemplePrayer::tax_collector().went_down_justified()
        && zacchaeus.fulfills_fourfold_restitution()
        && zacchaeus.restitution_paid == 1_000
        && widow_sacrifice_outweighs(2, 2, 1_000, 100_000)
        && cup.fulfilled_at == "Luke 22:20"
        && answer_thief(CrucifixionThief::Railing).is_none()
        && answer_thief(CrucifixionThief::Penitent).is_some_and(|p| p.same_day)
        && finale.hearts_burning
        && finale.eyes_opened_at_bread
        && finale.ascended_at_bethany;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn book_witness_verifies_luke() {
        let w = execute();
        amen!(w.passed);
        amen!(w.id, 42);
        amen!(w.name, "Luke");
        amen!(w.chapters_modeled, 24);
    }

    #[test]
    fn zacharias_good_samaritan_and_prodigal_invariants() {
        let mut z = ZachariasSpeech::silenced_by_gabriel();
        amen!(z.write_on_tablet("Zacharias").is_none());
        amen!(z.write_on_tablet("John"), Some(InfancyCanticle::Benedictus));
        amen!(!z.muted);
        let mut t = WoundedTraveler::on_jericho_road();
        amen!(!is_true_neighbor(&Priest, &mut t));
        amen!(!is_true_neighbor(&Levite, &mut t));
        amen!(is_true_neighbor(&Samaritan, &mut t));
        amen!(t.wounds_bound);
        let distant = ProdigalSon::with_inheritance(500).depart_to_distant_country();
        amen!(distant.inheritance, 0);
        amen!(
            distant
                .come_to_himself()
                .welcomed_by_father()
                .is_fully_restored()
        );
    }

    #[test]
    fn humility_zacchaeus_covenant_cup_and_thief_invariants() {
        amen!(!TemplePrayer::pharisee().went_down_justified());
        amen!(TemplePrayer::tax_collector().went_down_justified());
        let underpaid = ZacchaeusLedger {
            total_goods: 1_000,
            defrauded: 100,
            given_to_poor: 500,
            restitution_paid: 200,
        };
        amen!(!underpaid.fulfills_fourfold_restitution());
        amen!(
            ZacchaeusLedger::descend_from_sycomore(1_000, 100).restitution_paid,
            400
        );
        let cup = institute_new_covenant_cup(
            bible_core::Prophecy::<bible_core::NewCovenantPromise>::issue(
                "Jeremiah 31:31-33",
                "New covenant in my blood",
            ),
        );
        amen!(cup.fulfilled_at, "Luke 22:20");
        amen!(answer_thief(CrucifixionThief::Railing).is_none());
        amen!(answer_thief(CrucifixionThief::Penitent).is_some_and(|p| p.same_day));
    }
}
