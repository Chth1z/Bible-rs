//! # Book 40: Gospel According to Matthew (28 Chapters)
//!
//! Gospel of the Messianic King: `3 x 14 = 42` genealogy, incarnation prophecy
//! fulfillments, Magi gifts & flight to Egypt, Jordan baptism & Scripture temptation
//! rebuttals, Sermon on the Mount (8 Beatitudes, Salt & Light, Lord's Prayer, Rock vs
//! Sand typestate), all 7 Kingdom Parables, `FiveLoavesTwoFish` `Iterator` (5,000 +
//! 12 baskets), Peter's confession & Transfiguration, Olivet parables, and Great Commission.

use core::marker::PhantomData;

use bible_core::{
    BethlehemRuler, BookWitness, Covenant, DavidicThrone, ElijahForerunner, Prophecy, Trinity,
    VirginBirth, Word,
};

pub const BOOK_ID: u8 = 40;
pub const NAME: &str = "Matthew";
pub const CHAPTERS: u16 = 28;
pub const PATTERN: &str = "FiveLoavesTwoFish Iterator (5,000 + 12 baskets) / Nativity prophecy fulfillment / Rock vs Sand typestate / 7 Kingdom Parables";
pub const BEATITUDES_COUNT: usize = 8;
pub const KINGDOM_PARABLE_COUNT: usize = 7;
pub const GREAT_COMMISSION: &str = "Go ye therefore, and teach all nations (Matthew 28:19)";

// --- Ch 1-2: 3 x 14 = 42 Genealogy, Incarnation Prophecies, Magi, & Flight to Egypt ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GenealogyEpoch {
    pub from: &'static str,
    pub to: &'static str,
    pub generations: u8,
}

/// Matthew 1:17 — Three symmetric epochs of fourteen generations (`3 x 14 = 42`).
pub const GENEALOGY_EPOCHS: [GenealogyEpoch; 3] = [
    GenealogyEpoch {
        from: "Abraham",
        to: "David",
        generations: 14,
    },
    GenealogyEpoch {
        from: "David",
        to: "Babylon",
        generations: 14,
    },
    GenealogyEpoch {
        from: "Babylon",
        to: "Christ",
        generations: 14,
    },
];
pub const fn total_generations() -> u8 {
    GENEALOGY_EPOCHS[0].generations
        + GENEALOGY_EPOCHS[1].generations
        + GENEALOGY_EPOCHS[2].generations
}
const _: () = assert!(total_generations() == 42);

/// Cross-Bible proof bundle fulfilling Old Testament nativity & forerunner promises.
#[derive(Debug, PartialEq, Eq)]
pub struct NativityFulfillment {
    pub virgin_birth: bible_core::Fulfilled<bible_core::VirginBirth>,
    pub bethlehem_ruler: bible_core::Fulfilled<bible_core::BethlehemRuler>,
    pub davidic_heir: bible_core::Covenant<bible_core::DavidicThrone>,
    pub elijah_forerunner: bible_core::Fulfilled<bible_core::ElijahForerunner>,
}

/// Matthew 1:22-23, 2:5-6, 11:14 — Consumes OT prophecies by value into fulfilled tokens.
pub const fn fulfill_incarnation_prophecies(
    virgin: bible_core::Prophecy<bible_core::VirginBirth>,
    bethlehem: bible_core::Prophecy<bible_core::BethlehemRuler>,
    davidic: bible_core::Covenant<bible_core::DavidicThrone>,
    elijah: bible_core::Prophecy<bible_core::ElijahForerunner>,
) -> NativityFulfillment {
    NativityFulfillment {
        virgin_birth: virgin.fulfill("Matthew 1:22-23"),
        bethlehem_ruler: bethlehem.fulfill("Matthew 2:5-6"),
        davidic_heir: davidic,
        elijah_forerunner: elijah.fulfill("Matthew 11:14"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagiGift {
    Gold,
    Frankincense,
    Myrrh,
}
impl MagiGift {
    pub const ALL: [Self; 3] = [Self::Gold, Self::Frankincense, Self::Myrrh];
    pub const fn signifies(self) -> &'static str {
        match self {
            Self::Gold => "Kingship of the Messiah",
            Self::Frankincense => "Deity and Priesthood",
            Self::Myrrh => "Sacrificial Burial",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolyFamilyLocation {
    Bethlehem,
    Egypt,
    Nazareth,
}
impl HolyFamilyLocation {
    pub const fn flee_herod(self) -> Self {
        match self {
            Self::Bethlehem => Self::Egypt,
            other => other,
        }
    }
    pub const fn return_after_herod(self) -> Self {
        match self {
            Self::Egypt => Self::Nazareth,
            other => other,
        }
    }
}

// --- Ch 3-4: Jordan Baptism & Three Wilderness Temptations ---
#[derive(Debug, Clone, Copy)]
pub struct JordanBaptism {
    pub trinity: Trinity,
    pub spirit_like_dove: bool,
    pub voice_from_heaven: &'static str,
}
pub const JORDAN_BAPTISM: JordanBaptism = JordanBaptism {
    trinity: Trinity::eternal(),
    spirit_like_dove: true,
    voice_from_heaven: "This is my beloved Son, in whom I am well pleased",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Temptation {
    StonesToBread,
    TemplePinnacle,
    KingdomsOfWorld,
}

/// Matthew 4:4, 7, 10 — Every wilderness temptation is overcome purely by Scripture (`Word`).
pub const fn rebut_with_scripture(temptation: Temptation) -> Word {
    match temptation {
        Temptation::StonesToBread => {
            Word("It is written, Man shall not live by bread alone (Deut 8:3)")
        }
        Temptation::TemplePinnacle => {
            Word("It is written again, Thou shalt not tempt the Lord thy God (Deut 6:16)")
        }
        Temptation::KingdomsOfWorld => {
            Word("It is written, Thou shalt worship the Lord thy God (Deut 6:13)")
        }
    }
}

// --- Ch 5-7: Sermon on the Mount — 8 Beatitudes, Salt & Light, Lord's Prayer, Rock Typestate ---

pub const BEATITUDES: [(&str, &str); BEATITUDES_COUNT] = [
    ("The poor in spirit", "Theirs is the kingdom of heaven"),
    ("They that mourn", "They shall be comforted"),
    ("The meek", "They shall inherit the earth"),
    (
        "They which hunger and thirst after righteousness",
        "They shall be filled",
    ),
    ("The merciful", "They shall obtain mercy"),
    ("The pure in heart", "They shall see God"),
    (
        "The peacemakers",
        "They shall be called the children of God",
    ),
    (
        "They which are persecuted for righteousness' sake",
        "Theirs is the kingdom of heaven",
    ),
];

pub const LORDS_PRAYER_PETITIONS: [&str; 6] = [
    "Hallowed be thy name",
    "Thy kingdom come",
    "Thy will be done in earth, as it is in heaven",
    "Give us this day our daily bread",
    "Forgive us our debts, as we forgive our debtors",
    "Lead us not into temptation, but deliver us from evil",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaltAndLight {
    pub savor_retained: bool,
    pub on_lampstand: bool,
}

impl SaltAndLight {
    pub const fn illuminates_world(&self) -> bool {
        self.savor_retained && self.on_lampstand
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnRock;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnSand;

/// Matthew 7:24-27 — Typestate house built either [`OnRock`] or [`OnSand`].
///
/// Only a wise house founded [`OnRock`] can call `stand_eternal_storm()`.
/// Attempting to invoke it on `BuiltHouse<OnSand>` fails to compile:
///
/// ```compile_fail
/// use bible_synoptics::matthew::{BuiltHouse, OnSand};
///
/// let foolish: BuiltHouse<OnSand> = BuiltHouse::hear_without_doing("Foolish Builder");
/// let _stood = foolish.stand_eternal_storm();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltHouse<Foundation> {
    pub builder: &'static str,
    _foundation: PhantomData<Foundation>,
}

impl BuiltHouse<OnRock> {
    pub const fn hear_and_do(builder: &'static str) -> Self {
        Self {
            builder,
            _foundation: PhantomData,
        }
    }
    pub const fn stand_eternal_storm(&self) -> bool {
        true
    }
}

impl BuiltHouse<OnSand> {
    pub const fn hear_without_doing(builder: &'static str) -> Self {
        Self {
            builder,
            _foundation: PhantomData,
        }
    }
    pub const fn fall_in_storm(self) -> &'static str {
        "Great was the fall of it (Matthew 7:27)"
    }
}

// --- Ch 13: All Seven Kingdom Parables ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoodHarvest {
    ThirtyFold = 30,
    SixtyFold = 60,
    HundredFold = 100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Soil {
    Wayside,
    Stony,
    Thorny,
    GoodGround(GoodHarvest),
}

impl Soil {
    pub const fn harvest_yield(self) -> u8 {
        match self {
            Self::Wayside | Self::Stony | Self::Thorny => 0,
            Self::GoodGround(fold) => fold as u8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KingdomParable {
    Sower(Soil),
    WheatAndTares {
        wait_until_harvest: bool,
    },
    MustardSeed {
        smallest_seed_to_tree: bool,
    },
    Leaven {
        measures_of_meal: u8,
    },
    HiddenTreasure {
        sold_all: bool,
    },
    PearlOfGreatPrice {
        sold_all: bool,
    },
    Dragnet {
        good_kept: usize,
        bad_cast_away: usize,
    },
}

impl KingdomParable {
    pub const fn reveals_kingdom(&self) -> bool {
        match *self {
            Self::Sower(soil) => soil.harvest_yield() >= 30,
            Self::WheatAndTares { wait_until_harvest } => wait_until_harvest,
            Self::MustardSeed {
                smallest_seed_to_tree,
            } => smallest_seed_to_tree,
            Self::Leaven { measures_of_meal } => measures_of_meal == 3,
            Self::HiddenTreasure { sold_all } | Self::PearlOfGreatPrice { sold_all } => sold_all,
            Self::Dragnet { good_kept, .. } => good_kept > 0,
        }
    }
}

// --- Ch 14: FiveLoavesTwoFish Exact Iterator (5,000 Fed + 12 Leftover Baskets) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loaf;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fish;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MealPortion {
    pub person_index: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftoverBasket {
    pub basket_no: u8,
}

/// Matthew 14:17-20 — Exact `Iterator` feeding 5,000 and yielding 12 full leftover baskets.
#[derive(Debug)]
pub struct FiveLoavesTwoFish {
    _loaves: [Loaf; 5],
    _fish: [Fish; 2],
    fed_so_far: usize,
    crowd_size: usize,
}

impl FiveLoavesTwoFish {
    pub const fn bless(loaves: [Loaf; 5], fish: [Fish; 2], crowd_size: usize) -> Self {
        Self {
            _loaves: loaves,
            _fish: fish,
            fed_so_far: 0,
            crowd_size,
        }
    }
    pub const fn fed_count(&self) -> usize {
        self.fed_so_far
    }
    pub fn gather_leftovers(self) -> [LeftoverBasket; 12] {
        core::array::from_fn(|i| LeftoverBasket {
            basket_no: (i + 1) as u8,
        })
    }
}

impl Iterator for FiveLoavesTwoFish {
    type Item = MealPortion;
    fn next(&mut self) -> Option<Self::Item> {
        if self.fed_so_far < self.crowd_size {
            self.fed_so_far += 1;
            Some(MealPortion {
                person_index: self.fed_so_far,
            })
        } else {
            None
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.crowd_size.saturating_sub(self.fed_so_far);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for FiveLoavesTwoFish {}

// --- Ch 16-17, 25-28: Confession, Transfiguration, Olivet Parables, & Great Commission ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeysOfTheKingdom {
    pub bearer: &'static str,
    pub rock_confession: &'static str,
}
pub fn confess_christ(bearer: &'static str, confession: &'static str) -> Option<KeysOfTheKingdom> {
    (confession == "Thou art the Christ, the Son of the living God").then_some(KeysOfTheKingdom {
        bearer,
        rock_confession: confession,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfiguration {
    pub apostles: [&'static str; 3],
    pub law_and_prophets: [&'static str; 2],
    pub voice_command: &'static str,
}
pub const TRANSFIGURATION: Transfiguration = Transfiguration {
    apostles: ["Peter", "James", "John"],
    law_and_prophets: ["Moses", "Elijah"],
    voice_command: "This is my beloved Son, in whom I am well pleased; hear ye him",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Virgin {
    pub has_extra_oil: bool,
}
pub fn admit_to_wedding_feast(virgins: &[Virgin; 10]) -> (usize, usize) {
    let wise = virgins.iter().filter(|v| v.has_extra_oil).count();
    (wise, virgins.len() - wise)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServantVerdict {
    WellDoneGoodAndFaithful(u8),
    WickedAndSlothful,
}
pub const fn audit_talents(entrusted: u8, returned: u8) -> ServantVerdict {
    if returned > entrusted {
        ServantVerdict::WellDoneGoodAndFaithful(returned)
    } else {
        ServantVerdict::WickedAndSlothful
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalDivision {
    RightHandSheep,
    LeftHandGoats,
}
pub const fn judge_nations(served_the_least: bool) -> FinalDivision {
    if served_the_least {
        FinalDivision::RightHandSheep
    } else {
        FinalDivision::LeftHandGoats
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GethsemanePrayer {
    pub cup_accepted: bool,
    pub submission: &'static str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyTomb {
    pub stone_rolled_away: bool,
    pub body_present: Option<&'static str>,
    pub angel_declaration: &'static str,
}
#[derive(Debug, Clone, Copy)]
pub struct GreatCommission {
    pub mandate: &'static str,
    pub baptize_in: Trinity,
    pub presence_promise: &'static str,
}
pub const GREAT_COMMISSION_MANDATE: GreatCommission = GreatCommission {
    mandate: GREAT_COMMISSION,
    baptize_in: Trinity::eternal(),
    presence_promise: "Lo, I am with you alway, even unto the end of the world",
};

pub fn execute() -> BookWitness {
    let nativity = fulfill_incarnation_prophecies(
        Prophecy::<VirginBirth>::issue("Isaiah 7:14", "A virgin shall conceive"),
        Prophecy::<BethlehemRuler>::issue("Micah 5:2", "Out of Bethlehem shall he come"),
        Covenant::<DavidicThrone>::establish("2 Samuel 7:16", "Eternal throne"),
        Prophecy::<ElijahForerunner>::issue("Malachi 4:5", "Behold, I will send you Elijah"),
    );
    let ch1_2_ok = total_generations() == 42
        && nativity.virgin_birth.fulfilled_at == "Matthew 1:22-23"
        && nativity.bethlehem_ruler.fulfilled_at == "Matthew 2:5-6"
        && nativity.davidic_heir.reference == "2 Samuel 7:16"
        && nativity.elijah_forerunner.fulfilled_at == "Matthew 11:14"
        && MagiGift::ALL.contains(&MagiGift::Myrrh)
        && MagiGift::Gold.signifies() == "Kingship of the Messiah"
        && HolyFamilyLocation::Bethlehem
            .flee_herod()
            .return_after_herod()
            == HolyFamilyLocation::Nazareth;

    let ch3_4_ok = JORDAN_BAPTISM.spirit_like_dove
        && JORDAN_BAPTISM.voice_from_heaven.contains("beloved Son")
        && rebut_with_scripture(Temptation::StonesToBread)
            .0
            .contains("bread alone")
        && rebut_with_scripture(Temptation::TemplePinnacle)
            .0
            .contains("not tempt")
        && rebut_with_scripture(Temptation::KingdomsOfWorld)
            .0
            .contains("worship");

    let salt = SaltAndLight {
        savor_retained: true,
        on_lampstand: true,
    };
    let ch5_7_ok = BEATITUDES[0].0 == "The poor in spirit"
        && BEATITUDES[7].1 == "Theirs is the kingdom of heaven"
        && LORDS_PRAYER_PETITIONS[3].contains("daily bread")
        && salt.illuminates_world()
        && BuiltHouse::hear_and_do("Wise Builder").stand_eternal_storm()
        && BuiltHouse::hear_without_doing("Foolish Builder")
            .fall_in_storm()
            .contains("Matthew 7:27");

    let parables = [
        KingdomParable::Sower(Soil::GoodGround(GoodHarvest::HundredFold)),
        KingdomParable::WheatAndTares {
            wait_until_harvest: true,
        },
        KingdomParable::MustardSeed {
            smallest_seed_to_tree: true,
        },
        KingdomParable::Leaven {
            measures_of_meal: 3,
        },
        KingdomParable::HiddenTreasure { sold_all: true },
        KingdomParable::PearlOfGreatPrice { sold_all: true },
        KingdomParable::Dragnet {
            good_kept: 153,
            bad_cast_away: 12,
        },
    ];
    let ch13_ok = parables.len() == KINGDOM_PARABLE_COUNT
        && parables.iter().all(KingdomParable::reveals_kingdom)
        && Soil::Wayside.harvest_yield() == 0
        && Soil::Stony.harvest_yield() == 0
        && Soil::Thorny.harvest_yield() == 0
        && Soil::GoodGround(GoodHarvest::ThirtyFold).harvest_yield() == 30
        && Soil::GoodGround(GoodHarvest::SixtyFold).harvest_yield() == 60;

    let mut meal = FiveLoavesTwoFish::bless([Loaf; 5], [Fish; 2], 5_000);
    let fed = meal.by_ref().count();
    let baskets = meal.gather_leftovers();
    let ch14_ok = fed == 5_000 && baskets.len() == 12 && baskets[11].basket_no == 12;

    let keys = confess_christ(
        "Simon Peter",
        "Thou art the Christ, the Son of the living God",
    );
    let ch16_17_ok = keys.is_some_and(|k| k.bearer == "Simon Peter")
        && TRANSFIGURATION.law_and_prophets == ["Moses", "Elijah"];

    let virgins: [Virgin; 10] = core::array::from_fn(|i| Virgin {
        has_extra_oil: i < 5,
    });
    let ch25_ok = admit_to_wedding_feast(&virgins) == (5, 5)
        && audit_talents(5, 10) == ServantVerdict::WellDoneGoodAndFaithful(10)
        && audit_talents(2, 4) == ServantVerdict::WellDoneGoodAndFaithful(4)
        && audit_talents(1, 1) == ServantVerdict::WickedAndSlothful
        && judge_nations(true) == FinalDivision::RightHandSheep
        && judge_nations(false) == FinalDivision::LeftHandGoats;

    let gethsemane = GethsemanePrayer {
        cup_accepted: true,
        submission: "Not as I will, but as thou wilt",
    };
    let tomb = EmptyTomb {
        stone_rolled_away: true,
        body_present: None,
        angel_declaration: "He is risen",
    };
    let ch26_28_ok = gethsemane.cup_accepted
        && tomb.stone_rolled_away
        && tomb.body_present.is_none()
        && GREAT_COMMISSION_MANDATE.mandate == GREAT_COMMISSION
        && GREAT_COMMISSION_MANDATE
            .presence_promise
            .contains("I am with you alway");

    let passed = ch1_2_ok
        && ch3_4_ok
        && ch5_7_ok
        && ch13_ok
        && ch14_ok
        && ch16_17_ok
        && ch25_ok
        && ch26_28_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn matthew_witness_and_feeding_five_thousand_verify() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        let mut meal = FiveLoavesTwoFish::bless([Loaf; 5], [Fish; 2], 5_000);
        amen!(meal.len(), 5_000);
        amen!(meal.next().expect("first").person_index, 1);
        amen!(meal.by_ref().count(), 4_999);
        amen!(meal.fed_count(), 5_000);
        amen!(meal.next(), None);
        let baskets = meal.gather_leftovers();
        amen!(baskets[0].basket_no, 1);
        amen!(baskets[11].basket_no, 12);
    }

    #[test]
    fn matthew_negative_and_edge_cases() {
        let tasteless = SaltAndLight {
            savor_retained: false,
            on_lampstand: true,
        };
        amen!(!tasteless.illuminates_world());
        amen!(confess_christ("Crowd", "Elias or Jeremias").is_none());
        amen!(!KingdomParable::Sower(Soil::Thorny).reveals_kingdom());
        amen!(!KingdomParable::HiddenTreasure { sold_all: false }.reveals_kingdom());
        amen!(audit_talents(1, 0), ServantVerdict::WickedAndSlothful);
        amen!(
            HolyFamilyLocation::Nazareth.flee_herod(),
            HolyFamilyLocation::Nazareth
        );
    }
}
