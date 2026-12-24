//! # Book 46: 1 Corinthians (16 Chapters)
//!
//! Order, unity, love, and resurrection hope for the church at Corinth:
//! - Ch 1-4: Custom [`Ord`] reversal where the foolishness of the Cross outranks all worldly wisdom,
//!   plus planting & watering where only God gives the increase.
//! - Ch 11: Lord's Supper remembrance linked to `bible_core::Covenant<NewCovenantPromise>`.
//! - Ch 12: [`BodyOfChrist`] trait-object polymorphism (`Vec<Box<dyn BodyPart>>`: [`Eye`], [`Ear`],
//!   [`Hand`], [`Foot`]) where no member can say "I have no need of thee".
//! - Ch 13: Love Supremacy Multiplier ([`gift_value_with_love`]), all 15 attributes of Charity
//!   ([`LOVE_ATTRIBUTES`]), and the enduring triad where charity is greatest.
//! - Ch 15-16: Resurrection typestate (`Perishable -> Imperishable`) stripping death of its sting.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;

use bible_core::{BookWitness, Covenant, NewCovenantPromise};

pub const BOOK_ID: u8 = 46;
pub const NAME: &str = "1 Corinthians";
pub const CHAPTERS: u16 = 16;
pub const PATTERN: &str = "Cross custom Ord / BodyOfChrist Box<dyn BodyPart> / Ch 13 Love weight / Ch 15 Resurrection typestate";

/// 1 Corinthians 13:4-7 — All 15 canonical attributes of Charity (Love).
pub const LOVE_ATTRIBUTES: [&str; 15] = [
    "Suffereth long",
    "Is kind",
    "Envieth not",
    "Vaunteth not itself",
    "Is not puffed up",
    "Doth not behave itself unseemly",
    "Seeketh not her own",
    "Is not easily provoked",
    "Thinketh no evil",
    "Rejoiceth not in iniquity",
    "Rejoiceth in the truth",
    "Beareth all things",
    "Believeth all things",
    "Hopeth all things",
    "Endureth all things",
];

/// 1 Corinthians 16:13-14 — Watchful closing charge to the Corinthian assembly.
pub const WATCHFUL_CHARGE: &str = "Let all your things be done with charity.";

// --- Ch 1-4: Foolishness of the Cross & God Gives the Increase ---

/// 1 Corinthians 1:18-25 — Custom [`Ord`] proving the foolishness of God is wiser than men.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WisdomMeasure {
    Worldly(u64),
    FoolishnessOfCross,
}

impl Ord for WisdomMeasure {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::FoolishnessOfCross, Self::FoolishnessOfCross) => Ordering::Equal,
            (Self::FoolishnessOfCross, Self::Worldly(_)) => Ordering::Greater,
            (Self::Worldly(_), Self::FoolishnessOfCross) => Ordering::Less,
            (Self::Worldly(a), Self::Worldly(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for WisdomMeasure {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 1 Corinthians 3:6-7 — "I have planted, Apollos watered; but God gave the increase."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApostolicHarvest {
    pub planter: &'static str,
    pub waterer: &'static str,
    pub human_boast: u32,
    pub increase_from_god: u32,
}

pub const fn cultivate_assembly(
    planted: bool,
    watered: bool,
    god_gives_increase: bool,
) -> ApostolicHarvest {
    let increase = if planted && watered && god_gives_increase {
        100
    } else if (planted || watered) && god_gives_increase {
        30
    } else {
        0
    };
    ApostolicHarvest {
        planter: "Paul",
        waterer: "Apollos",
        human_boast: 0,
        increase_from_god: increase,
    }
}

/// 1 Corinthians 3:11-15 — Every builder's work is tested by fire upon the lone foundation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingMaterial {
    GoldSilverPreciousStones,
    WoodHayStubble,
}

impl BuildingMaterial {
    pub const fn endures_fire(self) -> bool {
        matches!(self, Self::GoldSilverPreciousStones)
    }
}

// --- Ch 11: Lord's Supper Remembrance ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupperError {
    UnexaminedHeart,
    DivisiveAssembly,
}

/// 1 Corinthians 11:23-29 — Breaking bread and drinking the New Covenant cup in remembrance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LordsSupper {
    pub bread_broken: bool,
    pub cup: Covenant<NewCovenantPromise>,
    pub proclamation: &'static str,
}

impl LordsSupper {
    pub const fn partake(self_examined: bool, discerning_body: bool) -> Result<Self, SupperError> {
        if !self_examined {
            return Err(SupperError::UnexaminedHeart);
        }
        if !discerning_body {
            return Err(SupperError::DivisiveAssembly);
        }
        Ok(Self {
            bread_broken: true,
            cup: Covenant::establish("1 Corinthians 11:25", "New Testament in my blood"),
            proclamation: "Ye do shew the Lord's death till he come",
        })
    }
}

// --- Ch 12: BodyOfChrist Trait-Object Polymorphism ---

/// 1 Corinthians 12:14-27 — Distinct members united in one Spirit-indwelt body.
pub trait BodyPart {
    fn member_name(&self) -> &'static str;
    fn function(&self) -> &'static str;

    /// 1 Corinthians 12:21 — No member can say to another, "I have no need of thee."
    fn can_say_no_need_of(&self, other: &dyn BodyPart) -> bool {
        let _fellow_member = other.member_name();
        false
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Eye;
#[derive(Debug, Clone, Copy, Default)]
pub struct Ear;
#[derive(Debug, Clone, Copy, Default)]
pub struct Hand;
#[derive(Debug, Clone, Copy, Default)]
pub struct Foot;

impl BodyPart for Eye {
    fn member_name(&self) -> &'static str {
        "Eye"
    }
    fn function(&self) -> &'static str {
        "Seeing"
    }
}
impl BodyPart for Ear {
    fn member_name(&self) -> &'static str {
        "Ear"
    }
    fn function(&self) -> &'static str {
        "Hearing"
    }
}
impl BodyPart for Hand {
    fn member_name(&self) -> &'static str {
        "Hand"
    }
    fn function(&self) -> &'static str {
        "Serving"
    }
}
impl BodyPart for Foot {
    fn member_name(&self) -> &'static str {
        "Foot"
    }
    fn function(&self) -> &'static str {
        "Walking"
    }
}

/// 1 Corinthians 12:12-27 — Heterogeneous polymorphism via `Vec<Box<dyn BodyPart>>`.
#[derive(Default)]
pub struct BodyOfChrist {
    members: Vec<Box<dyn BodyPart>>,
}

impl BodyOfChrist {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_member(&mut self, member: Box<dyn BodyPart>) {
        self.members.push(member);
    }
    pub fn len(&self) -> usize {
        self.members.len()
    }
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn unified_assembly() -> Self {
        let mut body = Self::new();
        body.add_member(Box::new(Eye));
        body.add_member(Box::new(Ear));
        body.add_member(Box::new(Hand));
        body.add_member(Box::new(Foot));
        body
    }

    /// Verifies 1 Cor 12:21 across every ordered pair of members in the body.
    pub fn any_member_dispensable(&self) -> bool {
        for member in &self.members {
            for other in &self.members {
                if member.can_say_no_need_of(other.as_ref()) {
                    return true;
                }
            }
        }
        false
    }

    pub fn functions(&self) -> Vec<&'static str> {
        self.members.iter().map(|m| m.function()).collect()
    }

    /// 1 Corinthians 12:26 — When one member suffers, all members suffer with it.
    pub fn members_suffering_together(&self, afflicted_index: usize) -> usize {
        if afflicted_index < self.members.len() {
            self.members.len()
        } else {
            0
        }
    }
}

// --- Ch 13: Love Supremacy Multiplier & Enduring Triad ---

/// 1 Corinthians 13:1-3 — Spiritual gifts, prophecy, knowledge, and sacrifice equal 0 without love.
pub const fn gift_value_with_love(val: u64, has_love: bool) -> u64 {
    if has_love { val } else { 0 }
}

/// 1 Corinthians 13:13 — "Faith, hope, charity, these three; but the greatest of these is charity."
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AbidingVirtue {
    Faith = 1,
    Hope = 2,
    Charity = 3,
}

impl AbidingVirtue {
    pub const ALL: [Self; 3] = [Self::Faith, Self::Hope, Self::Charity];
    pub const fn greatest() -> Self {
        Self::Charity
    }
}

// --- Ch 15: Resurrection Kernel (Perishable Sown -> Imperishable Raised) ---

#[derive(Debug, PartialEq, Eq)]
pub struct Perishable;
#[derive(Debug, PartialEq, Eq)]
pub struct Imperishable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResurrectionError {
    ChristNotRaisedFaithIsVain,
}

/// 1 Corinthians 15:42-57 — Sown in corruption, raised in incorruption; death loses its sting.
#[derive(Debug, PartialEq, Eq)]
pub struct ResurrectionBody<State> {
    pub state_description: &'static str,
    pub mortal: bool,
    _state: PhantomData<State>,
}

impl ResurrectionBody<Perishable> {
    pub const fn sow_natural_body() -> Self {
        Self {
            state_description: "Sown in corruption, dishonour, and weakness",
            mortal: true,
            _state: PhantomData,
        }
    }

    /// 1 Corinthians 15:20, 42-54 — Consumes the perishable seed and raises an imperishable body.
    pub fn raise_at_last_trump(
        self,
        christ_firstfruits_risen: bool,
    ) -> Result<ResurrectionBody<Imperishable>, ResurrectionError> {
        if !christ_firstfruits_risen {
            return Err(ResurrectionError::ChristNotRaisedFaithIsVain);
        }
        Ok(ResurrectionBody {
            state_description: "Raised in incorruption, glory, and power",
            mortal: false,
            _state: PhantomData,
        })
    }
}

impl ResurrectionBody<Imperishable> {
    /// 1 Corinthians 15:55 — "O death, where is thy sting? O grave, where is thy victory?"
    pub const fn death_sting(&self) -> Option<&'static str> {
        None
    }
    pub const fn death_swallowed_in_victory(&self) -> bool {
        !self.mortal
    }
}

pub fn execute() -> BookWitness {
    let cross_confounds = WisdomMeasure::FoolishnessOfCross > WisdomMeasure::Worldly(u64::MAX);
    let harvest = cultivate_assembly(true, true, true);
    let supper_ok = LordsSupper::partake(true, true)
        .is_ok_and(|s| s.bread_broken && s.cup.reference == "1 Corinthians 11:25")
        && LordsSupper::partake(false, true) == Err(SupperError::UnexaminedHeart);

    let body = BodyOfChrist::unified_assembly();
    let body_ok = body.len() == 4
        && !body.is_empty()
        && !body.any_member_dispensable()
        && body.functions() == ["Seeing", "Hearing", "Serving", "Walking"]
        && body.members_suffering_together(0) == 4;

    let love_ok = gift_value_with_love(10_000, false) == 0
        && gift_value_with_love(10_000, true) == 10_000
        && LOVE_ATTRIBUTES.len() == 15
        && AbidingVirtue::greatest() > AbidingVirtue::Hope
        && AbidingVirtue::greatest() > AbidingVirtue::Faith;

    let vain = ResurrectionBody::sow_natural_body().raise_at_last_trump(false)
        == Err(ResurrectionError::ChristNotRaisedFaithIsVain);
    let raised = ResurrectionBody::sow_natural_body()
        .raise_at_last_trump(true)
        .expect("Christ is risen from the dead, the firstfruits");

    let passed = cross_confounds
        && harvest.human_boast == 0
        && harvest.increase_from_god == 100
        && cultivate_assembly(true, true, false).increase_from_god == 0
        && BuildingMaterial::GoldSilverPreciousStones.endures_fire()
        && !BuildingMaterial::WoodHayStubble.endures_fire()
        && supper_ok
        && body_ok
        && love_ok
        && vain
        && raised.death_sting().is_none()
        && raised.death_swallowed_in_victory();
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_corinthians_witness_and_love_supremacy_verify() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(LOVE_ATTRIBUTES.len(), 15);
        amen!(LOVE_ATTRIBUTES[0], "Suffereth long");
        amen!(LOVE_ATTRIBUTES[14], "Endureth all things");
        amen!(gift_value_with_love(u64::MAX, false), 0);
        amen!(gift_value_with_love(777, true), 777);
        amen!(AbidingVirtue::ALL.len(), 3);
        amen!(AbidingVirtue::greatest(), AbidingVirtue::Charity);
        amen!(WATCHFUL_CHARGE, "Let all your things be done with charity.");
    }

    #[test]
    fn cross_wisdom_body_supper_and_resurrection_edge_cases() {
        amen!(WisdomMeasure::FoolishnessOfCross > WisdomMeasure::Worldly(u64::MAX));
        amen!(WisdomMeasure::Worldly(10) < WisdomMeasure::Worldly(20));
        amen!(cultivate_assembly(false, false, true).increase_from_god, 0);
        amen!(cultivate_assembly(true, false, true).increase_from_god, 30);
        amen!(
            LordsSupper::partake(true, false),
            Err(SupperError::DivisiveAssembly)
        );

        let empty_body = BodyOfChrist::new();
        amen!(empty_body.is_empty());
        amen!(empty_body.members_suffering_together(0), 0);
        let (eye, ear, hand, foot) = (Eye, Ear, Hand, Foot);
        amen!(!eye.can_say_no_need_of(&hand));
        amen!(!ear.can_say_no_need_of(&eye));
        amen!(!hand.can_say_no_need_of(&foot));

        let raised = ResurrectionBody::sow_natural_body()
            .raise_at_last_trump(true)
            .expect("imperishable");
        amen!(raised.death_sting(), None);
        amen!(!raised.mortal);
    }
}
