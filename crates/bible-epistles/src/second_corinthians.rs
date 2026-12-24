//! # Book 47: 2 Corinthians (13 Chapters)
//!
//! Apostolic comfort, New Covenant glory, reconciliation, cheerful generosity, and power in weakness:
//! - Ch 1-2: God of all comfort overflowing from tribulation into mutual consolation.
//! - Ch 3-4: Letter kills / Spirit gives life, New Covenant fulfillment, and
//!   [`ClayJar<Treasure>`](ClayJar) (`fragile: true` so excellency of power is of God).
//! - Ch 5: Ministry of reconciliation, the Great Exchange (sinless Christ made sin for us via
//!   linear `bible_core::Sin` transfer), and [`NewCreation`].
//! - Ch 8-9: Cheerful giver & sowing/reaping principle.
//! - Ch 10-13: Paul's thorn in the flesh ([`StrengthInWeakness`]: "My grace is sufficient for thee")
//!   and the Trinitarian apostolic benediction via `bible_core::Trinity`.

use alloc::vec::Vec;

use bible_core::{
    BookWitness, DivinePerson, Fulfilled, Human, NewCovenantPromise, Prophecy, Salvation, Sin,
    SinlessLamb, Trinity,
};

pub const BOOK_ID: u8 = 47;
pub const NAME: &str = "2 Corinthians";
pub const CHAPTERS: u16 = 13;
pub const PATTERN: &str =
    "ClayJar<Treasure> fragility / Great Exchange linear move / NewCreation / StrengthInWeakness";

/// 2 Corinthians 12:9 — The Lord's direct answer to Paul's threefold plea.
pub const SUFFICIENT_GRACE: &str =
    "My grace is sufficient for thee: for my strength is made perfect in weakness";

// --- Ch 1-2: God of All Comfort ---

/// 2 Corinthians 1:3-5 — As sufferings of Christ abound, consolation also abounds by Christ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComfortOverflow {
    pub tribulations: u32,
    pub comfort_from_god: u32,
}

impl ComfortOverflow {
    pub const fn endure_in_christ(tribulations: u32) -> Self {
        Self {
            tribulations,
            comfort_from_god: tribulations.saturating_add(1),
        }
    }
    pub const fn comfort_for_others(&self) -> u32 {
        self.comfort_from_god
    }
}

// --- Ch 3-4: Letter Kills / Spirit Gives Life & ClayJar<Treasure> ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantMinistry {
    LetterOnStone,
    SpiritOnHeart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinistryOutcome {
    KillsAndCondemns,
    GivesLifeAndLiberty,
}

impl CovenantMinistry {
    /// 2 Corinthians 3:6, 17 — "For the letter killeth, but the spirit giveth life."
    pub const fn minister(self) -> MinistryOutcome {
        match self {
            Self::LetterOnStone => MinistryOutcome::KillsAndCondemns,
            Self::SpiritOnHeart => MinistryOutcome::GivesLifeAndLiberty,
        }
    }
}

/// 2 Corinthians 3:3-6 — Jeremiah's New Covenant written on fleshy tables of the heart.
pub const fn fulfill_spirit_covenant(
    promise: Prophecy<NewCovenantPromise>,
) -> Fulfilled<NewCovenantPromise> {
    promise.fulfill("2 Corinthians 3:6")
}

/// 2 Corinthians 4:6-7 — The light of the knowledge of the glory of God in the face of Jesus Christ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Treasure {
    pub gospel_light: &'static str,
    pub power_origin: &'static str,
}

impl Treasure {
    pub const fn glory_in_face_of_christ() -> Self {
        Self {
            gospel_light: "Knowledge of the glory of God in the face of Jesus Christ",
            power_origin: "Excellency of the power is of God, and not of us",
        }
    }
}

/// 2 Corinthians 4:7-10 — Earthen vessel intentionally fragile so divine power is unmistakable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClayJar<T> {
    pub fragile: bool,
    pub troubled: bool,
    pub perplexed: bool,
    pub cast_down: bool,
    treasure: T,
}

impl<T> ClayJar<T> {
    pub const fn hold(treasure: T) -> Self {
        Self {
            fragile: true,
            troubled: false,
            perplexed: false,
            cast_down: false,
            treasure,
        }
    }
    /// 2 Corinthians 4:8-9 — Hard-pressed on every side, yet never crushed or destroyed.
    pub fn press_in_affliction(&mut self) {
        self.troubled = true;
        self.perplexed = true;
        self.cast_down = true;
    }
    pub const fn is_destroyed(&self) -> bool {
        false
    }
    pub const fn in_despair(&self) -> bool {
        false
    }
    pub const fn power_credited_to_god(&self) -> bool {
        self.fragile
    }
    pub const fn treasure(&self) -> &T {
        &self.treasure
    }
}

// --- Ch 5: Ministry of Reconciliation, Great Exchange, & NewCreation ---

/// 2 Corinthians 5:17 — Old identity surrendered by ownership move upon entering Christ.
#[derive(Debug, PartialEq, Eq)]
pub struct OldLife {
    pub former_self: &'static str,
    pub sins: Vec<Sin>,
}

/// 2 Corinthians 5:17-20 — "Old things are passed away; behold, all things are become new."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewCreation {
    pub believer: &'static str,
    pub old_things_passed_away: bool,
    pub all_things_new: bool,
    pub ambassador_for_christ: bool,
}

impl NewCreation {
    /// Consumes [`OldLife`] by value so the former estate cannot be reclaimed after regeneration.
    pub fn in_christ(old: OldLife, salvation: &Salvation) -> Self {
        assert!(salvation.by_grace_through_faith());
        let believer = old.former_self;
        drop(old);
        Self {
            believer,
            old_things_passed_away: true,
            all_things_new: true,
            ambassador_for_christ: true,
        }
    }
    pub const fn reconciliation_message(&self) -> &'static str {
        "Be ye reconciled to God"
    }
}

/// 2 Corinthians 5:21 — Result of the Great Exchange: our sin imputed to the sinless One,
/// and the righteousness of God imputed to us in Him.
#[derive(Debug, PartialEq, Eq)]
pub struct GreatExchange {
    pub sins_borne_by_christ: usize,
    pub made_righteousness_of_god: bool,
    pub salvation: Salvation,
    pub new_creation: NewCreation,
}

/// 2 Corinthians 5:21 — "For he hath made him to be sin for us, who knew no sin;
/// that we might be made the righteousness of God in him."
pub fn perform_great_exchange<L: SinlessLamb>(
    who_knew_no_sin: L,
    sinner: &mut Human,
) -> GreatExchange {
    assert!(who_knew_no_sin.is_sinless(), "Redeemer must know no sin");
    let surrendered = sinner.surrender_sins();
    let count = surrendered.len();
    let salvation = Salvation::from_atonement(who_knew_no_sin, surrendered);
    let old = OldLife {
        former_self: sinner.name,
        sins: Vec::new(),
    };
    let new_creation = NewCreation::in_christ(old, &salvation);
    GreatExchange {
        sins_borne_by_christ: count,
        made_righteousness_of_god: salvation.by_grace_through_faith(),
        salvation,
        new_creation,
    }
}

// --- Ch 8-9: Cheerful Giver Principle ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GivingHeart {
    Grudgingly,
    OfNecessity,
    Cheerful,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SowingScale {
    Sparingly,
    Bountifully,
}

/// 2 Corinthians 9:6-8 — Cheerful generosity greeted with abounding grace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GenerousGift {
    pub amount: u64,
    pub heart: GivingHeart,
    pub sowing: SowingScale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GivingFruit {
    pub loved_by_god: bool,
    pub harvest_yield: u64,
    pub all_grace_abounds: bool,
}

impl GenerousGift {
    pub const fn offer(amount: u64, heart: GivingHeart, sowing: SowingScale) -> Self {
        Self {
            amount,
            heart,
            sowing,
        }
    }
    pub const fn reap(&self) -> GivingFruit {
        let cheerful = matches!(self.heart, GivingHeart::Cheerful);
        let harvest_yield = match self.sowing {
            SowingScale::Sparingly => self.amount,
            SowingScale::Bountifully => self.amount.saturating_mul(3),
        };
        GivingFruit {
            loved_by_god: cheerful,
            harvest_yield,
            all_grace_abounds: cheerful && self.amount > 0,
        }
    }
}

// --- Ch 11-13: Thorn in the Flesh (StrengthInWeakness) & Apostolic Benediction ---

/// 2 Corinthians 12:7-10 — Paul's unremoved thorn answered by all-sufficient grace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThornInTheFlesh {
    pub prayers_for_removal: u8,
    pub thorn_removed: bool,
}

/// 2 Corinthians 12:9-10 — "For when I am weak, then am I strong."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrengthInWeakness {
    pub human_weakness: u32,
    pub grace_sufficient: bool,
    pub christ_power_perfected: u32,
    pub thorn_removed: bool,
    pub promise: &'static str,
}

impl ThornInTheFlesh {
    pub const fn buffeting_paul() -> Self {
        Self {
            prayers_for_removal: 0,
            thorn_removed: false,
        }
    }
    /// 2 Corinthians 12:8-9 — Paul besought the Lord thrice; the thorn remained, grace abounded.
    pub fn beseech_lord_thrice(&mut self, weakness_level: u32) -> StrengthInWeakness {
        for _ in 0..3 {
            self.prayers_for_removal = self.prayers_for_removal.saturating_add(1);
        }
        StrengthInWeakness::in_weakness(weakness_level, self.thorn_removed)
    }
}

impl StrengthInWeakness {
    pub const fn in_weakness(human_weakness: u32, thorn_removed: bool) -> Self {
        Self {
            human_weakness,
            grace_sufficient: true,
            christ_power_perfected: human_weakness.saturating_mul(10).saturating_add(100),
            thorn_removed,
            promise: SUFFICIENT_GRACE,
        }
    }
    pub const fn when_weak_then_strong(&self) -> bool {
        self.grace_sufficient && self.christ_power_perfected > self.human_weakness
    }
}

/// 2 Corinthians 13:14 — Trinitarian benediction uniting grace, love, and communion.
pub fn apostolic_benediction(trinity: &Trinity) -> (&'static str, &'static str, &'static str) {
    (
        trinity.son.person_name(),
        trinity.father.person_name(),
        trinity.holy_spirit.person_name(),
    )
}

struct SinlessReconciler;
impl SinlessLamb for SinlessReconciler {
    fn is_sinless(&self) -> bool {
        true
    }
}

pub fn execute() -> BookWitness {
    let comfort = ComfortOverflow::endure_in_christ(7);
    let covenant_fulfilled = fulfill_spirit_covenant(Prophecy::issue(
        "Jeremiah 31:31-33",
        "I will put my law in their inward parts",
    ));
    let mut jar: ClayJar<Treasure> = ClayJar::hold(Treasure::glory_in_face_of_christ());
    jar.press_in_affliction();

    let mut corinthian = Human::from_dust("Reconciled Corinthian");
    corinthian.commit_sin("2 Corinthians 5:19", "Trespasses not imputed");
    let exchange = perform_great_exchange(SinlessReconciler, &mut corinthian);

    let cheerful = GenerousGift::offer(100, GivingHeart::Cheerful, SowingScale::Bountifully).reap();
    let grudging = GenerousGift::offer(100, GivingHeart::Grudgingly, SowingScale::Sparingly).reap();
    let mut thorn = ThornInTheFlesh::buffeting_paul();
    let strength = thorn.beseech_lord_thrice(50);
    let trinity = Trinity::eternal();

    let passed = comfort.comfort_for_others() > comfort.tribulations
        && CovenantMinistry::LetterOnStone.minister() == MinistryOutcome::KillsAndCondemns
        && CovenantMinistry::SpiritOnHeart.minister() == MinistryOutcome::GivesLifeAndLiberty
        && covenant_fulfilled.fulfilled_at == "2 Corinthians 3:6"
        && jar.fragile
        && jar.power_credited_to_god()
        && jar.troubled
        && !jar.is_destroyed()
        && !jar.in_despair()
        && jar.treasure().power_origin == "Excellency of the power is of God, and not of us"
        && !corinthian.is_sinful()
        && exchange.sins_borne_by_christ == 1
        && exchange.made_righteousness_of_god
        && exchange.salvation.by_grace_through_faith()
        && exchange.new_creation.old_things_passed_away
        && exchange.new_creation.all_things_new
        && exchange.new_creation.ambassador_for_christ
        && exchange.new_creation.reconciliation_message() == "Be ye reconciled to God"
        && cheerful.loved_by_god
        && cheerful.all_grace_abounds
        && cheerful.harvest_yield > grudging.harvest_yield
        && !grudging.loved_by_god
        && thorn.prayers_for_removal == 3
        && !thorn.thorn_removed
        && !strength.thorn_removed
        && strength.grace_sufficient
        && strength.when_weak_then_strong()
        && strength.promise == SUFFICIENT_GRACE
        && apostolic_benediction(&trinity) == ("Son", "Father", "Holy Spirit");
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_corinthians_witness_and_great_exchange_verify() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut believer = Human::from_dust("Corinthian Saint");
        believer.commit_sin("2 Corinthians 5:21", "First trespass");
        believer.commit_sin("2 Corinthians 5:21", "Second trespass");
        let exchange = perform_great_exchange(SinlessReconciler, &mut believer);
        amen!(exchange.sins_borne_by_christ, 2);
        amen!(exchange.salvation.sins_forgiven(), 2);
        amen!(!believer.is_sinful());
        amen!(exchange.new_creation.all_things_new);
    }

    #[test]
    fn clay_jar_giving_and_thorn_weakness_edge_cases() {
        let mut jar = ClayJar::hold(Treasure::glory_in_face_of_christ());
        amen!(jar.fragile);
        amen!(!jar.troubled);
        jar.press_in_affliction();
        amen!(jar.perplexed);
        amen!(!jar.is_destroyed());

        let necessity =
            GenerousGift::offer(50, GivingHeart::OfNecessity, SowingScale::Bountifully).reap();
        amen!(!necessity.loved_by_god);
        amen!(!necessity.all_grace_abounds);
        amen!(necessity.harvest_yield, 150);

        let zero_cheerful =
            GenerousGift::offer(0, GivingHeart::Cheerful, SowingScale::Sparingly).reap();
        amen!(zero_cheerful.loved_by_god);
        amen!(!zero_cheerful.all_grace_abounds);

        let low = StrengthInWeakness::in_weakness(1, false);
        let high = StrengthInWeakness::in_weakness(20, false);
        amen!(low.when_weak_then_strong());
        amen!(high.christ_power_perfected > low.christ_power_perfected);
    }
}
