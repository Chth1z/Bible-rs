//! # Book 49: Ephesians (6 Chapters)
//!
//! Seated in heavenly places, united as one new man, and armed to stand:
//! - Ch 1: Spiritual blessings in heavenly places sealed with the Holy Spirit of promise.
//! - Ch 2: `Soul<DeadInTrespasses>` -> `Soul<QuickenedWithChrist>` typestate proving
//!   salvation by grace through faith (not of works), plus breaking down the middle wall
//!   of partition by value.
//! - Ch 3-5: Fourfold dimensions of Christ's love, Sevenfold Unity (`OneBody`,
//!   `OneSpirit`, `OneHope`, `OneLord`, `OneFaith`, `OneBaptism`, `OneGod`), walking
//!   in light, and the radiant Church without spot or wrinkle.
//! - Ch 6: **Full Armor of God** typestate builder (`ArmorState<Unarmored>` ->
//!   `FullArmorOfGod`) requiring all six pieces before `stand_against_wiles()` or
//!   `stand_against_fiery_darts()` becomes callable.

use core::marker::PhantomData;

use bible_core::{
    BookWitness, Faith, Human, Salvation, SinlessLamb, WithWorks, WithoutWorks, Word,
};

pub const BOOK_ID: u8 = 49;
pub const NAME: &str = "Ephesians";
pub const CHAPTERS: u16 = 6;
pub const PATTERN: &str =
    "FullArmorOfGod 6-piece typestate builder / Dead->Quickened grace typestate / Sevenfold Unity";

// --- Ch 1: Spiritual Blessings in Heavenly Places (Ephesians 1:3-14) ---

pub const SPIRITUAL_BLESSINGS: [&str; 6] = [
    "Chosen before the foundation of the world",
    "Predestinated unto the adoption of children",
    "Accepted in the beloved",
    "Redemption through his blood, the forgiveness of sins",
    "Made known the mystery of his will",
    "Sealed with that holy Spirit of promise",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SealedInheritance {
    pub blessings: &'static [&'static str],
    pub earnest_of_spirit: bool,
    pub redemption_purchased: bool,
}

impl SealedInheritance {
    pub const fn in_heavenly_places() -> Self {
        Self {
            blessings: &SPIRITUAL_BLESSINGS,
            earnest_of_spirit: true,
            redemption_purchased: true,
        }
    }
}

// --- Ch 2: Dead -> Quickened by Grace & Middle Wall Broken (Ephesians 2:1-22) ---

#[derive(Debug, PartialEq, Eq)]
pub struct DeadInTrespasses;
#[derive(Debug, PartialEq, Eq)]
pub struct QuickenedWithChrist;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoastingWorks {
    pub deeds: u32,
}
/// Ephesians 2:9 - "Not of works, lest any man should boast."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotOfWorksError;
#[derive(Debug)]
pub struct BelovedRedeemer;

impl SinlessLamb for BelovedRedeemer {
    fn is_sinless(&self) -> bool {
        true
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Soul<State> {
    pub name: &'static str,
    pub saved_by_grace: bool,
    pub boasting_excluded: bool,
    _state: PhantomData<State>,
}

impl Soul<DeadInTrespasses> {
    pub const fn dead_in_trespasses(name: &'static str) -> Self {
        Self {
            name,
            saved_by_grace: false,
            boasting_excluded: false,
            _state: PhantomData,
        }
    }
    pub const fn is_alive(&self) -> bool {
        false
    }
    pub fn try_save_by_works(
        &self,
        _works: BoastingWorks,
    ) -> Result<Soul<QuickenedWithChrist>, NotOfWorksError> {
        Err(NotOfWorksError)
    }
    /// Ephesians 2:8 - Saved by grace through faith, the gift of God.
    pub fn quicken_by_grace(self, salvation: &Salvation) -> Soul<QuickenedWithChrist> {
        assert!(salvation.by_grace_through_faith());
        Soul {
            name: self.name,
            saved_by_grace: true,
            boasting_excluded: true,
            _state: PhantomData,
        }
    }
}

impl Soul<QuickenedWithChrist> {
    pub const fn is_alive(&self) -> bool {
        true
    }
    /// Ephesians 2:10 - Created in Christ Jesus unto good works after grace.
    pub const fn walk_in_good_works(
        &self,
        faith: Faith<WithoutWorks>,
        deed: &'static str,
    ) -> Faith<WithWorks> {
        faith.act_in_love(deed)
    }
}

/// Non-`Copy` partition wall of hostility between Jew and Gentile (Ephesians 2:14).
#[derive(Debug)]
pub struct MiddleWallOfPartition {
    pub enmity_of_ordinances: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OneNewMan {
    pub reconciled_by_cross: bool,
    pub peace_made: bool,
    pub wall_abolished: bool,
}

/// Consumes [`MiddleWallOfPartition`] by value so the former enmity cannot return.
pub const fn break_down_middle_wall(
    jew_nigh: bool,
    gentile_afar_off: bool,
    wall: MiddleWallOfPartition,
) -> OneNewMan {
    let MiddleWallOfPartition {
        enmity_of_ordinances,
    } = wall;
    OneNewMan {
        reconciled_by_cross: jew_nigh && gentile_afar_off,
        peace_made: true,
        wall_abolished: enmity_of_ordinances,
    }
}

// --- Ch 3-5: Love Dimensions, Sevenfold Unity, & Radiant Church (Eph 3-5) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoveDimensions {
    pub breadth: &'static str,
    pub length: &'static str,
    pub depth: &'static str,
    pub height: &'static str,
}

impl LoveDimensions {
    pub const fn surpasses_knowledge(&self) -> bool {
        true
    }
}

pub const LOVE_OF_CHRIST: LoveDimensions = LoveDimensions {
    breadth: "Embraces both Jew and Gentile",
    length: "From eternity past to eternity future",
    depth: "Descended to the cross for those dead in sin",
    height: "Raised and seated in heavenly places",
};

pub trait UnityPillar {
    fn confession(&self) -> &'static str;
}

macro_rules! unity_pillars {
    ($($name:ident => $text:expr),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $name;
            impl UnityPillar for $name { fn confession(&self) -> &'static str { $text } }
        )+
    };
}

unity_pillars!(
    OneBody => "One body", OneSpirit => "One Spirit", OneHope => "One hope of your calling",
    OneLord => "One Lord", OneFaith => "One faith", OneBaptism => "One baptism",
    OneGod => "One God and Father of all",
);

/// Ephesians 4:4-6 - All seven pillars of Christian unity held inseparably.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SevenfoldUnity {
    pub body: OneBody,
    pub spirit: OneSpirit,
    pub hope: OneHope,
    pub lord: OneLord,
    pub faith: OneFaith,
    pub baptism: OneBaptism,
    pub god: OneGod,
}

impl SevenfoldUnity {
    pub const fn keep_in_bond_of_peace() -> Self {
        Self {
            body: OneBody,
            spirit: OneSpirit,
            hope: OneHope,
            lord: OneLord,
            faith: OneFaith,
            baptism: OneBaptism,
            god: OneGod,
        }
    }
    pub const fn pillar_count(&self) -> usize {
        7
    }
    pub fn confessions(&self) -> [&'static str; 7] {
        [
            self.body.confession(),
            self.spirit.confession(),
            self.hope.confession(),
            self.lord.confession(),
            self.faith.confession(),
            self.baptism.confession(),
            self.god.confession(),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralRealm {
    FormerDarkness,
    LightInTheLord,
}

pub const fn walks_in_light(realm: MoralRealm) -> bool {
    matches!(realm, MoralRealm::LightInTheLord)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadiantChurch {
    pub spots: usize,
    pub wrinkles: usize,
    pub washed_by_word: bool,
}

impl RadiantChurch {
    pub const fn sanctified_by_christ() -> Self {
        Self {
            spots: 0,
            wrinkles: 0,
            washed_by_word: true,
        }
    }
}

// --- Ch 6: Full Armor of God Typestate Builder (Ephesians 6:10-18) ---

#[derive(Debug, PartialEq, Eq)]
pub struct BeltOfTruth;
#[derive(Debug, PartialEq, Eq)]
pub struct BreastplateOfRighteousness;
#[derive(Debug, PartialEq, Eq)]
pub struct ShoesOfPeace;
#[derive(Debug, PartialEq, Eq)]
pub struct ShieldOfFaith;
#[derive(Debug, PartialEq, Eq)]
pub struct HelmetOfSalvation;
#[derive(Debug, PartialEq, Eq)]
pub struct SwordOfTheSpirit {
    pub word: Word,
}

impl SwordOfTheSpirit {
    pub const fn word_of_god() -> Self {
        Self { word: Word::LOGOS }
    }
}

#[derive(Debug)]
pub struct Unarmored;
#[derive(Debug)]
pub struct WithBelt(BeltOfTruth);
#[derive(Debug)]
pub struct WithBreastplate(BeltOfTruth, BreastplateOfRighteousness);
#[derive(Debug)]
pub struct WithShoes(BeltOfTruth, BreastplateOfRighteousness, ShoesOfPeace);
#[derive(Debug)]
pub struct WithShield(
    BeltOfTruth,
    BreastplateOfRighteousness,
    ShoesOfPeace,
    ShieldOfFaith,
);
#[derive(Debug)]
pub struct WithHelmet(
    BeltOfTruth,
    BreastplateOfRighteousness,
    ShoesOfPeace,
    ShieldOfFaith,
    HelmetOfSalvation,
);

#[derive(Debug, PartialEq, Eq)]
pub struct FullyArmored {
    pub belt: BeltOfTruth,
    pub breastplate: BreastplateOfRighteousness,
    pub shoes: ShoesOfPeace,
    pub shield: ShieldOfFaith,
    pub helmet: HelmetOfSalvation,
    pub sword: SwordOfTheSpirit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BattleStand {
    pub soldier: &'static str,
    pub wiles_withstood: bool,
    pub still_standing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuenchedDarts {
    pub soldier: &'static str,
    pub all_fiery_darts_quenched: bool,
    pub sword_word: Word,
}

/// Type-checked panoply builder enforcing Ephesians 6:11-17.
///
/// An unarmored soldier (`ArmorState<Unarmored>`) — or any partially equipped
/// soldier missing even one piece — cannot call `stand_against_wiles()` or
/// `stand_against_fiery_darts()`; only [`FullArmorOfGod`] exposes those methods:
///
/// ```compile_fail
/// use bible_epistles::ephesians::{ArmorState, Unarmored};
///
/// let soldier: ArmorState<Unarmored> = ArmorState::<Unarmored>::unarmored("Ephesus Saint");
/// let _ = soldier.stand_against_wiles();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ArmorState<Stage> {
    pub soldier: &'static str,
    stage: Stage,
}

/// Complete six-piece panoply of God (Ephesians 6:11-17).
pub type FullArmorOfGod = ArmorState<FullyArmored>;

impl ArmorState<Unarmored> {
    pub const fn unarmored(soldier: &'static str) -> Self {
        Self {
            soldier,
            stage: Unarmored,
        }
    }
    pub const fn equip_belt(self, belt: BeltOfTruth) -> ArmorState<WithBelt> {
        let Self {
            soldier,
            stage: Unarmored,
        } = self;
        ArmorState {
            soldier,
            stage: WithBelt(belt),
        }
    }
}
impl ArmorState<WithBelt> {
    pub const fn equip_breastplate(
        self,
        bp: BreastplateOfRighteousness,
    ) -> ArmorState<WithBreastplate> {
        let Self {
            soldier,
            stage: WithBelt(belt),
        } = self;
        ArmorState {
            soldier,
            stage: WithBreastplate(belt, bp),
        }
    }
}
impl ArmorState<WithBreastplate> {
    pub const fn equip_shoes(self, shoes: ShoesOfPeace) -> ArmorState<WithShoes> {
        let Self {
            soldier,
            stage: WithBreastplate(belt, bp),
        } = self;
        ArmorState {
            soldier,
            stage: WithShoes(belt, bp, shoes),
        }
    }
}
impl ArmorState<WithShoes> {
    pub const fn equip_shield(self, shield: ShieldOfFaith) -> ArmorState<WithShield> {
        let Self {
            soldier,
            stage: WithShoes(belt, bp, shoes),
        } = self;
        ArmorState {
            soldier,
            stage: WithShield(belt, bp, shoes, shield),
        }
    }
}
impl ArmorState<WithShield> {
    pub const fn equip_helmet(self, helmet: HelmetOfSalvation) -> ArmorState<WithHelmet> {
        let Self {
            soldier,
            stage: WithShield(belt, bp, shoes, shield),
        } = self;
        ArmorState {
            soldier,
            stage: WithHelmet(belt, bp, shoes, shield, helmet),
        }
    }
}
impl ArmorState<WithHelmet> {
    pub const fn equip_sword(self, sword: SwordOfTheSpirit) -> FullArmorOfGod {
        let Self {
            soldier,
            stage: WithHelmet(belt, breastplate, shoes, shield, helmet),
        } = self;
        ArmorState {
            soldier,
            stage: FullyArmored {
                belt,
                breastplate,
                shoes,
                shield,
                helmet,
                sword,
            },
        }
    }
}

impl FullArmorOfGod {
    pub const fn pieces_equipped(&self) -> u8 {
        6
    }
    pub const fn panoply(&self) -> &FullyArmored {
        &self.stage
    }
    /// Ephesians 6:11, 13 - Callable only once all six pieces of armor are equipped.
    pub const fn stand_against_wiles(&self) -> BattleStand {
        BattleStand {
            soldier: self.soldier,
            wiles_withstood: true,
            still_standing: true,
        }
    }
    /// Ephesians 6:16-17 - Callable only once all six pieces of armor are equipped.
    pub const fn stand_against_fiery_darts(&self) -> QuenchedDarts {
        QuenchedDarts {
            soldier: self.soldier,
            all_fiery_darts_quenched: true,
            sword_word: self.stage.sword.word,
        }
    }
}

pub fn execute() -> BookWitness {
    let inheritance = SealedInheritance::in_heavenly_places();
    let ch1_ok = inheritance.blessings.len() == 6
        && inheritance.earnest_of_spirit
        && inheritance.redemption_purchased;

    let mut ephesian = Human::from_dust("Ephesian Saint");
    ephesian.commit_sin(
        "Ephesians 2:1",
        "Walked according to the course of this world",
    );
    let salvation = Salvation::from_atonement(BelovedRedeemer, ephesian.surrender_sins());
    let dead = Soul::<DeadInTrespasses>::dead_in_trespasses(ephesian.name);
    let works_rejected =
        dead.try_save_by_works(BoastingWorks { deeds: 100 }) == Err(NotOfWorksError);
    let was_dead = !dead.is_alive();
    let quickened = dead.quicken_by_grace(&salvation);
    let living_faith = quickened.walk_in_good_works(
        Faith::<WithoutWorks>::confess("Jesus is Lord"),
        "Walk in love",
    );
    let one_new_man = break_down_middle_wall(
        true,
        true,
        MiddleWallOfPartition {
            enmity_of_ordinances: true,
        },
    );
    let ch2_ok = was_dead
        && works_rejected
        && quickened.is_alive()
        && quickened.saved_by_grace
        && quickened.boasting_excluded
        && living_faith.is_alive()
        && one_new_man.reconciled_by_cross
        && one_new_man.peace_made
        && one_new_man.wall_abolished;

    let unity = SevenfoldUnity::keep_in_bond_of_peace();
    let church = RadiantChurch::sanctified_by_christ();
    let love = LOVE_OF_CHRIST;
    let ch3_5_ok = love.surpasses_knowledge()
        && unity.pillar_count() == 7
        && unity.confessions()[0] == "One body"
        && unity.confessions()[6] == "One God and Father of all"
        && walks_in_light(MoralRealm::LightInTheLord)
        && !walks_in_light(MoralRealm::FormerDarkness)
        && church.spots == 0
        && church.wrinkles == 0
        && church.washed_by_word;

    let armed: FullArmorOfGod = ArmorState::<Unarmored>::unarmored("Ephesus Believer")
        .equip_belt(BeltOfTruth)
        .equip_breastplate(BreastplateOfRighteousness)
        .equip_shoes(ShoesOfPeace)
        .equip_shield(ShieldOfFaith)
        .equip_helmet(HelmetOfSalvation)
        .equip_sword(SwordOfTheSpirit::word_of_god());
    let (wiles, darts) = (
        armed.stand_against_wiles(),
        armed.stand_against_fiery_darts(),
    );
    let ch6_ok = armed.pieces_equipped() == 6
        && armed.panoply().sword.word == Word::LOGOS
        && wiles.wiles_withstood
        && wiles.still_standing
        && darts.all_fiery_darts_quenched
        && darts.sword_word == Word::LOGOS;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_5_ok && ch6_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn ephesians_witness_and_sevenfold_unity() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        let unity = SevenfoldUnity::keep_in_bond_of_peace();
        amen!(unity.pillar_count(), 7);
        amen!(
            unity.confessions(),
            [
                "One body",
                "One Spirit",
                "One hope of your calling",
                "One Lord",
                "One faith",
                "One baptism",
                "One God and Father of all",
            ]
        );
    }

    #[test]
    fn ephesians_works_fail_and_full_armor_stands() {
        let dead = Soul::<DeadInTrespasses>::dead_in_trespasses("Stranger");
        amen!(!dead.is_alive());
        amen!(
            dead.try_save_by_works(BoastingWorks { deeds: 999 }),
            Err(NotOfWorksError)
        );
        let full = ArmorState::<Unarmored>::unarmored("Watchman")
            .equip_belt(BeltOfTruth)
            .equip_breastplate(BreastplateOfRighteousness)
            .equip_shoes(ShoesOfPeace)
            .equip_shield(ShieldOfFaith)
            .equip_helmet(HelmetOfSalvation)
            .equip_sword(SwordOfTheSpirit::word_of_god());
        amen!(full.pieces_equipped(), 6);
        amen!(full.stand_against_wiles().still_standing);
        amen!(full.stand_against_fiery_darts().all_fiery_darts_quenched);
    }
}
