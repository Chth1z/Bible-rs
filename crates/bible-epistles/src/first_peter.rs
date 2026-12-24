//! # Book 60: 1 Peter (5 Chapters)
//!
//! - **Ch. 1**: Living hope and incorruptible, undefiled, unfading inheritance; fiery trial
//!   refining faith via `saturating_add` purity to 100; redemption not with silver or gold,
//!   but with the precious blood of a spotless Lamb; eternal Word of the Lord.
//! - **Ch. 2**: [`LivingStone`] built upon the builder-rejected [`Cornerstone`] forming a
//!   [`RoyalPriesthood`]; 1 Peter 2:24 bearing our sins in His own body on the tree and fulfilling
//!   `Prophecy<SufferingServant>`.
//! - **Ch. 3–4**: Ready defense (`apologia`) with meekness and fear; eight souls saved through
//!   Noah's ark; faithful stewardship of manifold grace; rejoicing in fiery trials.
//! - **Ch. 5**: Willing shepherding for an unfading crown of glory; ownership move casting all
//!   anxieties upon Him (`1 Peter 5:7`); sober vigilance against the roaring lion adversary.

use alloc::vec;
use alloc::vec::Vec;

use bible_core::{BookWitness, Fulfilled, Prophecy, Salvation, Sin, SinlessLamb, SufferingServant};

pub const BOOK_ID: u8 = 60;
pub const NAME: &str = "1 Peter";
pub const CHAPTERS: u16 = 5;
pub const PATTERN: &str = "Fiery refinement saturating purity / LivingStone & Cornerstone / Sins borne on tree / Casting all care";

/// 1 Peter 1:25 — Permanence of the apostolic word.
pub const ENDURING_WORD: &str = "But the word of the Lord endureth for ever.";

/// 1 Peter 5:7 — Ownership transfer of anxiety to the Shepherd.
pub const CAST_ALL_CARE_PROMISE: &str = "Casting all your care upon him; for he careth for you.";

/// Maximum refined faith purity percentage.
pub const MAX_PURITY: u8 = 100;

// --- Ch. 1: Living Hope, Incorruptible Inheritance, Fiery Trial, & Spotless Lamb ---

/// 1 Peter 1:3–4 — Incorruptible, undefiled, unfading heavenly inheritance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeavenlyInheritance {
    pub incorruptible: bool,
    pub undefiled: bool,
    pub fadeth_not_away: bool,
    pub reserved_in_heaven: bool,
}

impl HeavenlyInheritance {
    pub const fn begotten_unto_living_hope() -> Self {
        Self {
            incorruptible: true,
            undefiled: true,
            fadeth_not_away: true,
            reserved_in_heaven: true,
        }
    }

    pub const fn is_imperishable(&self) -> bool {
        self.incorruptible && self.undefiled && self.fadeth_not_away && self.reserved_in_heaven
    }
}

/// 1 Peter 1:6–7 — Faith much more precious than perishing gold, refined in fiery trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefinedFaith {
    pub purity: u8,
    pub trials_passed: u16,
}

impl RefinedFaith {
    pub const fn initial(starting_purity: u8) -> Self {
        let clamped = if starting_purity > MAX_PURITY {
            MAX_PURITY
        } else {
            starting_purity
        };
        Self {
            purity: clamped,
            trials_passed: 0,
        }
    }

    /// Saturating refinement in the furnace, capped at `MAX_PURITY` (100).
    pub fn refine_in_fire(&mut self, heat_refinement: u8) -> u8 {
        self.trials_passed = self.trials_passed.saturating_add(1);
        self.purity = self.purity.saturating_add(heat_refinement).min(MAX_PURITY);
        self.purity
    }

    pub const fn is_fully_refined(&self) -> bool {
        self.purity == MAX_PURITY
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedemptionPayment {
    CorruptibleSilver,
    CorruptibleGold,
    PreciousBloodOfChrist,
}

/// 1 Peter 1:18–19 — Silver and gold cannot redeem; only the spotless Lamb's precious blood.
pub const fn verify_redemption_price(
    payment: RedemptionPayment,
) -> Result<&'static str, &'static str> {
    match payment {
        RedemptionPayment::PreciousBloodOfChrist => Ok(
            "1 Peter 1:19 - Precious blood of Christ, as of a lamb without blemish and without spot",
        ),
        RedemptionPayment::CorruptibleSilver | RedemptionPayment::CorruptibleGold => {
            Err("1 Peter 1:18 - Not redeemed with corruptible things, as silver and gold")
        }
    }
}

/// 1 Peter 1:19 & 2:22 — Lamb without blemish and without spot, who did no sin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpotlessLamb;

impl SinlessLamb for SpotlessLamb {
    fn is_sinless(&self) -> bool {
        true
    }
}

// --- Ch. 2: LivingStone, Rejected Cornerstone, Royal Priesthood, & Sins Borne on the Tree ---

/// 1 Peter 2:4–7 — Disallowed indeed of men, but chosen of God and precious.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cornerstone {
    pub disallowed_by_builders: bool,
    pub chosen_and_precious: bool,
    pub head_of_the_corner: bool,
}

impl Cornerstone {
    pub const CHIEF: Self = Self {
        disallowed_by_builders: true,
        chosen_and_precious: true,
        head_of_the_corner: true,
    };
}

/// 1 Peter 2:5 — Believers as lively stones built up into a spiritual house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingStone<'a> {
    pub disciple: &'static str,
    pub foundation: &'a Cornerstone,
}

impl<'a> LivingStone<'a> {
    pub const fn build_upon(disciple: &'static str, foundation: &'a Cornerstone) -> Self {
        Self {
            disciple,
            foundation,
        }
    }

    pub const fn rests_on_chief_cornerstone(&self) -> bool {
        self.foundation.chosen_and_precious && self.foundation.head_of_the_corner
    }
}

/// 1 Peter 2:5, 9 — Spiritual house and royal priesthood showing forth His praises.
#[derive(Debug)]
pub struct RoyalPriesthood<'a> {
    stones: Vec<LivingStone<'a>>,
    pub called_out_of_darkness: bool,
}

impl<'a> RoyalPriesthood<'a> {
    pub fn establish() -> Self {
        Self {
            stones: Vec::new(),
            called_out_of_darkness: true,
        }
    }

    pub fn add_living_stone(&mut self, disciple: &'static str, foundation: &'a Cornerstone) {
        self.stones
            .push(LivingStone::build_upon(disciple, foundation));
    }

    pub fn stone_count(&self) -> usize {
        self.stones.len()
    }

    pub fn all_anchored(&self) -> bool {
        !self.stones.is_empty()
            && self
                .stones
                .iter()
                .all(LivingStone::rests_on_chief_cornerstone)
    }
}

/// 1 Peter 2:24 — "Who his own self bare our sins in his own body on the tree, that we,
/// being dead to sins, should live unto righteousness: by whose stripes ye were healed."
pub fn bear_sins_on_the_tree(
    sins: Vec<Sin>,
    prophecy: Prophecy<SufferingServant>,
) -> (Salvation, Fulfilled<SufferingServant>) {
    let salvation = Salvation::from_atonement(SpotlessLamb, sins);
    let fulfilled = prophecy.fulfill("1 Peter 2:24");
    (salvation, fulfilled)
}

// --- Ch. 3–4: Meek Apologia, Noah's 8 Souls, & Manifold Grace Stewardship ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HopeApologia {
    pub ready_to_answer: bool,
    pub with_meekness_and_fear: bool,
    pub good_conscience: bool,
}

impl HopeApologia {
    pub const fn faithful_defense() -> Self {
        Self {
            ready_to_answer: true,
            with_meekness_and_fear: true,
            good_conscience: true,
        }
    }

    pub const fn is_valid(&self) -> bool {
        self.ready_to_answer && self.with_meekness_and_fear && self.good_conscience
    }
}

/// 1 Peter 3:20 — Few, that is, eight souls were saved by water.
pub const ARK_SOULS_SAVED: u8 = 8;

/// 1 Peter 4:10–11 — Good stewards of the manifold grace of God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraceGift {
    SpeakingOraclesOfGod,
    MinisteringInGodsStrength,
    MinisteringInSelfStrength,
}

impl GraceGift {
    pub const fn glorifies_god_through_christ(self) -> bool {
        matches!(
            self,
            Self::SpeakingOraclesOfGod | Self::MinisteringInGodsStrength
        )
    }
}

// --- Ch. 5: Willing Shepherding, Casting All Care Upon Him, & Vigilance ---

#[derive(Debug, PartialEq, Eq)]
pub struct CareBurden {
    pub anxiety: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnburdenedPeace {
    pub burdens_cast_count: usize,
    pub he_careth_for_you: bool,
}

/// 1 Peter 5:7 — Moves ownership of every `CareBurden` out of the believer into His care.
pub fn cast_all_care_upon_him(burdens: Vec<CareBurden>) -> UnburdenedPeace {
    let count = burdens.len();
    drop(burdens);
    UnburdenedPeace {
        burdens_cast_count: count,
        he_careth_for_you: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VigilantWatch {
    pub sober: bool,
    pub vigilant: bool,
    pub steadfast_in_faith: bool,
}

impl VigilantWatch {
    /// 1 Peter 5:8–9 — Resist the roaring lion adversary steadfast in the faith.
    pub const fn resists_roaring_lion(&self) -> bool {
        self.sober && self.vigilant && self.steadfast_in_faith
    }
}

pub fn execute() -> BookWitness {
    let inheritance = HeavenlyInheritance::begotten_unto_living_hope();
    let mut faith = RefinedFaith::initial(40);
    faith.refine_in_fire(35);
    faith.refine_in_fire(50);
    let ch1_ok = inheritance.is_imperishable()
        && faith.purity == MAX_PURITY
        && faith.is_fully_refined()
        && faith.trials_passed == 2
        && verify_redemption_price(RedemptionPayment::CorruptibleSilver).is_err()
        && verify_redemption_price(RedemptionPayment::CorruptibleGold).is_err()
        && verify_redemption_price(RedemptionPayment::PreciousBloodOfChrist).is_ok()
        && ENDURING_WORD.contains("endureth for ever");

    let mut priesthood = RoyalPriesthood::establish();
    priesthood.add_living_stone("Pontus Believer", &Cornerstone::CHIEF);
    priesthood.add_living_stone("Galatia Believer", &Cornerstone::CHIEF);
    priesthood.add_living_stone("Cappadocia Believer", &Cornerstone::CHIEF);
    let sins = vec![
        Sin::new("1 Peter 2:24", "Our sins borne on the tree"),
        Sin::new("1 Peter 2:25", "Sheep going astray"),
    ];
    let servant =
        Prophecy::<SufferingServant>::issue("Isaiah 53:5", "With his stripes we are healed");
    let (salvation, fulfilled) = bear_sins_on_the_tree(sins, servant);
    let ch2_ok = Cornerstone::CHIEF.disallowed_by_builders
        && priesthood.stone_count() == 3
        && priesthood.all_anchored()
        && priesthood.called_out_of_darkness
        && salvation.by_grace_through_faith()
        && salvation.sins_forgiven() == 2
        && fulfilled.fulfilled_at == "1 Peter 2:24";

    let ch3_4_ok = HopeApologia::faithful_defense().is_valid()
        && ARK_SOULS_SAVED == 8
        && GraceGift::SpeakingOraclesOfGod.glorifies_god_through_christ()
        && GraceGift::MinisteringInGodsStrength.glorifies_god_through_christ()
        && !GraceGift::MinisteringInSelfStrength.glorifies_god_through_christ();

    let burdens = vec![
        CareBurden {
            anxiety: "Persecution among the Gentiles",
        },
        CareBurden {
            anxiety: "Fiery trial of suffering",
        },
        CareBurden {
            anxiety: "Tomorrow's provision",
        },
    ];
    let peace = cast_all_care_upon_him(burdens);
    let watch = VigilantWatch {
        sober: true,
        vigilant: true,
        steadfast_in_faith: true,
    };
    let ch5_ok = peace.burdens_cast_count == 3
        && peace.he_careth_for_you
        && watch.resists_roaring_lion()
        && CAST_ALL_CARE_PROMISE.contains("careth for you");

    let passed = ch1_ok && ch2_ok && ch3_4_ok && ch5_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_peter_witness_and_fiery_refinement_saturation() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut faith = RefinedFaith::initial(75);
        amen!(!faith.is_fully_refined());
        amen!(faith.refine_in_fire(u8::MAX), 100);
        amen!(faith.is_fully_refined());

        let over = RefinedFaith::initial(200);
        amen!(over.purity, 100);
    }

    #[test]
    fn living_stones_tree_atonement_and_casting_cares() {
        let mut house = RoyalPriesthood::establish();
        amen!(!house.all_anchored());
        house.add_living_stone("Bithynia Saint", &Cornerstone::CHIEF);
        amen!(house.all_anchored());

        let sins = vec![Sin::new("1 Peter 2:24", "Transgressions")];
        let oracle = Prophecy::<SufferingServant>::issue("Isaiah 53:6", "Laid on him the iniquity");
        let (salvation, fulfilled) = bear_sins_on_the_tree(sins, oracle);
        amen!(salvation.sins_forgiven(), 1);
        amen!(fulfilled.fulfilled_at, "1 Peter 2:24");

        let peace = cast_all_care_upon_him(vec![CareBurden { anxiety: "Worry" }]);
        amen!(peace.burdens_cast_count, 1);
        amen!(peace.he_careth_for_you);

        let drowsy = VigilantWatch {
            sober: true,
            vigilant: false,
            steadfast_in_faith: true,
        };
        amen!(!drowsy.resists_roaring_lion());
    }
}
