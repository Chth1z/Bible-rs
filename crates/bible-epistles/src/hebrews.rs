//! # Book 58: Hebrews (13 Chapters)
//!
//! - **Ch. 1–4**: Supremacy of the Son over prophets, angels, Moses, and Joshua; `#[must_use]`
//!   salvation; Sabbath Rest typestate entered by faith; Word sharper than any two-edged sword.
//! - **Ch. 5–7**: Priesthood of Melchizedek (`'static` endless life vs. mortal Levitical `'mortal`).
//! - **Ch. 8–10**: Better Covenant written on hearts, [`LeviticalBloodOfBulls`] deliberately
//!   lacking [`bible_core::SinlessLamb`] (Heb 10:4), and [`verify_once_for_all_supremacy`].
//! - **Ch. 11–13**: Hall of Faith (Abel through the Prophets, Enoch via `ManuallyDrop<Human>`),
//!   Cloud of Witnesses race, Unshakable Kingdom, and Jesus Christ immutable forever (Heb 13:8).

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;
use core::mem::ManuallyDrop;

use bible_core::{
    BookWitness, Covenant, DIVINE_ESSENCE, Essence, Fulfilled, Human, NewCovenantPromise, Prophecy,
    Salvation, Sin, SinlessLamb, SufferingServant,
};

pub const BOOK_ID: u8 = 58;
pub const NAME: &str = "Hebrews";
pub const CHAPTERS: u16 = 13;
pub const PATTERN: &str = "Melchizedek 'static priesthood / !SinlessLamb compile_fail / Once-for-all supremacy / Hall of Faith";

pub const FAITH_DEFINITION: &str =
    "Now faith is the substance of things hoped for, the evidence of things not seen.";
pub const IMMUTABLE_CHRIST_VERDICT: &str =
    "Jesus Christ the same yesterday, and to day, and for ever.";

// --- Ch. 1–4: Supremacy of the Son, Sabbath Rest Typestate, & Two-Edged Sword ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediatorRank {
    Prophets,
    Angels,
    Moses,
    Joshua,
    TheSon,
}

impl MediatorRank {
    pub const fn rank_tier(self) -> u8 {
        match self {
            Self::Prophets => 1,
            Self::Angels => 2,
            Self::Moses => 3,
            Self::Joshua => 4,
            Self::TheSon => 255,
        }
    }

    pub const fn role_in_house(self) -> &'static str {
        match self {
            Self::Prophets => "Spokesmen in times past (Heb 1:1)",
            Self::Angels => "Ministering spirits sent forth to serve (Heb 1:14)",
            Self::Moses => "Faithful as a servant in all his house (Heb 3:5)",
            Self::Joshua => "Could not give final Sabbath rest (Heb 4:8)",
            Self::TheSon => "Builder and Son over his own house (Heb 3:3-6)",
        }
    }
}

impl Ord for MediatorRank {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank_tier().cmp(&other.rank_tier())
    }
}

impl PartialOrd for MediatorRank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug)]
pub struct WildernessUnbelief;
#[derive(Debug)]
pub struct EnteredSabbathRest;

/// Hebrews 3:7–4:11 — A Sabbath rest remains for the people of God, entered only by faith.
#[derive(Debug)]
pub struct SabbathRest<State> {
    pub traveller: &'static str,
    pub hardened_heart: bool,
    _state: PhantomData<State>,
}

impl SabbathRest<WildernessUnbelief> {
    pub const fn in_wilderness(traveller: &'static str, hardened_heart: bool) -> Self {
        Self {
            traveller,
            hardened_heart,
            _state: PhantomData,
        }
    }

    pub fn enter_by_faith(self) -> Result<SabbathRest<EnteredSabbathRest>, &'static str> {
        if self.hardened_heart {
            return Err("Hebrews 3:18-19 - Could not enter in because of unbelief");
        }
        Ok(SabbathRest {
            traveller: self.traveller,
            hardened_heart: false,
            _state: PhantomData,
        })
    }
}

impl SabbathRest<EnteredSabbathRest> {
    pub const fn ceased_from_own_works(&self) -> bool {
        !self.hardened_heart
    }
}

/// Hebrews 4:12 — Living Word piercing even to the dividing asunder of soul and spirit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscernedHeart {
    pub soul_exposed: &'static str,
    pub spirit_exposed: &'static str,
    pub thoughts_and_intents_naked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TwoEdgedSword;

impl TwoEdgedSword {
    pub const fn new() -> Self {
        Self
    }

    pub const fn pierce_and_discern(
        &self,
        soul: &'static str,
        spirit: &'static str,
    ) -> DiscernedHeart {
        DiscernedHeart {
            soul_exposed: soul,
            spirit_exposed: spirit,
            thoughts_and_intents_naked: true,
        }
    }
}

// --- Ch. 5–7: Melchizedek's 'static Endless Priesthood vs. Mortal Levitical Priesthood ---

pub trait PriesthoodOrder {
    fn priest_name(&self) -> &'static str;
    fn continues_forever(&self) -> bool;
    fn requires_daily_self_offering(&self) -> bool;
}

/// Hebrews 7:23 — Mortal Levitical priests could not continue by reason of death.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeviticalPriest<'mortal> {
    pub name: &'mortal str,
    pub generational_lineage: &'mortal str,
}

impl PriesthoodOrder for LeviticalPriest<'_> {
    fn priest_name(&self) -> &'static str {
        "Aaron's mortal order"
    }
    fn continues_forever(&self) -> bool {
        false
    }
    fn requires_daily_self_offering(&self) -> bool {
        true
    }
}

/// Hebrews 7:16–26 — Endless `'static` Melchizedek priesthood; sinless and ever interceding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MelchizedekHighPriest {
    pub title: &'static str,
    pub divine_oath: &'static str,
}

impl MelchizedekHighPriest {
    pub const ETERNAL: Self = Self {
        title: "Jesus, High Priest for ever after the order of Melchisedec",
        divine_oath: "The Lord sware and will not repent, Thou art a priest for ever",
    };

    pub const fn oath(&self) -> &'static str {
        self.divine_oath
    }
    pub const fn intercedes_evermore(&self) -> bool {
        true
    }
}

impl PriesthoodOrder for MelchizedekHighPriest {
    fn priest_name(&self) -> &'static str {
        self.title
    }
    fn continues_forever(&self) -> bool {
        true
    }
    fn requires_daily_self_offering(&self) -> bool {
        false
    }
}

impl SinlessLamb for MelchizedekHighPriest {
    fn is_sinless(&self) -> bool {
        true
    }
}

// --- Ch. 8–10: Better Covenant, !SinlessLamb Bulls' Blood, & Once-For-All Supremacy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BetterCovenant {
    pub inner: Covenant<NewCovenantPromise>,
    pub written_on_hearts: bool,
    pub remembers_sins_no_more: bool,
}

impl BetterCovenant {
    pub const fn establish() -> Self {
        Self {
            inner: Covenant::establish("Hebrews 8:8-12", "Blood of the everlasting covenant"),
            written_on_hearts: true,
            remembers_sins_no_more: true,
        }
    }
}

/// Hebrews 10:4 — "For it is not possible that the blood of bulls and of goats should take away
/// sins."
///
/// `LeviticalBloodOfBulls` deliberately does **not** implement [`bible_core::SinlessLamb`].
/// Attempting to construct [`bible_core::Salvation`] from it is rejected at compile time:
///
/// ```compile_fail
/// use bible_core::{Human, Salvation};
/// use bible_epistles::hebrews::LeviticalBloodOfBulls;
///
/// let mut worshipper = Human::from_dust("Israelite");
/// worshipper.commit_sin("Hebrews 10:3", "Remembrance of sins every year");
/// let sins = worshipper.surrender_sins();
/// let _impossible = Salvation::from_atonement(LeviticalBloodOfBulls, sins);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeviticalBloodOfBulls;

impl LeviticalBloodOfBulls {
    /// Hebrews 10:3 — Only yields a yearly remembrance of sins without removing them.
    pub fn yearly_remembrance(&self, sins: &[Sin]) -> usize {
        sins.len()
    }
}

/// Hebrews 10:10–14 — Verifies Christ's once-for-all offering fulfills `SufferingServant`.
pub fn verify_once_for_all_supremacy(
    salvation: &Salvation,
    servant: Prophecy<SufferingServant>,
) -> Fulfilled<SufferingServant> {
    assert!(
        salvation.by_grace_through_faith(),
        "Hebrews 10:10-14 - Supremacy requires once-for-all salvation by grace through faith"
    );
    servant.fulfill("Hebrews 10:10-14")
}

// --- Ch. 11–13: Hall of Faith, Cloud of Witnesses, Unshakable Kingdom, & Immutable Christ ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithHero {
    pub name: &'static str,
    pub verse: &'static str,
    pub witness: &'static str,
}

pub const HALL_OF_FAITH: [FaithHero; 11] = [
    FaithHero {
        name: "Abel",
        verse: "Heb 11:4",
        witness: "Offered a more excellent sacrifice",
    },
    FaithHero {
        name: "Enoch",
        verse: "Heb 11:5",
        witness: "Translated that he should not see death",
    },
    FaithHero {
        name: "Noah",
        verse: "Heb 11:7",
        witness: "Prepared an ark to the saving of his house",
    },
    FaithHero {
        name: "Abraham",
        verse: "Heb 11:8",
        witness: "Obeyed and sought a heavenly city",
    },
    FaithHero {
        name: "Sarah",
        verse: "Heb 11:11",
        witness: "Judged him faithful who had promised",
    },
    FaithHero {
        name: "Isaac",
        verse: "Heb 11:20",
        witness: "Blessed Jacob and Esau concerning things to come",
    },
    FaithHero {
        name: "Jacob",
        verse: "Heb 11:21",
        witness: "Worshipped leaning upon the top of his staff",
    },
    FaithHero {
        name: "Joseph",
        verse: "Heb 11:22",
        witness: "Gave commandment concerning his bones",
    },
    FaithHero {
        name: "Moses",
        verse: "Heb 11:24",
        witness: "Esteemed the reproach of Christ greater riches",
    },
    FaithHero {
        name: "Rahab",
        verse: "Heb 11:31",
        witness: "Received the spies with peace",
    },
    FaithHero {
        name: "Gideon and the Prophets",
        verse: "Heb 11:32",
        witness: "Subdued kingdoms and wrought righteousness",
    },
];

/// Hebrews 11:5 — Enoch wrapped in `ManuallyDrop<Human>` so mortal `Drop` never runs.
#[derive(Debug)]
pub struct TranslatedEnoch {
    inner: ManuallyDrop<Human>,
}

impl TranslatedEnoch {
    pub fn translate() -> Self {
        Self {
            inner: ManuallyDrop::new(Human::from_dust("Enoch")),
        }
    }

    pub fn name(&self) -> &'static str {
        self.inner.name
    }
    pub fn saw_death(&self) -> bool {
        self.inner.mortal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmicRealm {
    ShakableCreatedOrder,
    UnshakableKingdom,
}

/// Hebrews 12:26–28 — Shaking removes everything shakable; only the unshakable kingdom remains.
pub fn shake_heavens_and_earth(realms: Vec<CosmicRealm>) -> Vec<CosmicRealm> {
    realms
        .into_iter()
        .filter(|&r| r == CosmicRealm::UnshakableKingdom)
        .collect()
}

/// Hebrews 12:1–2 — Laying aside every weight and sin to run looking unto Jesus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceRunner {
    pub weights: Vec<&'static str>,
    pub eyes_on_jesus: bool,
}

impl RaceRunner {
    pub fn lay_aside_weights_and_run(&mut self) -> bool {
        self.weights.clear();
        self.eyes_on_jesus = true;
        self.weights.is_empty() && self.eyes_on_jesus
    }
}

/// Hebrews 13:8 — Same eternal divine essence yesterday, today, and forever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmutableChrist;

impl ImmutableChrist {
    pub fn yesterday(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }
    pub fn today(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }
    pub fn forever(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }
}

pub fn execute() -> BookWitness {
    let supremacy_ok = MediatorRank::TheSon > MediatorRank::Prophets
        && MediatorRank::TheSon > MediatorRank::Angels
        && MediatorRank::TheSon > MediatorRank::Moses
        && MediatorRank::TheSon > MediatorRank::Joshua
        && MediatorRank::Moses.role_in_house().contains("servant")
        && MediatorRank::TheSon.role_in_house().contains("Builder");

    let rest_ok = SabbathRest::in_wilderness("Rebellious Generation", true)
        .enter_by_faith()
        .is_err()
        && SabbathRest::in_wilderness("Believing Remnant", false)
            .enter_by_faith()
            .is_ok_and(|rest| rest.ceased_from_own_works());

    let heart = TwoEdgedSword::new().pierce_and_discern("Soul", "Spirit");
    let sword_ok = heart.thoughts_and_intents_naked
        && heart.soul_exposed == "Soul"
        && heart.spirit_exposed == "Spirit";

    let levite = LeviticalPriest {
        name: "Zadok",
        generational_lineage: "Levi",
    };
    let melchizedek = MelchizedekHighPriest::ETERNAL;
    let priesthood_ok = !levite.continues_forever()
        && levite.requires_daily_self_offering()
        && melchizedek.continues_forever()
        && !melchizedek.requires_daily_self_offering()
        && melchizedek.intercedes_evermore()
        && melchizedek.oath().contains("priest for ever");

    let covenant = BetterCovenant::establish();
    let sins = vec![
        Sin::new("Hebrews 9:28", "Sins of many"),
        Sin::new("Hebrews 10:12", "One sacrifice for sins for ever"),
    ];
    let remembered = LeviticalBloodOfBulls.yearly_remembrance(&sins);
    let salvation = Salvation::from_atonement(melchizedek, sins);
    let prophecy = Prophecy::<SufferingServant>::issue("Isaiah 53:5-12", "Bore the sin of many");
    let fulfilled = verify_once_for_all_supremacy(&salvation, prophecy);
    let atonement_ok = covenant.written_on_hearts
        && covenant.remembers_sins_no_more
        && remembered == 2
        && salvation.sins_forgiven() == 2
        && fulfilled.fulfilled_at == "Hebrews 10:10-14";

    let enoch = TranslatedEnoch::translate();
    let mut runner = RaceRunner {
        weights: vec!["Every weight", "Sin which doth so easily beset us"],
        eyes_on_jesus: false,
    };
    let remaining = shake_heavens_and_earth(vec![
        CosmicRealm::ShakableCreatedOrder,
        CosmicRealm::UnshakableKingdom,
    ]);
    let christ = ImmutableChrist;
    let climax_ok = HALL_OF_FAITH.len() == 11
        && enoch.name() == "Enoch"
        && !enoch.saw_death()
        && runner.lay_aside_weights_and_run()
        && remaining == [CosmicRealm::UnshakableKingdom]
        && core::ptr::eq(christ.yesterday(), christ.today())
        && core::ptr::eq(christ.today(), christ.forever())
        && FAITH_DEFINITION.contains("substance")
        && IMMUTABLE_CHRIST_VERDICT.contains("for ever");

    let passed = supremacy_ok && rest_ok && sword_ok && priesthood_ok && atonement_ok && climax_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn hebrews_witness_and_once_for_all_supremacy() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut sinner = Human::from_dust("Penitent");
        sinner.commit_sin("Hebrews 10:17", "Iniquities remembered no more");
        let sins = sinner.surrender_sins();
        amen!(LeviticalBloodOfBulls.yearly_remembrance(&sins), 1);

        let salvation = Salvation::from_atonement(MelchizedekHighPriest::ETERNAL, sins);
        let oracle = Prophecy::<SufferingServant>::issue("Isaiah 53:10", "Offering for sin");
        let fulfilled = verify_once_for_all_supremacy(&salvation, oracle);
        amen!(fulfilled.fulfilled_at, "Hebrews 10:10-14");
        amen!(fulfilled.issued_at, "Isaiah 53:10");
    }

    #[test]
    fn melchizedek_sabbath_rest_and_unshakable_kingdom() {
        let local_name = alloc::string::String::from("Mortal Levite");
        let levite = LeviticalPriest {
            name: &local_name,
            generational_lineage: "Aaron",
        };
        amen!(!levite.continues_forever());
        amen!(levite.priest_name(), "Aaron's mortal order");
        amen!(MelchizedekHighPriest::ETERNAL.continues_forever());

        amen!(
            SabbathRest::in_wilderness("Kadesh", true)
                .enter_by_faith()
                .is_err()
        );
        let entered = SabbathRest::in_wilderness("Caleb", false)
            .enter_by_faith()
            .expect("believer enters rest");
        amen!(entered.ceased_from_own_works());

        amen!(shake_heavens_and_earth(vec![CosmicRealm::ShakableCreatedOrder]).is_empty());
        amen!(!TranslatedEnoch::translate().saw_death());
    }
}
