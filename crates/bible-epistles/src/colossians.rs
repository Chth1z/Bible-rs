//! # Book 51: Colossians (4 Chapters)
//!
//! The cosmic supremacy of Christ and fullness in Him:
//! - Ch 1:15-20: Cosmic Christology — Image of the invisible God, Firstborn over all
//!   creation, and "By him all things consist" modeled through global immutable borrow
//!   coherence holding heavenly and earthly slices together under one `&CosmicChrist`.
//! - Ch 2: Fullness of the Godhead bodily, rejection of hollow philosophy, and blotting
//!   out the `HandwritingOfOrdinances` by nailing it to the cross by value.
//! - Ch 3: Putting off `OldSelf` and putting on `NewSelf` bound in charity, and the
//!   Word of Christ dwelling richly in psalms, hymns, and spiritual songs.
//! - Ch 4: Steadfast watchfulness in prayer and speech seasoned with salt.

use alloc::vec::Vec;

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence, Human, Salvation, Sin, SinlessLamb, Word};

pub const BOOK_ID: u8 = 51;
pub const NAME: &str = "Colossians";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "Cosmic Christology global immutable borrow coherence / Nailed Debt Certificate / OldSelf -> NewSelf";

// --- Ch 1:15-20: Cosmic Christology & Global Borrow Coherence ---

/// Colossians 1:15-19 - The preeminent Christ in whom all fullness dwells.
#[derive(Debug)]
pub struct CosmicChrist {
    essence: &'static Essence,
    pub image_of_invisible_god: bool,
    pub firstborn_over_all_creation: bool,
    pub head_of_the_body: bool,
    pub fullness_of_godhead_bodily: bool,
}

impl CosmicChrist {
    pub const fn supreme() -> Self {
        Self {
            essence: &DIVINE_ESSENCE,
            image_of_invisible_god: true,
            firstborn_over_all_creation: true,
            head_of_the_body: true,
            fullness_of_godhead_bodily: true,
        }
    }

    pub const fn essence(&self) -> &'static Essence {
        self.essence
    }

    /// Colossians 1:17 - "And he is before all things, and by him all things consist."
    ///
    /// Shared immutable borrows (`&self`) enable unlimited realms and slices across
    /// heaven and earth to cohere simultaneously in Christ without fragmentation.
    pub const fn sustain_all_things<'c, 'a>(
        &'c self,
        things_in_heaven: &'a [CreatedThing],
        things_in_earth: &'a [CreatedThing],
    ) -> ConsistingCosmos<'c, 'a> {
        ConsistingCosmos {
            sustainer: self,
            things_in_heaven,
            things_in_earth,
        }
    }
}

impl SinlessLamb for CosmicChrist {
    fn is_sinless(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatedDomain {
    Thrones,
    Dominions,
    Principalities,
    Powers,
    HeavenlyHosts,
    EarthlyCreatures,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatedThing {
    pub name: &'static str,
    pub domain: CreatedDomain,
    pub created_by_him: bool,
    pub created_for_him: bool,
}

impl CreatedThing {
    pub const fn through_and_for_christ(name: &'static str, domain: CreatedDomain) -> Self {
        Self {
            name,
            domain,
            created_by_him: true,
            created_for_him: true,
        }
    }
}

/// Coherent cosmic view borrowing both `&'c CosmicChrist` and immutable slices
/// of heavenly and earthly creation simultaneously.
#[derive(Debug)]
pub struct ConsistingCosmos<'c, 'a> {
    sustainer: &'c CosmicChrist,
    pub things_in_heaven: &'a [CreatedThing],
    pub things_in_earth: &'a [CreatedThing],
}

impl ConsistingCosmos<'_, '_> {
    pub const fn sustainer_essence(&self) -> &'static Essence {
        self.sustainer.essence()
    }

    pub const fn total_sustained(&self) -> usize {
        self.things_in_heaven.len() + self.things_in_earth.len()
    }

    pub fn all_created_by_and_for_him(&self) -> bool {
        self.things_in_heaven
            .iter()
            .chain(self.things_in_earth.iter())
            .all(|item| item.created_by_him && item.created_for_him)
    }

    pub fn shares_single_sustainer(&self, other: &ConsistingCosmos<'_, '_>) -> bool {
        core::ptr::eq(self.sustainer, other.sustainer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KingdomTranslation {
    pub delivered_from_darkness: bool,
    pub translated_to_sons_kingdom: bool,
    pub peace_through_cross_blood: bool,
}

pub const fn reconcile_and_translate(_christ: &CosmicChrist) -> KingdomTranslation {
    KingdomTranslation {
        delivered_from_darkness: true,
        translated_to_sons_kingdom: true,
        peace_through_cross_blood: true,
    }
}

// --- Ch 2: Handwriting of Ordinances Nailed to the Cross (Colossians 2:8-19) ---

/// Non-`Copy`, non-`Clone` signed debt certificate (*cheirographon*, Col 2:14).
#[derive(Debug)]
pub struct HandwritingOfOrdinances {
    pub debtor: &'static str,
    decrees_against_us: Vec<Sin>,
}

impl HandwritingOfOrdinances {
    pub fn record_against(human: &mut Human) -> Self {
        Self {
            debtor: human.name,
            decrees_against_us: human.surrender_sins(),
        }
    }

    pub fn decree_count(&self) -> usize {
        self.decrees_against_us.len()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NailedToCrossReceipt {
    pub debtor: &'static str,
    pub decrees_blotted_out: usize,
    pub taken_out_of_the_way: bool,
    pub principalities_spoiled: bool,
}

/// Colossians 2:14-15 - Consumes [`HandwritingOfOrdinances`] by value, blotting out
/// every decree and nailing it to the cross.
pub fn blot_out_and_nail_to_cross<L: SinlessLamb>(
    lamb: L,
    certificate: HandwritingOfOrdinances,
) -> (NailedToCrossReceipt, Salvation) {
    let debtor = certificate.debtor;
    let decrees_blotted_out = certificate.decrees_against_us.len();
    let salvation = Salvation::from_atonement(lamb, certificate.decrees_against_us);
    let receipt = NailedToCrossReceipt {
        debtor,
        decrees_blotted_out,
        taken_out_of_the_way: true,
        principalities_spoiled: true,
    };
    (receipt, salvation)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColosseError {
    VainPhilosophy,
    ShadowNotSubstance,
}

pub const fn discern_teaching(
    rooted_in_christ: bool,
    holds_the_head: bool,
) -> Result<&'static str, ColosseError> {
    if !rooted_in_christ {
        Err(ColosseError::VainPhilosophy)
    } else if !holds_the_head {
        Err(ColosseError::ShadowNotSubstance)
    } else {
        Ok("The substance belongs to Christ")
    }
}

// --- Ch 3-4: OldSelf -> NewSelf, Word Dwelling Richly, & Seasoned Speech ---

pub const OLD_SELF_VICES: [&str; 5] = [
    "Anger",
    "Wrath",
    "Malice",
    "Blasphemy",
    "Filthy communication",
];

pub const NEW_SELF_GARMENTS: [&str; 6] = [
    "Bowels of mercies",
    "Kindness",
    "Humbleness of mind",
    "Meekness",
    "Longsuffering",
    "Charity",
];

/// Colossians 3:8-9 - Non-`Copy` old self stripped off by value.
#[derive(Debug)]
pub struct OldSelf {
    pub believer: &'static str,
    vices: Vec<&'static str>,
}

impl OldSelf {
    pub fn with_former_deeds(believer: &'static str) -> Self {
        Self {
            believer,
            vices: Vec::from(OLD_SELF_VICES),
        }
    }

    pub fn vice_count(&self) -> usize {
        self.vices.len()
    }

    pub fn put_off_and_put_on_new(self) -> NewSelf {
        drop(self.vices);
        NewSelf {
            believer: self.believer,
            renewed_in_knowledge: true,
            garments: NEW_SELF_GARMENTS,
            bond_of_perfectness: "Charity",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NewSelf {
    pub believer: &'static str,
    pub renewed_in_knowledge: bool,
    pub garments: [&'static str; 6],
    pub bond_of_perfectness: &'static str,
}

/// Colossians 3:16 - The Word of Christ dwelling richly in all wisdom.
#[derive(Debug, PartialEq, Eq)]
pub struct RichWordDwelling<'a> {
    pub word: Word,
    pub songs: &'a [&'static str],
    pub singing_with_grace: bool,
}

pub fn let_word_dwell_richly<'a>(
    word: Word,
    songs: &'a [&'static str],
) -> Option<RichWordDwelling<'a>> {
    if songs.is_empty() {
        return None;
    }
    Some(RichWordDwelling {
        word,
        songs,
        singing_with_grace: true,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrayerWatch {
    pub steadfast: bool,
    pub watchful: bool,
    pub with_thanksgiving: bool,
}

impl PrayerWatch {
    pub const fn continue_in_prayer() -> Self {
        Self {
            steadfast: true,
            watchful: true,
            with_thanksgiving: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeasonedSpeech {
    pub message: &'static str,
    pub with_grace: bool,
    pub seasoned_with_salt: bool,
}

impl SeasonedSpeech {
    pub const fn is_fitting_answer(&self) -> bool {
        self.with_grace && self.seasoned_with_salt
    }
}

pub fn execute() -> BookWitness {
    let christ = CosmicChrist::supreme();
    let heavenly = [
        CreatedThing::through_and_for_christ("Thrones", CreatedDomain::Thrones),
        CreatedThing::through_and_for_christ("Dominions", CreatedDomain::Dominions),
        CreatedThing::through_and_for_christ("Seraphim", CreatedDomain::HeavenlyHosts),
    ];
    let earthly = [
        CreatedThing::through_and_for_christ("Principalities", CreatedDomain::Principalities),
        CreatedThing::through_and_for_christ("Powers", CreatedDomain::Powers),
        CreatedThing::through_and_for_christ("Colosse", CreatedDomain::EarthlyCreatures),
    ];
    let cosmos_a = christ.sustain_all_things(&heavenly, &earthly);
    let cosmos_b = christ.sustain_all_things(&heavenly[..1], &earthly[..1]);
    let translation = reconcile_and_translate(&christ);
    let ch1_ok = christ.image_of_invisible_god
        && christ.firstborn_over_all_creation
        && christ.head_of_the_body
        && christ.fullness_of_godhead_bodily
        && core::ptr::eq(cosmos_a.sustainer_essence(), &DIVINE_ESSENCE)
        && cosmos_a.total_sustained() == 6
        && cosmos_a.all_created_by_and_for_him()
        && cosmos_a.shares_single_sustainer(&cosmos_b)
        && translation.delivered_from_darkness
        && translation.translated_to_sons_kingdom
        && translation.peace_through_cross_blood;

    let mut colossian = Human::from_dust("Colossian Believer");
    colossian.commit_sin("Colossians 2:13", "Dead in trespasses");
    colossian.commit_sin("Colossians 2:14", "Contrary decrees of ordinances");
    let debt_scroll = HandwritingOfOrdinances::record_against(&mut colossian);
    let recorded_count = debt_scroll.decree_count();
    let (receipt, salvation) = blot_out_and_nail_to_cross(CosmicChrist::supreme(), debt_scroll);
    let ch2_ok = recorded_count == 2
        && receipt.decrees_blotted_out == 2
        && receipt.taken_out_of_the_way
        && receipt.principalities_spoiled
        && salvation.by_grace_through_faith()
        && salvation.sins_forgiven() == 2
        && discern_teaching(true, true).is_ok()
        && discern_teaching(false, true) == Err(ColosseError::VainPhilosophy)
        && discern_teaching(true, false) == Err(ColosseError::ShadowNotSubstance);

    let old = OldSelf::with_former_deeds("Onesimus");
    let had_vices = old.vice_count() == 5;
    let new_self = old.put_off_and_put_on_new();
    let worship = ["Psalms", "Hymns", "Spiritual songs"];
    let dwelling = let_word_dwell_richly(Word::LOGOS, &worship);
    let watch = PrayerWatch::continue_in_prayer();
    let speech = SeasonedSpeech {
        message: "Grace be with you",
        with_grace: true,
        seasoned_with_salt: true,
    };
    let ch3_4_ok = had_vices
        && new_self.renewed_in_knowledge
        && new_self.garments.len() == 6
        && new_self.bond_of_perfectness == "Charity"
        && dwelling
            .is_some_and(|d| d.word == Word::LOGOS && d.songs.len() == 3 && d.singing_with_grace)
        && watch.steadfast
        && watch.watchful
        && watch.with_thanksgiving
        && speech.is_fitting_answer();

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_4_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn colossians_witness_and_borrow_coherence() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let christ = CosmicChrist::supreme();
        let slice_a = [CreatedThing::through_and_for_christ(
            "Heavens",
            CreatedDomain::HeavenlyHosts,
        )];
        let slice_b = [CreatedThing::through_and_for_christ(
            "Earth",
            CreatedDomain::EarthlyCreatures,
        )];
        let view_one = christ.sustain_all_things(&slice_a, &slice_b);
        let view_two = christ.sustain_all_things(&slice_a, &slice_b);
        amen!(view_one.shares_single_sustainer(&view_two));
        amen!(view_one.total_sustained(), 2);
    }

    #[test]
    fn colossians_edge_cases_and_discernment() {
        amen!(
            discern_teaching(false, false),
            Err(ColosseError::VainPhilosophy)
        );
        amen!(
            discern_teaching(true, false),
            Err(ColosseError::ShadowNotSubstance)
        );
        amen!(let_word_dwell_richly(Word::LOGOS, &[]).is_none());

        let harsh = SeasonedSpeech {
            message: "Unseasoned retort",
            with_grace: false,
            seasoned_with_salt: true,
        };
        amen!(!harsh.is_fitting_answer());
    }
}
