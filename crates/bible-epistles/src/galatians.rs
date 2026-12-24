//! # Book 48: Galatians (6 Chapters)
//!
//! The Magna Carta of Christian liberty:
//! - Ch 1-2: Single immutable Gospel (`NoOtherGospel`), justification by faith alone
//!   (`TryFrom<WorksOfLaw>` always fails), and union with the crucified Christ.
//! - Ch 3-4: Abrahamic promise, Law as `Paidagogos` (Schoolmaster) bringing us to
//!   Christ, erasure of Jew/Greek, bond/free, male/female partitions in `OneInChrist`,
//!   and adoption as heirs crying "Abba, Father".
//! - Ch 5: Standing fast in liberty and the singular nine-facet `FRUIT_OF_THE_SPIRIT`
//!   ("against such there is no law").
//! - Ch 6: Bearing one another's burdens and sowing to the Spirit.

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{AbrahamicPromise, BookWitness, Covenant, Human, Salvation, SinlessLamb};

pub const BOOK_ID: u8 = 48;
pub const NAME: &str = "Galatians";
pub const CHAPTERS: u16 = 6;
pub const PATTERN: &str = "Immutable Gospel / Paidagogos typestate / Singular 9-facet Fruit of the Spirit / Sowing to the Spirit";

// --- Ch 1: Immutability of the Single Gospel (Galatians 1:4-9) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gospel {
    pub proclamation: &'static str,
    pub reference: &'static str,
}

pub static THE_GOSPEL: Gospel = Gospel {
    proclamation: "Christ gave himself for our sins to deliver us from this present evil world",
    reference: "Galatians 1:4",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Messenger {
    ApostlePaul,
    AngelFromHeaven,
    Judaizer,
}

/// Galatians 1:7-9 - Returned whenever any messenger alters [`THE_GOSPEL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoOtherGospel {
    pub preacher: Messenger,
    pub alteration: &'static str,
    pub anathema: bool,
}

pub fn verify_gospel(
    preacher: Messenger,
    candidate: &Gospel,
) -> Result<&'static Gospel, NoOtherGospel> {
    if candidate == &THE_GOSPEL {
        Ok(&THE_GOSPEL)
    } else {
        Err(NoOtherGospel {
            preacher,
            alteration: candidate.proclamation,
            anathema: true,
        })
    }
}

// --- Ch 2: Justification by Faith & Crucified with Christ (Galatians 2:16-20) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorksOfLaw {
    pub observances: u32,
}

/// Galatians 2:16 - By the works of the law shall no flesh be justified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoFleshJustifiedByLaw;

#[derive(Debug)]
pub struct ChristCrucified;

impl SinlessLamb for ChristCrucified {
    fn is_sinless(&self) -> bool {
        true
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct JustificationByFaith {
    pub believer: &'static str,
    pub christ_lives_within: bool,
    pub sins_forgiven: usize,
}

impl TryFrom<WorksOfLaw> for JustificationByFaith {
    type Error = NoFleshJustifiedByLaw;
    fn try_from(_works: WorksOfLaw) -> Result<Self, Self::Error> {
        Err(NoFleshJustifiedByLaw)
    }
}

impl JustificationByFaith {
    /// Galatians 2:20 - "I am crucified with Christ: nevertheless I live; yet not I,
    /// but Christ liveth in me."
    pub fn crucify_with_christ(human: &Human, salvation: &Salvation) -> Self {
        assert!(salvation.by_grace_through_faith());
        Self {
            believer: human.name,
            christ_lives_within: true,
            sins_forgiven: salvation.sins_forgiven(),
        }
    }
}

// --- Ch 3-4: Paidagogos Typestate, Oneness in Christ, & Adoption (Gal 3:24-4:7) ---

#[derive(Debug)]
pub struct UnderPaidagogos;
#[derive(Debug)]
pub struct InChrist;

/// Galatians 3:24-25 - The Law acting as `Paidagogos` (Schoolmaster) until Christ.
#[derive(Debug)]
pub struct Paidagogos<State> {
    pub disciple: &'static str,
    pub precepts_guarded: u16,
    _state: PhantomData<State>,
}

impl Paidagogos<UnderPaidagogos> {
    pub const fn guard_until_faith(disciple: &'static str, precepts_guarded: u16) -> Self {
        Self {
            disciple,
            precepts_guarded,
            _state: PhantomData,
        }
    }
    pub const fn is_under_schoolmaster(&self) -> bool {
        true
    }
    pub const fn bring_to_christ(
        self,
        _promise: Covenant<AbrahamicPromise>,
    ) -> Paidagogos<InChrist> {
        Paidagogos {
            disciple: self.disciple,
            precepts_guarded: self.precepts_guarded,
            _state: PhantomData,
        }
    }
}

impl Paidagogos<InChrist> {
    pub const fn is_under_schoolmaster(&self) -> bool {
        false
    }
    pub const fn heir_according_to_promise(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ethnicity {
    Jew,
    Greek,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialStation {
    Bond,
    Free,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sex {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarthlyDistinction {
    pub ethnicity: Ethnicity,
    pub station: SocialStation,
    pub sex: Sex,
}

/// Galatians 3:28 - "Neither Jew nor Greek, neither bond nor free, neither male
/// nor female: for ye are all one in Christ Jesus."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OneInChrist {
    pub clothed_with_christ: bool,
}

impl From<EarthlyDistinction> for OneInChrist {
    fn from(_distinction: EarthlyDistinction) -> Self {
        Self {
            clothed_with_christ: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantMother {
    HagarSinai,
    SarahJerusalem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdoptedHeir {
    pub believer: &'static str,
    pub cries_abba_father: bool,
    pub covenant_mother: CovenantMother,
    pub is_bondservant: bool,
}

pub const fn adopt_in_fullness_of_time(in_christ: &Paidagogos<InChrist>) -> AdoptedHeir {
    AdoptedHeir {
        believer: in_christ.disciple,
        cries_abba_father: true,
        covenant_mother: CovenantMother::SarahJerusalem,
        is_bondservant: false,
    }
}

// --- Ch 5: Liberty & Singular 9-Facet Fruit of the Spirit (Galatians 5:1, 22-23) ---

#[derive(Debug)]
pub struct YokeOfBondage;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntangledInBondage;

#[derive(Debug, PartialEq, Eq)]
pub struct LibertyInChrist {
    pub served_through_love: bool,
}

impl LibertyInChrist {
    pub const fn stand_fast() -> Self {
        Self {
            served_through_love: true,
        }
    }
    pub fn guard_liberty(
        self,
        _yoke: YokeOfBondage,
        submit_to_yoke: bool,
    ) -> Result<Self, EntangledInBondage> {
        if submit_to_yoke {
            Err(EntangledInBondage)
        } else {
            Ok(self)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritFacet {
    Love,
    Joy,
    Peace,
    Longsuffering,
    Gentleness,
    Goodness,
    Faith,
    Meekness,
    Temperance,
}

impl SpiritFacet {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Love => "Love",
            Self::Joy => "Joy",
            Self::Peace => "Peace",
            Self::Longsuffering => "Longsuffering",
            Self::Gentleness => "Gentleness",
            Self::Goodness => "Goodness",
            Self::Faith => "Faith",
            Self::Meekness => "Meekness",
            Self::Temperance => "Temperance",
        }
    }
}

pub const FRUIT_OF_THE_SPIRIT: [SpiritFacet; 9] = [
    SpiritFacet::Love,
    SpiritFacet::Joy,
    SpiritFacet::Peace,
    SpiritFacet::Longsuffering,
    SpiritFacet::Gentleness,
    SpiritFacet::Goodness,
    SpiritFacet::Faith,
    SpiritFacet::Meekness,
    SpiritFacet::Temperance,
];

/// Galatians 5:22-23 - Singular fruit (*karpos*) with nine inseparable facets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FruitOfTheSpirit {
    pub facets: [SpiritFacet; 9],
}

impl FruitOfTheSpirit {
    pub const fn harvest() -> Self {
        Self {
            facets: FRUIT_OF_THE_SPIRIT,
        }
    }
    /// Galatians 5:23 - "Against such there is no law."
    pub const fn law_against(&self) -> Option<&'static str> {
        None
    }
    pub fn has_facet(&self, facet: SpiritFacet) -> bool {
        self.facets.contains(&facet)
    }
}

// --- Ch 6: Mutual Burden-Bearing & Sowing to the Spirit (Galatians 6:2-9) ---

/// Non-`Copy` heavy burden (*baros*, Gal 6:2) transferred to a fellow believer.
#[derive(Debug, PartialEq, Eq)]
pub struct HeavyBurden {
    pub weight: u32,
    pub affliction: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FellowBeliever {
    pub name: &'static str,
    pub own_pack_weight: u32,
    pub shared_burdens_borne: Vec<HeavyBurden>,
}

impl FellowBeliever {
    pub fn new(name: &'static str, own_pack_weight: u32) -> Self {
        Self {
            name,
            own_pack_weight,
            shared_burdens_borne: Vec::new(),
        }
    }
    pub fn bear_burden(&mut self, burden: HeavyBurden) -> bool {
        self.shared_burdens_borne.push(burden);
        true
    }
    pub fn total_shared_weight(&self) -> u32 {
        self.shared_burdens_borne.iter().map(|b| b.weight).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSown {
    Flesh,
    Spirit,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestOutcome {
    Corruption,
    EverlastingLife,
}

pub const fn sow_and_reap(field: FieldSown) -> HarvestOutcome {
    match field {
        FieldSown::Flesh => HarvestOutcome::Corruption,
        FieldSown::Spirit => HarvestOutcome::EverlastingLife,
    }
}

pub fn reap_in_due_season(sowings: &[FieldSown], fainted: bool) -> Option<usize> {
    if fainted {
        return None;
    }
    Some(
        sowings
            .iter()
            .filter(|&&field| sow_and_reap(field) == HarvestOutcome::EverlastingLife)
            .count(),
    )
}

pub fn execute() -> BookWitness {
    let forged = Gospel {
        proclamation: "Faith plus circumcision",
        reference: "Galatians 1:7",
    };
    let ch1_ok = verify_gospel(Messenger::ApostlePaul, &THE_GOSPEL)
        .is_ok_and(|g| core::ptr::eq(g, &THE_GOSPEL))
        && verify_gospel(Messenger::AngelFromHeaven, &forged).is_err()
        && verify_gospel(Messenger::Judaizer, &forged).is_err();

    let mut galatian = Human::from_dust("Galatian Believer");
    galatian.commit_sin("Galatians 3:10", "Fell short of continuing in all the law");
    let salvation = Salvation::from_atonement(ChristCrucified, galatian.surrender_sins());
    let justified = JustificationByFaith::crucify_with_christ(&galatian, &salvation);
    let ch2_ok = JustificationByFaith::try_from(WorksOfLaw { observances: 613 })
        == Err(NoFleshJustifiedByLaw)
        && justified.christ_lives_within
        && justified.sins_forgiven == 1;

    let abrahamic = Covenant::<AbrahamicPromise>::establish("Galatians 3:16", "One Seed, Christ");
    let under_law = Paidagogos::<UnderPaidagogos>::guard_until_faith("Galatian", 613);
    let was_under = under_law.is_under_schoolmaster();
    let in_christ = under_law.bring_to_christ(abrahamic);
    let jew_free_male = OneInChrist::from(EarthlyDistinction {
        ethnicity: Ethnicity::Jew,
        station: SocialStation::Free,
        sex: Sex::Male,
    });
    let greek_bond_female = OneInChrist::from(EarthlyDistinction {
        ethnicity: Ethnicity::Greek,
        station: SocialStation::Bond,
        sex: Sex::Female,
    });
    let heir = adopt_in_fullness_of_time(&in_christ);
    let ch3_4_ok = was_under
        && !in_christ.is_under_schoolmaster()
        && in_christ.heir_according_to_promise()
        && jew_free_male == greek_bond_female
        && heir.cries_abba_father
        && heir.covenant_mother == CovenantMother::SarahJerusalem
        && !heir.is_bondservant;

    let liberty = LibertyInChrist::stand_fast()
        .guard_liberty(YokeOfBondage, false)
        .is_ok_and(|l| l.served_through_love);
    let fruit = FruitOfTheSpirit::harvest();
    let ch5_ok = liberty
        && fruit.facets.len() == 9
        && fruit.law_against().is_none()
        && FRUIT_OF_THE_SPIRIT
            .iter()
            .all(|&facet| fruit.has_facet(facet) && !facet.label().is_empty());

    let mut helper = FellowBeliever::new("Barnabas", 10);
    let law_of_christ = helper.bear_burden(HeavyBurden {
        weight: 40,
        affliction: "Temptation and grief",
    });
    let sowings = [FieldSown::Spirit, FieldSown::Flesh, FieldSown::Spirit];
    let ch6_ok = law_of_christ
        && helper.own_pack_weight == 10
        && helper.total_shared_weight() == 40
        && sow_and_reap(FieldSown::Flesh) == HarvestOutcome::Corruption
        && sow_and_reap(FieldSown::Spirit) == HarvestOutcome::EverlastingLife
        && reap_in_due_season(&sowings, false) == Some(2)
        && reap_in_due_season(&sowings, true).is_none();

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_4_ok && ch5_ok && ch6_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn galatians_witness_and_gospel_immutability() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let counterfeit = Gospel {
            proclamation: "Salvation by ceremony",
            reference: "Counterfeit",
        };
        let err = verify_gospel(Messenger::AngelFromHeaven, &counterfeit)
            .expect_err("even an angel cannot alter the Gospel");
        amen!(err.anathema);
        amen!(err.preacher, Messenger::AngelFromHeaven);
    }

    #[test]
    fn galatians_bondage_rejection_and_nine_facets() {
        amen!(
            LibertyInChrist::stand_fast().guard_liberty(YokeOfBondage, true),
            Err(EntangledInBondage)
        );
        let fruit = FruitOfTheSpirit::harvest();
        amen!(fruit.facets.len(), 9);
        amen!(fruit.facets[0], SpiritFacet::Love);
        amen!(fruit.facets[8], SpiritFacet::Temperance);
        amen!(fruit.law_against(), None);
        amen!(reap_in_due_season(&[FieldSown::Spirit], true), None);
    }
}
