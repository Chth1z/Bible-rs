//! # Book 13: 1 Chronicles (`Divrei HaYamim I`, 29 Chapters)
//!
//! Genealogy from Adam to the Exile and the Prayer of Jabez (Ch 1-9);
//! David's reign, Levitical Ark transfer protocol, Davidic Covenant, Levitical
//! musicians (Asaph, Heman, Jeduthun), and Ornan's threshingfloor (Ch 10-21);
//! `const` Temple blueprints handed from Warrior-King David to Man-of-Rest
//! Solomon and willing-heart stewardship offerings (Ch 22-29).

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Covenant, DavidicThrone, Prophecy};

pub const BOOK_ID: u8 = 13;
pub const NAME: &str = "1 Chronicles";
pub const CHAPTERS: u16 = 29;
pub const PATTERN: &str = "Lineage Iterator / Jabez petition / Levitical Ark protocol / 24-course Choir / const Temple blueprints / Willing-heart stewardship";

/// 1 Chronicles 16:34 - The enduring refrain appointed before the Ark.
pub const LEVITICAL_CHORUS: &str =
    "Give thanks unto the LORD; for he is good; for his mercy endureth for ever";

/// 1 Chronicles 29:14 - David's stewardship doxology over the Temple offerings.
pub const DAVID_DOXOLOGY: &str = "All things come of thee, and of thine own have we given thee";

// --- Ch 1-9: Genealogy from Adam to Exile & the Prayer of Jabez ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineageEra {
    Primeval,
    Patriarchs,
    TribeOfJudah,
    RoyalHouseOfDavid,
    ExilicRemnant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineageNode {
    pub name: &'static str,
    pub ancestor: Option<&'static str>,
    pub era: LineageEra,
    pub chapter: u8,
}

impl LineageNode {
    const fn link(
        name: &'static str,
        ancestor: Option<&'static str>,
        era: LineageEra,
        chapter: u8,
    ) -> Self {
        Self {
            name,
            ancestor,
            era,
            chapter,
        }
    }
}

/// 1 Chronicles 1-3 - Continuous covenant thread from Adam through David to Zerubbabel.
pub const ADAM_TO_EXILE_LINEAGE: [LineageNode; 15] = [
    LineageNode::link("Adam", None, LineageEra::Primeval, 1),
    LineageNode::link("Seth", Some("Adam"), LineageEra::Primeval, 1),
    LineageNode::link("Noah", Some("Seth"), LineageEra::Primeval, 1),
    LineageNode::link("Shem", Some("Noah"), LineageEra::Primeval, 1),
    LineageNode::link("Abraham", Some("Shem"), LineageEra::Patriarchs, 1),
    LineageNode::link("Isaac", Some("Abraham"), LineageEra::Patriarchs, 1),
    LineageNode::link("Israel", Some("Isaac"), LineageEra::Patriarchs, 1),
    LineageNode::link("Judah", Some("Israel"), LineageEra::TribeOfJudah, 2),
    LineageNode::link("Perez", Some("Judah"), LineageEra::TribeOfJudah, 2),
    LineageNode::link("Boaz", Some("Perez"), LineageEra::TribeOfJudah, 2),
    LineageNode::link("Jesse", Some("Boaz"), LineageEra::TribeOfJudah, 2),
    LineageNode::link("David", Some("Jesse"), LineageEra::RoyalHouseOfDavid, 2),
    LineageNode::link("Solomon", Some("David"), LineageEra::RoyalHouseOfDavid, 3),
    LineageNode::link("Jeconiah", Some("Solomon"), LineageEra::ExilicRemnant, 3),
    LineageNode::link("Zerubbabel", Some("Jeconiah"), LineageEra::ExilicRemnant, 3),
];

/// Zero-allocation iterator traversing the Chronicler's lineage from Adam to Exile.
#[derive(Debug, Clone, Copy, Default)]
pub struct LineageCursor {
    index: usize,
}

impl LineageCursor {
    pub const fn from_adam() -> Self {
        Self { index: 0 }
    }
}

impl Iterator for LineageCursor {
    type Item = LineageNode;
    fn next(&mut self) -> Option<Self::Item> {
        let node = *ADAM_TO_EXILE_LINEAGE.get(self.index)?;
        self.index += 1;
        Some(node)
    }
}

/// Verifies every link in the Adam-to-Exile lineage chains cleanly from its ancestor.
pub fn verify_unbroken_lineage() -> bool {
    let mut prev_name: Option<&'static str> = None;
    let mut count = 0usize;
    for node in LineageCursor::from_adam() {
        if node.ancestor != prev_name {
            return false;
        }
        prev_name = Some(node.name);
        count += 1;
    }
    count == ADAM_TO_EXILE_LINEAGE.len() && prev_name == Some("Zerubbabel")
}

/// 1 Chronicles 4:9-10 - Jabez ("born in sorrow") petitions the God of Israel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JabezPetition {
    pub bless_indeed: bool,
    pub enlarge_coast: bool,
    pub hand_with_me: bool,
    pub keep_from_evil: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JabezBlessing {
    pub honourable_above_brethren: bool,
    pub grief_averted: bool,
    pub reference: &'static str,
}

impl JabezPetition {
    pub const fn complete() -> Self {
        Self {
            bless_indeed: true,
            enlarge_coast: true,
            hand_with_me: true,
            keep_from_evil: true,
        }
    }

    pub const fn pray(self) -> Result<JabezBlessing, &'static str> {
        if self.bless_indeed && self.enlarge_coast && self.hand_with_me && self.keep_from_evil {
            Ok(JabezBlessing {
                honourable_above_brethren: true,
                grief_averted: true,
                reference: "1 Chronicles 4:10",
            })
        } else {
            Err("1 Chronicles 4:10 - Prayer of Jabez requires all four covenant petitions")
        }
    }
}

// --- Ch 10-21: Mighty Men, Ark Protocol, Levitical Choir, Davidic Covenant, Ornan ---

/// 1 Chronicles 11:17-19 - Water drawn from Bethlehem's well at peril of the Three's lives.
#[derive(Debug, PartialEq, Eq)]
pub struct BethlehemWater {
    pub fetched_by: &'static str,
    pub hazarded_lives: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PouredDrinkOffering {
    pub offered_to_lord: bool,
    pub drunk_by_david: bool,
}

impl BethlehemWater {
    pub const fn pour_out_unto_lord(self) -> PouredDrinkOffering {
        PouredDrinkOffering {
            offered_to_lord: self.hazarded_lives,
            drunk_by_david: false,
        }
    }
}

/// 1 Chronicles 13 & 15 - Contrasting Philistine ox cart with ordained Levitical poles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArkTransportMode {
    NewOxCart,
    LeviticalShouldersWithPoles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArkTransitError {
    UnlawfulCartAtPerezUzza,
    UnsanctifiedBearers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArkEnthronedInZion {
    pub bearers: &'static str,
    pub reference: &'static str,
}

pub const fn transfer_ark_to_zion(
    mode: ArkTransportMode,
    levites_sanctified: bool,
) -> Result<ArkEnthronedInZion, ArkTransitError> {
    match mode {
        ArkTransportMode::NewOxCart => Err(ArkTransitError::UnlawfulCartAtPerezUzza),
        ArkTransportMode::LeviticalShouldersWithPoles => {
            if !levites_sanctified {
                return Err(ArkTransitError::UnsanctifiedBearers);
            }
            Ok(ArkEnthronedInZion {
                bearers: "Sanctified sons of Kohath bearing staves on shoulders",
                reference: "1 Chronicles 15:15",
            })
        }
    }
}

/// 1 Chronicles 15-16 & 25 - Levitical music guilds under Asaph, Heman, and Jeduthun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicianChief {
    Asaph,
    Heman,
    Jeduthun,
}

impl MusicianChief {
    pub const ALL: [Self; 3] = [Self::Asaph, Self::Heman, Self::Jeduthun];

    pub const fn tribe_branch(self) -> &'static str {
        match self {
            Self::Asaph => "Gershom",
            Self::Heman => "Kohath",
            Self::Jeduthun => "Merari",
        }
    }

    pub const fn instruments(self) -> &'static str {
        match self {
            Self::Asaph => "Cymbals of brass",
            Self::Heman => "Cymbals and prophesying horns",
            Self::Jeduthun => "Harps and psalteries",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeviticalChoir {
    pub courses: u16,
    pub musicians_per_course: u16,
}

impl LeviticalChoir {
    /// 1 Chronicles 25:7 - 24 rotating courses of 12 trained singers = 288 musicians.
    pub const DAVIDIC_ORDER: Self = Self {
        courses: 24,
        musicians_per_course: 12,
    };

    pub const fn total_trained_singers(&self) -> u16 {
        self.courses * self.musicians_per_course
    }
}

/// 1 Chronicles 17:11-14 - Nathan's oracle establishing David's eternal throne.
pub const fn establish_davidic_covenant() -> (Covenant<DavidicThrone>, Prophecy<DavidicThrone>) {
    (
        Covenant::establish("1 Chronicles 17:14", "Throne established for evermore"),
        Prophecy::issue(
            "1 Chronicles 17:11-12",
            "I will raise up thy seed after thee; he shall build me an house",
        ),
    )
}

/// 1 Chronicles 21:24-25 - David insists on paying full weight for Ornan's threshingfloor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleMountSite {
    pub location: &'static str,
    pub shekels_of_gold_paid: u16,
}

pub const fn purchase_ornan_threshingfloor(
    gold_shekels_offered: u16,
) -> Result<TempleMountSite, &'static str> {
    if gold_shekels_offered == 0 {
        return Err("1 Chronicles 21:24 - I will not offer burnt offerings without cost");
    }
    if gold_shekels_offered < 600 {
        return Err("1 Chronicles 21:25 - Full weight of 600 shekels of gold required");
    }
    Ok(TempleMountSite {
        location: "Threshingfloor of Ornan on Mount Moriah",
        shekels_of_gold_paid: gold_shekels_offered,
    })
}

// --- Ch 22-29: `const` Temple Blueprints & Willing-Heart Offerings ---

/// 1 Chronicles 28:11-19 - Compile-time immutable Temple pattern given by the Spirit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleBlueprint {
    pub porch_and_houses: bool,
    pub mercy_seat_place: bool,
    pub golden_cherubim_chariot: bool,
    pub gold_talents_prepared: u32,
    pub silver_talents_prepared: u32,
}

pub const TEMPLE_BLUEPRINT: TempleBlueprint = TempleBlueprint {
    porch_and_houses: true,
    mercy_seat_place: true,
    golden_cherubim_chariot: true,
    gold_talents_prepared: 100_000,
    silver_talents_prepared: 1_000_000,
};

#[derive(Debug)]
pub struct WarriorKing;
#[derive(Debug)]
pub struct ManOfRest;

/// Typestate enforcing 1 Chronicles 22:8-9 & 28:3-6: David prepares the `const` blueprint,
/// but only Solomon (`ManOfRest`) may authorize construction.
///
/// Attempting to authorize construction directly as `WarriorKing` fails to compile:
/// ```compile_fail
/// use bible_history::first_chronicles::{
///     purchase_ornan_threshingfloor, BlueprintCustody, WarriorKing, TEMPLE_BLUEPRINT,
/// };
///
/// let site = purchase_ornan_threshingfloor(600).unwrap();
/// let david_plans = BlueprintCustody::<WarriorKing>::received_by_david(&TEMPLE_BLUEPRINT);
/// let _charter = david_plans.authorize_construction(site);
/// ```
#[derive(Debug)]
pub struct BlueprintCustody<Custodian> {
    pub blueprint: &'static TempleBlueprint,
    pub custodian_name: &'static str,
    _custodian: PhantomData<Custodian>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstructionCharter {
    pub builder: &'static str,
    pub site: TempleMountSite,
    pub blueprint: &'static TempleBlueprint,
}

impl BlueprintCustody<WarriorKing> {
    pub const fn received_by_david(blueprint: &'static TempleBlueprint) -> Self {
        Self {
            blueprint,
            custodian_name: "David",
            _custodian: PhantomData,
        }
    }

    /// 1 Chronicles 28:11 - David hands the exact Spirit-given pattern to Solomon.
    pub const fn hand_to_solomon(self) -> BlueprintCustody<ManOfRest> {
        BlueprintCustody {
            blueprint: self.blueprint,
            custodian_name: "Solomon",
            _custodian: PhantomData,
        }
    }
}

impl BlueprintCustody<ManOfRest> {
    pub const fn authorize_construction(self, site: TempleMountSite) -> ConstructionCharter {
        ConstructionCharter {
            builder: self.custodian_name,
            site,
            blueprint: self.blueprint,
        }
    }
}

/// 1 Chronicles 29:11-16 - All wealth originates from the Creator's eternal treasury.
#[derive(Debug, PartialEq, Eq)]
pub struct SovereignTreasury {
    pub owner: &'static str,
}

pub static SOVEREIGN_TREASURY: SovereignTreasury = SovereignTreasury {
    owner: "LORD God of Israel",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WillingOffering {
    pub donor: &'static str,
    pub gold_talents: u32,
    pub silver_talents: u32,
    pub willing_heart: bool,
    source: &'static SovereignTreasury,
}

impl WillingOffering {
    pub const fn from_sovereign_hand(
        donor: &'static str,
        gold_talents: u32,
        silver_talents: u32,
        willing_heart: bool,
    ) -> Self {
        Self {
            donor,
            gold_talents,
            silver_talents,
            willing_heart,
            source: &SOVEREIGN_TREASURY,
        }
    }

    pub fn derived_from_god(&self) -> bool {
        core::ptr::eq(self.source, &SOVEREIGN_TREASURY)
    }
}

#[derive(Debug, Default)]
pub struct StewardshipLedger {
    offerings: Vec<WillingOffering>,
}

impl StewardshipLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn receive(&mut self, offering: WillingOffering) -> Result<(), &'static str> {
        if !offering.willing_heart {
            return Err("1 Chronicles 29:9 - Offering must come with a perfect and willing heart");
        }
        self.offerings.push(offering);
        Ok(())
    }

    pub fn total_gold_talents(&self) -> u32 {
        self.offerings.iter().map(|o| o.gold_talents).sum()
    }

    pub fn total_silver_talents(&self) -> u32 {
        self.offerings.iter().map(|o| o.silver_talents).sum()
    }

    pub fn all_returned_from_sovereign(&self) -> bool {
        !self.offerings.is_empty() && self.offerings.iter().all(WillingOffering::derived_from_god)
    }
}

pub fn execute() -> BookWitness {
    let lineage_ok = verify_unbroken_lineage()
        && LineageCursor::from_adam().any(|n| n.name == "David")
        && LineageCursor::from_adam().any(|n| n.name == "Zerubbabel");
    let jabez_ok = JabezPetition::complete()
        .pray()
        .is_ok_and(|b| b.honourable_above_brethren && b.grief_averted);
    let drink = BethlehemWater {
        fetched_by: "The Three",
        hazarded_lives: true,
    }
    .pour_out_unto_lord();
    let mighty_men_ok = drink.offered_to_lord && !drink.drunk_by_david;
    let ark_ok = transfer_ark_to_zion(ArkTransportMode::NewOxCart, true)
        == Err(ArkTransitError::UnlawfulCartAtPerezUzza)
        && transfer_ark_to_zion(ArkTransportMode::LeviticalShouldersWithPoles, true).is_ok();
    let choir_ok = MusicianChief::ALL.map(MusicianChief::tribe_branch)
        == ["Gershom", "Kohath", "Merari"]
        && LeviticalChoir::DAVIDIC_ORDER.total_trained_singers() == 288
        && LEVITICAL_CHORUS.contains("mercy endureth for ever");
    let (covenant, throne_prophecy) = establish_davidic_covenant();
    let fulfilled_son = throne_prophecy.fulfill("2 Chronicles 6:10 / Luke 1:32-33");
    let covenant_ok = covenant.reference == "1 Chronicles 17:14"
        && fulfilled_son.issued_at == "1 Chronicles 17:11-12";
    let blueprint_ok = purchase_ornan_threshingfloor(0).is_err()
        && purchase_ornan_threshingfloor(600).is_ok_and(|site| {
            let charter = BlueprintCustody::<WarriorKing>::received_by_david(&TEMPLE_BLUEPRINT)
                .hand_to_solomon()
                .authorize_construction(site);
            charter.builder == "Solomon"
                && charter.site.shekels_of_gold_paid == 600
                && charter.blueprint.golden_cherubim_chariot
        });
    let mut ledger = StewardshipLedger::new();
    let stewardship_ok = ledger
        .receive(WillingOffering::from_sovereign_hand(
            "David", 3_000, 7_000, true,
        ))
        .is_ok()
        && ledger
            .receive(WillingOffering::from_sovereign_hand(
                "Chief Fathers",
                5_000,
                10_000,
                true,
            ))
            .is_ok()
        && ledger.total_gold_talents() == 8_000
        && ledger.total_silver_talents() == 17_000
        && ledger.all_returned_from_sovereign()
        && DAVID_DOXOLOGY.contains("of thine own have we given thee");

    let passed = lineage_ok
        && jabez_ok
        && mighty_men_ok
        && ark_ok
        && choir_ok
        && covenant_ok
        && blueprint_ok
        && stewardship_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_chronicles_witness_and_lineage() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        let names: Vec<&'static str> = LineageCursor::from_adam().map(|n| n.name).collect();
        amen!(names.first().copied(), Some("Adam"));
        amen!(names.last().copied(), Some("Zerubbabel"));
        amen!(verify_unbroken_lineage());
    }

    #[test]
    fn jabez_ark_protocol_and_stewardship_edge_cases() {
        let incomplete = JabezPetition {
            hand_with_me: false,
            ..JabezPetition::complete()
        };
        amen!(incomplete.pray().is_err());
        amen!(
            transfer_ark_to_zion(ArkTransportMode::NewOxCart, true),
            Err(ArkTransitError::UnlawfulCartAtPerezUzza)
        );
        amen!(
            transfer_ark_to_zion(ArkTransportMode::LeviticalShouldersWithPoles, false),
            Err(ArkTransitError::UnsanctifiedBearers)
        );
        amen!(purchase_ornan_threshingfloor(0).is_err());
        amen!(purchase_ornan_threshingfloor(599).is_err());
        amen!(purchase_ornan_threshingfloor(600).is_ok());

        let mut ledger = StewardshipLedger::new();
        let reluctant = WillingOffering::from_sovereign_hand("Reluctant", 10, 10, false);
        amen!(ledger.receive(reluctant).is_err());
        amen!(!ledger.all_returned_from_sovereign());
    }
}
