//! # Book 44: The Acts of the Apostles (28 Chapters)
//!
//! Luke's second treatise modeling the Acts of the Holy Spirit from Jerusalem to Rome:
//! - **Ch 1**: Concentric [`WitnessScope`] expansion (`Jerusalem -> AllJudaea -> Samaria ->
//!   UttermostPartOfEarth`) and Matthias chosen to restore the Twelve.
//! - **Ch 2**: [`pentecost_reverse_babel`] infallibly heals Genesis 11's Babel
//!   `core::str::Utf8Error` back into valid UTF-8, adding 3,000 souls.
//! - **Ch 3-7**: Beautiful Gate healing without silver or gold, Ananias & Sapphira deceit audit,
//!   Seven Deacons appointed, and Stephen's martyrdom.
//! - **Ch 8**: Philip expounding Isaiah 53 to the Ethiopian eunuch.
//! - **Ch 9**: Linear Damascus Road typestate (`SaulOfTarsus<Persecutor>` ->
//!   `SaulOfTarsus<BlindedInDamascus>` -> `Paul<ApostleToGentiles>`).
//! - **Ch 10 & 15**: Peter's rooftop sheet (`Unclean -> Cleansed`), Cornelius's household, and
//!   the Jerusalem Council salvation-by-grace decree.
//! - **Ch 16-28**: Philippian jailer earthquake, Mars Hill Areopagus speech, Three Missionary
//!   Journeys, Malta shipwreck (276/276 souls saved), and Paul preaching unhindered in Rome.

use alloc::vec;
use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 44;
pub const NAME: &str = "Acts";
pub const CHAPTERS: u16 = 28;
pub const PATTERN: &str = "Pentecost Utf8Error Babel reversal, Damascus Road SaulOfTarsus->Paul typestate, RooftopSheet cleansing, Jerusalem Council grace decree, Malta 276/276 survival";

pub const MISSION_SCOPES: [&str; 4] = [
    "Jerusalem",
    "All Judaea",
    "Samaria",
    "The uttermost part of the earth",
];
pub const PENTECOST_ADDED_SOULS: usize = 3_000;
pub const SEVEN_DEACONS: [&str; 7] = [
    "Stephen",
    "Philip",
    "Prochorus",
    "Nicanor",
    "Timon",
    "Parmenas",
    "Nicolas",
];
pub const MALTA_SHIP_SOULS: usize = 276;

// --- Chapter 1: Promise of the Spirit & Matthias ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WitnessScope {
    Jerusalem,
    AllJudaea,
    Samaria,
    UttermostPartOfEarth,
}

impl WitnessScope {
    pub const fn expand(self) -> Option<Self> {
        match self {
            Self::Jerusalem => Some(Self::AllJudaea),
            Self::AllJudaea => Some(Self::Samaria),
            Self::Samaria => Some(Self::UttermostPartOfEarth),
            Self::UttermostPartOfEarth => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Jerusalem => MISSION_SCOPES[0],
            Self::AllJudaea => MISSION_SCOPES[1],
            Self::Samaria => MISSION_SCOPES[2],
            Self::UttermostPartOfEarth => MISSION_SCOPES[3],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApostolicCompany {
    pub apostle_count: u8,
    pub twelfth_apostle: &'static str,
}

impl ApostolicCompany {
    pub const fn choose_matthias() -> Self {
        Self {
            apostle_count: 12,
            twelfth_apostle: "Matthias",
        }
    }
}

// --- Chapter 2: Pentecost Reverses Genesis 11's Babel Utf8Error ---

/// Acts 2:4-11 -- Reverses Genesis 11's Babel [`core::str::Utf8Error`] back into valid UTF-8.
pub fn pentecost_reverse_babel(
    babel_confusion: Result<&str, core::str::Utf8Error>,
) -> Result<&'static str, core::convert::Infallible> {
    match babel_confusion {
        Err(_) => Ok("Every nation under heaven heard them speak in his own tongue (valid UTF-8)"),
        Ok(_) => Ok("Unified speech affirmed in the Spirit at Pentecost (valid UTF-8)"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PentecostAssembly {
    pub believers: usize,
    pub cloven_tongues_of_fire: bool,
}

impl PentecostAssembly {
    pub const fn upper_room() -> Self {
        Self {
            believers: 120,
            cloven_tongues_of_fire: false,
        }
    }
    pub fn pour_out_spirit_and_baptize(&mut self) {
        self.cloven_tongues_of_fire = true;
        self.believers += PENTECOST_ADDED_SOULS;
    }
}

// --- Chapters 3-7: Beautiful Gate, Ananias & Sapphira, 7 Deacons, Stephen ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeautifulGateBeggar {
    pub lame: bool,
    pub silver_and_gold: u32,
    pub walking_and_leaping: bool,
}

impl BeautifulGateBeggar {
    pub const fn laid_at_gate() -> Self {
        Self {
            lame: true,
            silver_and_gold: 0,
            walking_and_leaping: false,
        }
    }
    pub fn heal_in_jesus_name(&mut self) {
        self.silver_and_gold = 0;
        self.lame = false;
        self.walking_and_leaping = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferingAudit {
    AcceptedVoluntaryGift,
    LiedToTheHolyGhost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandSaleOffering {
    pub sale_price: u32,
    pub brought: u32,
    pub claimed_full_price: bool,
}

impl LandSaleOffering {
    pub const fn audit(&self) -> OfferingAudit {
        if self.claimed_full_price && self.brought < self.sale_price {
            OfferingAudit::LiedToTheHolyGhost
        } else {
            OfferingAudit::AcceptedVoluntaryGift
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StephenMartyrdom {
    pub son_of_man_standing: bool,
    pub intercession: &'static str,
    pub witness_watcher: &'static str,
}

impl StephenMartyrdom {
    pub const fn witness_unto_death() -> Self {
        Self {
            son_of_man_standing: true,
            intercession: "Lord, lay not this sin to their charge",
            witness_watcher: "Saul",
        }
    }
}

// --- Chapter 8: Philip & Ethiopian Eunuch Reading Isaiah 53 ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EthiopianChariot {
    pub scripture: &'static str,
    pub understood: bool,
    pub baptized: bool,
}

impl EthiopianChariot {
    pub const fn reading_isaiah_53() -> Self {
        Self {
            scripture: "Isaiah 53:7-8",
            understood: false,
            baptized: false,
        }
    }
    pub fn philip_preaches_jesus(&mut self) {
        self.understood = true;
    }
    pub fn baptize_in_water(&mut self) -> bool {
        if self.understood {
            self.baptized = true;
        }
        self.baptized
    }
}

// --- Chapter 9: Damascus Road Typestate (SaulOfTarsus -> Paul) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Persecutor;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlindedInDamascus;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApostleToGentiles;

/// Acts 9:1-18 -- `SaulOfTarsus<Persecutor>` cannot call `preach_to_gentiles()` until
/// transitioned through [`SaulOfTarsus::encounter_risen_lord`] and
/// [`SaulOfTarsus::anointed_by_ananias`] into [`Paul`] ([`ApostleToGentiles`]).
///
/// ```compile_fail
/// use bible_synoptics::acts::{Persecutor, SaulOfTarsus};
///
/// let saul: SaulOfTarsus<Persecutor> = SaulOfTarsus::with_letters_from_high_priest();
/// let _ = saul.preach_to_gentiles();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct SaulOfTarsus<State> {
    pub breathing_threatenings: bool,
    pub scales_on_eyes: bool,
    pub days_without_sight: u8,
    _state: PhantomData<State>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Paul<State> {
    pub filled_with_holy_spirit: bool,
    pub chosen_vessel_for_gentiles: bool,
    _state: PhantomData<State>,
}

impl SaulOfTarsus<Persecutor> {
    pub const fn with_letters_from_high_priest() -> Self {
        Self {
            breathing_threatenings: true,
            scales_on_eyes: false,
            days_without_sight: 0,
            _state: PhantomData,
        }
    }
    pub const fn encounter_risen_lord(self) -> SaulOfTarsus<BlindedInDamascus> {
        SaulOfTarsus {
            breathing_threatenings: false,
            scales_on_eyes: true,
            days_without_sight: 3,
            _state: PhantomData,
        }
    }
}

impl SaulOfTarsus<BlindedInDamascus> {
    pub const fn anointed_by_ananias(self) -> Paul<ApostleToGentiles> {
        Paul {
            filled_with_holy_spirit: true,
            chosen_vessel_for_gentiles: true,
            _state: PhantomData,
        }
    }
}

impl Paul<ApostleToGentiles> {
    pub const fn preach_to_gentiles(&self) -> &'static str {
        "Jesus Christ, the Son of God, light to the Gentiles"
    }
}

// --- Chapters 10 & 15: Rooftop Sheet Cleansing, Cornelius, Jerusalem Council ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unclean;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cleansed;

#[derive(Debug, PartialEq, Eq)]
pub struct RooftopSheet<State> {
    pub times_lowered: u8,
    pub heavenly_voice: &'static str,
    _state: PhantomData<State>,
}

impl RooftopSheet<Unclean> {
    pub const fn lowered_at_joppa() -> Self {
        Self {
            times_lowered: 3,
            heavenly_voice: "Rise, Peter; kill, and eat",
            _state: PhantomData,
        }
    }
    pub const fn cleanse_by_divine_decree(self) -> RooftopSheet<Cleansed> {
        RooftopSheet {
            times_lowered: self.times_lowered,
            heavenly_voice: "What God hath cleansed, that call not thou common",
            _state: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorneliusHousehold {
    pub spirit_poured_on_gentiles: bool,
    pub baptized_in_water: bool,
}

impl CorneliusHousehold {
    pub const fn receive_gospel(_vision: &RooftopSheet<Cleansed>) -> Self {
        Self {
            spirit_poured_on_gentiles: true,
            baptized_in_water: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JerusalemCouncilDecree {
    pub saved_by_grace_alone: bool,
    pub yoke_removed: bool,
    pub guidelines: [&'static str; 4],
}

impl JerusalemCouncilDecree {
    pub const fn ratify() -> Self {
        Self {
            saved_by_grace_alone: true,
            yoke_removed: true,
            guidelines: [
                "No idols",
                "No fornication",
                "No things strangled",
                "No blood",
            ],
        }
    }
}

// --- Chapters 16-28: Philippian Jailer, Areopagus, 3 Journeys, Malta 276, Rome ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhilippianPrison {
    pub doors_opened: bool,
    pub prisoners_escaped: usize,
    pub jailer_saved: bool,
}

impl PhilippianPrison {
    pub const fn midnight_earthquake() -> Self {
        Self {
            doors_opened: true,
            prisoners_escaped: 0,
            jailer_saved: false,
        }
    }
    pub fn believe_on_lord_jesus(&mut self) -> &'static str {
        self.jailer_saved = true;
        "Believe on the Lord Jesus Christ, and thou shalt be saved, and thy house"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreopagusSpeech {
    pub altar_inscription: &'static str,
    pub resurrection_preached: bool,
}

impl AreopagusSpeech {
    pub const fn deliver_at_mars_hill() -> Self {
        Self {
            altar_inscription: "TO THE UNKNOWN GOD",
            resurrection_preached: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionaryJourney {
    First,
    Second,
    Third,
}

impl MissionaryJourney {
    pub const fn key_cities(self) -> &'static [&'static str] {
        match self {
            Self::First => &[
                "Antioch",
                "Cyprus",
                "Pisidian Antioch",
                "Iconium",
                "Lystra",
                "Derbe",
            ],
            Self::Second => &[
                "Philippi",
                "Thessalonica",
                "Berea",
                "Athens",
                "Corinth",
                "Ephesus",
            ],
            Self::Third => &[
                "Galatia",
                "Phrygia",
                "Ephesus",
                "Macedonia",
                "Troas",
                "Miletus",
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaltaShipwreck {
    pub total_souls: usize,
    pub souls_saved: usize,
    pub viper_shaken_off: bool,
}

impl MaltaShipwreck {
    pub const fn reach_malta_safely() -> Self {
        Self {
            total_souls: MALTA_SHIP_SOULS,
            souls_saved: MALTA_SHIP_SOULS,
            viper_shaken_off: true,
        }
    }
    pub const fn all_souls_spared(&self) -> bool {
        self.souls_saved == self.total_souls && self.total_souls == MALTA_SHIP_SOULS
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RomeMinistry {
    pub years: u8,
    pub unhindered: bool,
    pub message: &'static str,
}

impl RomeMinistry {
    pub const fn preach_unhindered(paul: &Paul<ApostleToGentiles>) -> Self {
        Self {
            years: 2,
            unhindered: paul.filled_with_holy_spirit && paul.chosen_vessel_for_gentiles,
            message: paul.preach_to_gentiles(),
        }
    }
}

pub fn execute() -> BookWitness {
    let final_scope = WitnessScope::Jerusalem
        .expand()
        .and_then(WitnessScope::expand)
        .and_then(WitnessScope::expand);
    let apostles = ApostolicCompany::choose_matthias();
    let babel_bytes = vec![0xFFu8, 0xFE, 0x80, 0xC3, 0x28];
    let babel_err = core::str::from_utf8(&babel_bytes);
    let Ok(pentecost_speech) = pentecost_reverse_babel(babel_err);
    let mut assembly = PentecostAssembly::upper_room();
    assembly.pour_out_spirit_and_baptize();

    let mut beggar = BeautifulGateBeggar::laid_at_gate();
    beggar.heal_in_jesus_name();
    let ananias = LandSaleOffering {
        sale_price: 100,
        brought: 60,
        claimed_full_price: true,
    };
    let stephen = StephenMartyrdom::witness_unto_death();
    let mut chariot = EthiopianChariot::reading_isaiah_53();
    chariot.philip_preaches_jesus();
    let eunuch_baptized = chariot.baptize_in_water();

    let paul = SaulOfTarsus::with_letters_from_high_priest()
        .encounter_risen_lord()
        .anointed_by_ananias();
    let sheet = RooftopSheet::lowered_at_joppa().cleanse_by_divine_decree();
    let cornelius = CorneliusHousehold::receive_gospel(&sheet);
    let decree = JerusalemCouncilDecree::ratify();
    let mut prison = PhilippianPrison::midnight_earthquake();
    let jailer_word = prison.believe_on_lord_jesus();
    let mars_hill = AreopagusSpeech::deliver_at_mars_hill();
    let malta = MaltaShipwreck::reach_malta_safely();
    let rome = RomeMinistry::preach_unhindered(&paul);

    let passed = final_scope.is_some_and(|s| s.label() == MISSION_SCOPES[3])
        && apostles.apostle_count == 12
        && apostles.twelfth_apostle == "Matthias"
        && babel_err.is_err()
        && pentecost_speech.contains("valid UTF-8")
        && assembly.cloven_tongues_of_fire
        && assembly.believers == 3_120
        && !beggar.lame
        && beggar.walking_and_leaping
        && beggar.silver_and_gold == 0
        && ananias.audit() == OfferingAudit::LiedToTheHolyGhost
        && SEVEN_DEACONS.contains(&"Stephen")
        && stephen.son_of_man_standing
        && eunuch_baptized
        && cornelius.spirit_poured_on_gentiles
        && decree.saved_by_grace_alone
        && decree.yoke_removed
        && prison.prisoners_escaped == 0
        && jailer_word.contains("Believe on the Lord Jesus Christ")
        && mars_hill.altar_inscription == "TO THE UNKNOWN GOD"
        && mars_hill.resurrection_preached
        && MissionaryJourney::First.key_cities().contains(&"Antioch")
        && MissionaryJourney::Second.key_cities().contains(&"Philippi")
        && MissionaryJourney::Third.key_cities().contains(&"Ephesus")
        && malta.all_souls_spared()
        && malta.viper_shaken_off
        && rome.years == 2
        && rome.unhindered;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn book_witness_verifies_acts() {
        let w = execute();
        amen!(w.passed);
        amen!(w.id, 44);
        amen!(w.name, "Acts");
        amen!(w.chapters_modeled, 28);
    }

    #[test]
    fn pentecost_babel_reversal_and_deceit_audit() {
        let confused = vec![0xFFu8, 0xFE, 0x80];
        let babel_err = core::str::from_utf8(&confused);
        amen!(babel_err.is_err());
        let Ok(healed) = pentecost_reverse_babel(babel_err);
        amen!(healed.contains("valid UTF-8"));
        let Ok(ok_speech) = pentecost_reverse_babel(Ok("Unified"));
        amen!(ok_speech.contains("valid UTF-8"));

        let deceit = LandSaleOffering {
            sale_price: 500,
            brought: 300,
            claimed_full_price: true,
        };
        let honest = LandSaleOffering {
            sale_price: 500,
            brought: 300,
            claimed_full_price: false,
        };
        amen!(deceit.audit(), OfferingAudit::LiedToTheHolyGhost);
        amen!(honest.audit(), OfferingAudit::AcceptedVoluntaryGift);
    }

    #[test]
    fn eunuch_damascus_road_malta_and_rome_invariants() {
        let mut chariot = EthiopianChariot::reading_isaiah_53();
        amen!(!chariot.baptize_in_water());
        chariot.philip_preaches_jesus();
        amen!(chariot.baptize_in_water());

        let saul = SaulOfTarsus::with_letters_from_high_priest();
        let blinded = saul.encounter_risen_lord();
        amen!(blinded.scales_on_eyes);
        amen!(blinded.days_without_sight, 3);
        let paul = blinded.anointed_by_ananias();
        amen!(paul.preach_to_gentiles().contains("Gentiles"));

        let malta = MaltaShipwreck::reach_malta_safely();
        amen!(malta.all_souls_spared());
        amen!(malta.souls_saved, 276);
        amen!(RomeMinistry::preach_unhindered(&paul).unhindered);
    }
}
