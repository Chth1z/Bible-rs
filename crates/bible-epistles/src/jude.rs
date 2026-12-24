//! # Book 65: Jude (1 Chapter, 25 Verses)
//!
//! - **Vv. 1–4**: Contending earnestly for [`ONCE_DELIVERED_FAITH`] — an immutable `&str` apostolic
//!   deposit rejecting ungodly tampering that turns grace into lasciviousness.
//! - **Vv. 5–7**: Three historical warning judgments: unbelieving Exodus generation from Egypt,
//!   fallen angels who left their first estate, and Sodom & Gomorrah.
//! - **Vv. 8–10**: Archangel Michael's restraint contending over Moses' body—no railing accusation,
//!   only `"The Lord rebuke thee"`.
//! - **Vv. 11–16**: Triple woe (Cain, Balaam, Korah), five nature metaphors for false teachers,
//!   and Enoch's prophecy (seventh from Adam).
//! - **Vv. 17–23**: Building up in holy faith and triaged mercy—snatching brands out of the fire.
//! - **Vv. 24–25**: The great Doxology ("Now unto him that is able to keep you from falling").

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 65;
pub const NAME: &str = "Jude";
pub const CHAPTERS: u16 = 1;
pub const VERSES: u8 = 25;
pub const PATTERN: &str = "Immutable ONCE_DELIVERED_FAITH / 3 judgment warnings / Michael's restraint / Snatching brands / Doxology";

/// Jude 1:3 — Immutable deposit delivered once for all unto the saints.
pub const ONCE_DELIVERED_FAITH: &str = "The faith which was once delivered unto the saints";

/// Jude 1:9 — Archangel Michael's restrained appeal to divine sovereignty.
pub const MICHAEL_REBUKE: &str = "The Lord rebuke thee";

/// Jude 1:24 — Closing doxology of divine preservation.
pub const DOXOLOGY: &str = "Now unto him that is able to keep you from falling, and to present you faultless before the presence of his glory with exceeding joy";

// --- Verses 1–4: Immutable Deposit of Faith Once Delivered ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoctrinalTampering {
    pub attempted_revision: &'static str,
    pub reason: &'static str,
}

/// Jude 1:3–4 — Holds a shared `&'static str` with zero `&mut` API: the faith cannot be altered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithDeposit {
    deposit: &'static str,
}

impl FaithDeposit {
    pub const APOSTOLIC: Self = Self {
        deposit: ONCE_DELIVERED_FAITH,
    };

    pub const fn as_str(&self) -> &'static str {
        self.deposit
    }

    /// Earns verification only when the contender preserves `ONCE_DELIVERED_FAITH` verbatim.
    pub fn contend_earnestly(
        &self,
        proclaimed_creed: &'static str,
        turns_grace_to_lasciviousness: bool,
    ) -> Result<&'static str, DoctrinalTampering> {
        if turns_grace_to_lasciviousness || proclaimed_creed != self.deposit {
            return Err(DoctrinalTampering {
                attempted_revision: proclaimed_creed,
                reason: "Jude 1:3-4 - Contend for the unmodified faith once delivered",
            });
        }
        Ok(self.deposit)
    }
}

// --- Verses 5–7: Three Historical Warning Examples ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningExample {
    UnbelievingExodusFromEgypt,
    FallenAngelsInEverlastingChains,
    SodomAndGomorrahEternalFire,
}

impl WarningExample {
    pub const ALL: [Self; 3] = [
        Self::UnbelievingExodusFromEgypt,
        Self::FallenAngelsInEverlastingChains,
        Self::SodomAndGomorrahEternalFire,
    ];

    pub const fn verse(self) -> &'static str {
        match self {
            Self::UnbelievingExodusFromEgypt => "Jude 1:5",
            Self::FallenAngelsInEverlastingChains => "Jude 1:6",
            Self::SodomAndGomorrahEternalFire => "Jude 1:7",
        }
    }

    pub const fn spared_from_judgment(self) -> bool {
        false
    }
}

// --- Verses 8–10: Archangel Michael's Restraint Over the Body of Moses ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiritualConfrontation {
    pub speaker: &'static str,
    pub brought_railing_accusation: bool,
    pub utterance: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchangelMichael;

impl ArchangelMichael {
    /// Jude 1:9 — Disputing about the body of Moses, Michael appeals solely to the Lord.
    pub const fn dispute_body_of_moses() -> SpiritualConfrontation {
        SpiritualConfrontation {
            speaker: "Michael the archangel",
            brought_railing_accusation: false,
            utterance: MICHAEL_REBUKE,
        }
    }
}

// --- Verses 11–16: Triple Woe, Five Nature Metaphors, & Enoch's Prophecy ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripleWoe {
    WayOfCain,
    ErrorOfBalaam,
    GainsayingOfKorah,
}

impl TripleWoe {
    pub const ALL: [Self; 3] = [
        Self::WayOfCain,
        Self::ErrorOfBalaam,
        Self::GainsayingOfKorah,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyTeacherMetaphor {
    HiddenReefsAtLoveFeasts,
    CloudsWithoutWater,
    AutumnTreesWithoutFruit,
    RagingWavesOfTheSea,
    WanderingStars,
}

impl EmptyTeacherMetaphor {
    pub const ALL: [Self; 5] = [
        Self::HiddenReefsAtLoveFeasts,
        Self::CloudsWithoutWater,
        Self::AutumnTreesWithoutFruit,
        Self::RagingWavesOfTheSea,
        Self::WanderingStars,
    ];
}

/// Jude 1:14 — Enoch, the seventh from Adam, prophesying the Lord's coming with ten thousands.
pub const ENOCH_GENERATION_FROM_ADAM: u8 = 7;

// --- Verses 17–23: Triaged Mercy & Snatching Brands From Fire ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoulEndangerment {
    WaveringInDoubt,
    CaughtInTheFire,
    GarmentSpottedByFlesh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MercyResponse {
    ShowCompassionMakingDifference,
    SaveWithFearPullingOutOfFire,
    MercyHatingSpottedGarment,
}

pub const fn triage_mercy(state: SoulEndangerment) -> MercyResponse {
    match state {
        SoulEndangerment::WaveringInDoubt => MercyResponse::ShowCompassionMakingDifference,
        SoulEndangerment::CaughtInTheFire => MercyResponse::SaveWithFearPullingOutOfFire,
        SoulEndangerment::GarmentSpottedByFlesh => MercyResponse::MercyHatingSpottedGarment,
    }
}

/// Ownership move pulling a burning brand out of the flame into safety (Jude 1:23).
#[derive(Debug, PartialEq, Eq)]
pub struct BrandInFire {
    pub soul: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnatchedBrand {
    pub soul: &'static str,
    pub saved_from_fire: bool,
    pub garment_spotted_hated: bool,
}

pub const fn snatch_brand_from_fire(brand: BrandInFire) -> SnatchedBrand {
    let BrandInFire { soul } = brand;
    SnatchedBrand {
        soul,
        saved_from_fire: true,
        garment_spotted_hated: true,
    }
}

// --- Verses 24–25: The Doxology — Kept From Falling & Presented Faultless ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptBeliever {
    pub saint: &'static str,
    pub kept_from_falling: bool,
    pub faultless_before_glory: bool,
    pub exceeding_joy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EternalDoxology {
    pub glory: bool,
    pub majesty: bool,
    pub dominion: bool,
    pub power: bool,
    pub now_and_ever: bool,
}

impl EternalDoxology {
    pub const AMEN: Self = Self {
        glory: true,
        majesty: true,
        dominion: true,
        power: true,
        now_and_ever: true,
    };

    /// Jude 1:24 — Only the wise God our Saviour keeps believers from stumbling.
    pub const fn keep_from_falling(&self, saint: &'static str) -> KeptBeliever {
        KeptBeliever {
            saint,
            kept_from_falling: self.power && self.dominion,
            faultless_before_glory: self.glory && self.majesty,
            exceeding_joy: self.now_and_ever,
        }
    }
}

pub fn execute() -> BookWitness {
    let deposit = FaithDeposit::APOSTOLIC;
    let faith_ok = deposit.as_str() == ONCE_DELIVERED_FAITH
        && deposit
            .contend_earnestly(ONCE_DELIVERED_FAITH, false)
            .is_ok()
        && deposit
            .contend_earnestly("Modified gospel of lasciviousness", true)
            .is_err()
        && deposit.contend_earnestly("Novel revision", false).is_err()
        && VERSES == 25;

    let warnings_ok = WarningExample::ALL.len() == 3
        && WarningExample::ALL
            .iter()
            .all(|&w| !w.spared_from_judgment() && w.verse().starts_with("Jude 1:"))
        && TripleWoe::ALL.len() == 3
        && EmptyTeacherMetaphor::ALL.len() == 5
        && ENOCH_GENERATION_FROM_ADAM == 7;

    let michael = ArchangelMichael::dispute_body_of_moses();
    let michael_ok = !michael.brought_railing_accusation && michael.utterance == MICHAEL_REBUKE;

    let rescued = snatch_brand_from_fire(BrandInFire {
        soul: "Wandering Soul",
    });
    let mercy_ok = triage_mercy(SoulEndangerment::WaveringInDoubt)
        == MercyResponse::ShowCompassionMakingDifference
        && triage_mercy(SoulEndangerment::CaughtInTheFire)
            == MercyResponse::SaveWithFearPullingOutOfFire
        && triage_mercy(SoulEndangerment::GarmentSpottedByFlesh)
            == MercyResponse::MercyHatingSpottedGarment
        && rescued.saved_from_fire
        && rescued.garment_spotted_hated;

    let kept = EternalDoxology::AMEN.keep_from_falling("Beloved Saint");
    let doxology_ok = kept.kept_from_falling
        && kept.faultless_before_glory
        && kept.exceeding_joy
        && DOXOLOGY.contains("keep you from falling");

    let passed = faith_ok && warnings_ok && michael_ok && mercy_ok && doxology_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn jude_witness_and_immutable_once_delivered_faith() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, 1);

        let deposit = FaithDeposit::APOSTOLIC;
        let preserved = deposit
            .contend_earnestly(ONCE_DELIVERED_FAITH, false)
            .expect("unmodified apostolic faith");
        amen!(preserved, ONCE_DELIVERED_FAITH);

        let corrupted = deposit
            .contend_earnestly(ONCE_DELIVERED_FAITH, true)
            .expect_err("lascivious distortion rejected");
        amen!(corrupted.reason.contains("unmodified"));
    }

    #[test]
    fn michael_restraint_snatching_brands_and_doxology() {
        let dispute = ArchangelMichael::dispute_body_of_moses();
        amen!(!dispute.brought_railing_accusation);
        amen!(dispute.utterance, "The Lord rebuke thee");

        let snatched = snatch_brand_from_fire(BrandInFire {
            soul: "Deceived One",
        });
        amen!(snatched.soul, "Deceived One");
        amen!(snatched.saved_from_fire);
        amen!(snatched.garment_spotted_hated);

        let kept = EternalDoxology::AMEN.keep_from_falling("Church");
        amen!(kept.kept_from_falling);
        amen!(kept.faultless_before_glory);
        amen!(kept.exceeding_joy);
    }
}
