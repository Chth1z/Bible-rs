//! # Book 76: Prayer of Manasseh (1 Chapter, 15 Verses)
//!
//! Single-chapter penitential masterpiece of King Manasseh of Judah bound in
//! Babylonian iron chains (cf. 2 Chronicles 33:11–13):
//! - **vv. 1–4**: Invocation of the Almighty Creator who bound the sea by His word
//!   and sealed the deep by His glorious Name.
//! - **vv. 5–8**: Unsearchable mercy promised not for the sinless patriarchs, but
//!   explicitly appointed as repentance for sinners.
//! - **vv. 9–10**: Confession of sins outnumbering the sands of the sea beneath
//!   crushing iron bands that prevent lifting the head.
//! - **vv. 11–13**: **"Bowing the knee of my heart"** — type-level transition from
//!   `ChainedKing<Unrepentant>` to `ChainedKing<Forgiven>`.
//! - **vv. 14–15**: Restoration not by merit but by abundant mercy, issuing in
//!   lifelong praise joined to the heavenly host.

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence, Sin, Word};

pub const BOOK_ID: u8 = 76;
pub const NAME: &str = "Prayer of Manasseh";
pub const CHAPTERS: u16 = 1;
pub const VERSE_COUNT: u8 = 15;
pub const PATTERN: &str = "ChainedKing<Unrepentant -> Forgiven> typestate / Sea-sand Sin ledger / Bow-knee-of-heart restoration";

pub const BOW_KNEE_OF_HEART: &str =
    "And now I bend the knee of my heart, beseeching thee for thy kindness";
pub const ETERNAL_DOXOLOGY: &str =
    "For all the host of heaven sings thy praise, and thine is the glory forever. Amen.";
pub const SEA_SAND_BENCHMARK: u64 = 1_000_000_000;

// --- Structural Map of All 15 Verses ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrayerMovement {
    CreatorMajesty,
    PromiseOfMercy,
    RepentanceForSinners,
    ConfessionInChains,
    KneeOfHeart,
    EternalDoxology,
}

impl PrayerMovement {
    pub const ALL: [Self; 6] = [
        Self::CreatorMajesty,
        Self::PromiseOfMercy,
        Self::RepentanceForSinners,
        Self::ConfessionInChains,
        Self::KneeOfHeart,
        Self::EternalDoxology,
    ];

    pub const fn verse_count(self) -> u8 {
        match self {
            Self::CreatorMajesty => 4,       // vv. 1-4
            Self::PromiseOfMercy => 3,       // vv. 5-7
            Self::RepentanceForSinners => 1, // v. 8
            Self::ConfessionInChains => 2,   // vv. 9-10
            Self::KneeOfHeart => 3,          // vv. 11-13
            Self::EternalDoxology => 2,      // vv. 14-15
        }
    }

    pub const fn reference(self) -> &'static str {
        match self {
            Self::CreatorMajesty => "Prayer of Manasseh 1-4",
            Self::PromiseOfMercy => "Prayer of Manasseh 5-7",
            Self::RepentanceForSinners => "Prayer of Manasseh 8",
            Self::ConfessionInChains => "Prayer of Manasseh 9-10",
            Self::KneeOfHeart => "Prayer of Manasseh 11-13",
            Self::EternalDoxology => "Prayer of Manasseh 14-15",
        }
    }
}

// --- vv. 1-4: Almighty Creator Who Bound the Sea and Sealed the Deep ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatorInvocation {
    pub divine_essence: &'static Essence,
    pub patriarchs: [&'static str; 3],
    pub sea_shackle_word: Word,
    pub abyss_sealed_by_name: bool,
    pub wrath_unendurable: bool,
    pub mercy_immeasurable: bool,
}

impl CreatorInvocation {
    /// Prayer of Manasseh 1-4 — God of Abraham, Isaac, and Jacob who shackled
    /// the sea by His word of command and sealed the deep by His glorious Name.
    pub const fn address_almighty() -> Self {
        Self {
            divine_essence: &DIVINE_ESSENCE,
            patriarchs: ["Abraham", "Isaac", "Jacob"],
            sea_shackle_word: Word("Thou hast shackled the sea by thy word of command"),
            abyss_sealed_by_name: true,
            wrath_unendurable: true,
            mercy_immeasurable: true,
        }
    }

    pub const fn honors_sovereign_creator(&self) -> bool {
        self.abyss_sealed_by_name && self.wrath_unendurable && self.mercy_immeasurable
    }
}

// --- vv. 5-8: Mercy Appointed for Sinners, Not the Sinless Patriarchs ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineCompassion {
    pub compassionate: bool,
    pub long_suffering: bool,
    pub abundant_in_mercy: bool,
    pub relents_over_human_suffering: bool,
}

impl DivineCompassion {
    /// Prayer of Manasseh 7 — Fourfold covenant character of the Most High.
    pub const fn revealed_character() -> Self {
        Self {
            compassionate: true,
            long_suffering: true,
            abundant_in_mercy: true,
            relents_over_human_suffering: true,
        }
    }

    pub const fn promises_forgiveness_to_penitent(&self) -> bool {
        self.compassionate
            && self.long_suffering
            && self.abundant_in_mercy
            && self.relents_over_human_suffering
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralStanding {
    RighteousPatriarch(&'static str),
    PenitentTransgressor(&'static str),
}

/// Prayer of Manasseh 8 — Repentance was not appointed for Abraham, Isaac, and Jacob,
/// but specifically for sinners who cry out to the Lord.
pub const fn repentance_appointed_for(standing: MoralStanding) -> bool {
    matches!(standing, MoralStanding::PenitentTransgressor(_))
}

// --- vv. 9-15: ChainedKing<Unrepentant> -> bow_knee_of_heart() -> ChainedKing<Forgiven> ---

#[derive(Debug)]
pub struct Unrepentant;
#[derive(Debug)]
pub struct Forgiven;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoredMonarch {
    pub king: &'static str,
    pub throne_city: &'static str,
    pub sins_forgiven: usize,
    pub saved_by_merit: bool,
    pub praises_all_days_of_life: bool,
    pub doxology: &'static str,
}

/// King Manasseh bound in iron chains in Babylon (Prayer of Manasseh 9-15).
///
/// A `ChainedKing<Unrepentant>` cannot call `receive_restoration()` without first
/// humbling himself and calling [`ChainedKing::bow_knee_of_heart`]:
///
/// ```compile_fail
/// use bible_orthodox::prayer_of_manasseh::{ChainedKing, Unrepentant};
///
/// let captive: ChainedKing<Unrepentant> = ChainedKing::bound_in_babylon("Manasseh");
/// let _restored = captive.receive_restoration();
/// ```
#[derive(Debug)]
pub struct ChainedKing<State> {
    pub king: &'static str,
    pub exile_city: &'static str,
    iron_chains_locked: bool,
    head_bent_under_iron: bool,
    transgression_magnitude: u64,
    sins: Vec<Sin>,
    forgiven_count: usize,
    knee_of_heart_bent: bool,
    _state: PhantomData<State>,
}

impl ChainedKing<Unrepentant> {
    /// Prayer of Manasseh 9-10 (2 Chronicles 33:1-11) — Captive king weighed down
    /// by iron bands, burdened by transgressions outnumbering the sands of the sea.
    pub fn bound_in_babylon(king: &'static str) -> Self {
        Self {
            king,
            exile_city: "Babylon",
            iron_chains_locked: true,
            head_bent_under_iron: true,
            transgression_magnitude: SEA_SAND_BENCHMARK + 1,
            sins: vec![
                Sin::new(
                    "Prayer of Manasseh 9",
                    "Sins more than the sands of the sea",
                ),
                Sin::new("Prayer of Manasseh 10", "Set up abominations and idols"),
                Sin::new(
                    "Prayer of Manasseh 10",
                    "Multiplied offenses provoking wrath",
                ),
                Sin::new(
                    "Prayer of Manasseh 12",
                    "Known transgressions and iniquities",
                ),
            ],
            forgiven_count: 0,
            knee_of_heart_bent: false,
            _state: PhantomData,
        }
    }

    pub fn confess_additional_sin(&mut self, reference: &'static str, transgression: &'static str) {
        self.sins.push(Sin::new(reference, transgression));
        self.transgression_magnitude = self.transgression_magnitude.saturating_add(1);
    }

    pub const fn is_bound_in_iron(&self) -> bool {
        self.iron_chains_locked
    }

    /// Prayer of Manasseh 9-10 — Unworthy to look up and see the height of heaven.
    pub const fn can_lift_head_to_heaven(&self) -> bool {
        !self.head_bent_under_iron
    }

    /// Prayer of Manasseh 9 — Transgressions exceed the number of the sand of the sea.
    pub const fn sins_more_than_sea_sand(&self) -> bool {
        self.transgression_magnitude > SEA_SAND_BENCHMARK
    }

    pub fn confessed_sin_count(&self) -> usize {
        self.sins.len()
    }

    /// Prayer of Manasseh 11-13 — Bends the knee of the heart, acknowledges every
    /// transgression, surrenders ownership of all `Sin` to divine mercy, and passes
    /// from [`Unrepentant`] into [`Forgiven`].
    pub fn bow_knee_of_heart(self) -> ChainedKing<Forgiven> {
        let count = self.sins.len();
        drop(self.sins);
        ChainedKing {
            king: self.king,
            exile_city: self.exile_city,
            iron_chains_locked: false,
            head_bent_under_iron: false,
            transgression_magnitude: 0,
            sins: Vec::new(),
            forgiven_count: count,
            knee_of_heart_bent: true,
            _state: PhantomData,
        }
    }
}

impl ChainedKing<Forgiven> {
    pub const fn is_forgiven(&self) -> bool {
        self.knee_of_heart_bent && !self.iron_chains_locked
    }

    pub const fn sins_forgiven(&self) -> usize {
        self.forgiven_count
    }

    /// Prayer of Manasseh 14 — Saved unworthy as he is, strictly by abundant mercy.
    pub const fn saved_by_merit(&self) -> bool {
        false
    }

    /// Prayer of Manasseh 14-15 (2 Chronicles 33:13) — Restored from Babylonian chains
    /// to Jerusalem to praise the Lord continually all the days of his life.
    pub fn receive_restoration(self) -> RestoredMonarch {
        RestoredMonarch {
            king: self.king,
            throne_city: "Jerusalem",
            sins_forgiven: self.forgiven_count,
            saved_by_merit: self.saved_by_merit(),
            praises_all_days_of_life: self.knee_of_heart_bent,
            doxology: ETERNAL_DOXOLOGY,
        }
    }
}

pub fn execute() -> BookWitness {
    let total_verses: u8 = PrayerMovement::ALL.iter().map(|m| m.verse_count()).sum();
    let structure_ok = total_verses == VERSE_COUNT;

    let creator = CreatorInvocation::address_almighty();
    let compassion = DivineCompassion::revealed_character();
    let vv1_8_ok = creator.honors_sovereign_creator()
        && creator.divine_essence.name == DIVINE_ESSENCE.name
        && compassion.promises_forgiveness_to_penitent()
        && !repentance_appointed_for(MoralStanding::RighteousPatriarch("Abraham"))
        && repentance_appointed_for(MoralStanding::PenitentTransgressor("Manasseh"));

    let captive = ChainedKing::bound_in_babylon("Manasseh");
    let vv9_10_ok = captive.is_bound_in_iron()
        && !captive.can_lift_head_to_heaven()
        && captive.sins_more_than_sea_sand()
        && captive.confessed_sin_count() == 4;

    let forgiven = captive.bow_knee_of_heart();
    let vv11_13_ok = forgiven.is_forgiven()
        && forgiven.sins_forgiven() == 4
        && !forgiven.saved_by_merit()
        && BOW_KNEE_OF_HEART.contains("knee of my heart");

    let restored = forgiven.receive_restoration();
    let vv14_15_ok = restored.king == "Manasseh"
        && restored.throne_city == "Jerusalem"
        && restored.sins_forgiven == 4
        && !restored.saved_by_merit
        && restored.praises_all_days_of_life
        && restored.doxology == ETERNAL_DOXOLOGY;

    let passed = structure_ok && vv1_8_ok && vv9_10_ok && vv11_13_ok && vv14_15_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn prayer_of_manasseh_witness_and_penitential_typestate() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut king = ChainedKing::bound_in_babylon("Manasseh");
        king.confess_additional_sin("2 Chronicles 33:6", "Practiced sorcery and divination");
        amen!(king.confessed_sin_count(), 5);
        amen!(king.sins_more_than_sea_sand());
        amen!(king.is_bound_in_iron());
        amen!(!king.can_lift_head_to_heaven());

        let forgiven = king.bow_knee_of_heart();
        amen!(forgiven.is_forgiven());
        amen!(forgiven.sins_forgiven(), 5);
        amen!(!forgiven.saved_by_merit());

        let restored = forgiven.receive_restoration();
        amen!(restored.throne_city, "Jerusalem");
        amen!(restored.sins_forgiven, 5);
        amen!(restored.praises_all_days_of_life);
    }

    #[test]
    fn patriarch_vs_sinner_and_fifteen_verse_structure() {
        for patriarch in ["Abraham", "Isaac", "Jacob"] {
            amen!(!repentance_appointed_for(
                MoralStanding::RighteousPatriarch(patriarch)
            ));
        }
        amen!(repentance_appointed_for(
            MoralStanding::PenitentTransgressor("Manasseh")
        ));

        let verse_sum: u8 = PrayerMovement::ALL.iter().map(|m| m.verse_count()).sum();
        amen!(verse_sum, VERSE_COUNT);
        for movement in PrayerMovement::ALL {
            amen!(movement.reference().contains("Prayer of Manasseh"));
        }

        let incomplete_compassion = DivineCompassion {
            compassionate: true,
            long_suffering: true,
            abundant_in_mercy: false,
            relents_over_human_suffering: true,
        };
        amen!(!incomplete_compassion.promises_forgiveness_to_penitent());
    }
}
