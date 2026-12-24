//! # Song of Solomon (Book 22) — 8 Chapters of Antiphonal Covenant Love
//!
//! - **Ch. 1–8**: Antiphonal chorus of [`Beloved`], [`Shulamite`], and the Daughters of Jerusalem
//!   ([`SONG_MOVEMENTS`]) culminating in the mutual pledge (*"My beloved is mine, and I am his"*,
//!   Song 2:16, 6:3, 7:10).
//! - **Ch. 2**: Banquet banner of love (2:4), adjuration against premature awakening (2:7), and
//!   the vineyard filter catching the little foxes that spoil tender vines (2:15).
//! - **Ch. 4–5**: [`SealedGarden`] typestate (*"A garden inclosed... a spring shut up"*, 4:12)
//!   opened exclusively by the [`Beloved`] so its spices flow out (4:16–5:1).
//! - **Ch. 8:6–7**: Love strong as death, unquenchable by many waters ([`quench_love`]`(u128::MAX) == false`),
//!   and unforgable private-field [`TrueLove`] whose `TryFrom<WholeHouseWealth>` ALWAYS returns
//!   `Err(UtterlyDespised)`.

use alloc::vec;
use alloc::vec::Vec;
use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 22;
pub const NAME: &str = "Song of Solomon";
pub const CHAPTERS: u16 = 8;
pub const PATTERN: &str = "Private-field TrueLove covenant / TryFrom<WholeHouseWealth> -> Err(UtterlyDespised) / SealedGarden typestate / LittleFox filter";

/// Song of Solomon 2:16 — Mutual antiphonal covenant refrain.
pub const MUTUAL_COVENANT_PLEDGE: &str = "My beloved is mine, and I am his";

/// Song of Solomon 2:4 — Banner of the banqueting house.
pub const BANNER_OVER_ME: &str = "His banner over me was love";

/// Song of Solomon 8:6 — Strength of covenant love.
pub const LOVE_STRONG_AS_DEATH: &str = "Love is strong as death";

// ============================================================================
// Chapters 1–8: Antiphonal Voices & Mutual Covenant Participants
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    Beloved,
    Shulamite,
    DaughtersOfJerusalem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AntiphonalMovement {
    pub chapter: u8,
    pub speaker: Voice,
    pub refrain: &'static str,
}

/// Complete eight-chapter antiphonal arc spanning the Song of Solomon.
pub const SONG_MOVEMENTS: [AntiphonalMovement; 8] = [
    AntiphonalMovement {
        chapter: 1,
        speaker: Voice::Shulamite,
        refrain: "Thy love is better than wine",
    },
    AntiphonalMovement {
        chapter: 2,
        speaker: Voice::Shulamite,
        refrain: "My beloved is mine, and I am his",
    },
    AntiphonalMovement {
        chapter: 3,
        speaker: Voice::Shulamite,
        refrain: "I found him whom my soul loveth",
    },
    AntiphonalMovement {
        chapter: 4,
        speaker: Voice::Beloved,
        refrain: "A garden inclosed is my sister, my spouse",
    },
    AntiphonalMovement {
        chapter: 5,
        speaker: Voice::Shulamite,
        refrain: "Yea, he is altogether lovely",
    },
    AntiphonalMovement {
        chapter: 6,
        speaker: Voice::DaughtersOfJerusalem,
        refrain: "Whither is thy beloved gone, O thou fairest among women?",
    },
    AntiphonalMovement {
        chapter: 7,
        speaker: Voice::Shulamite,
        refrain: "I am my beloved's, and his desire is toward me",
    },
    AntiphonalMovement {
        chapter: 8,
        speaker: Voice::Shulamite,
        refrain: "Set me as a seal upon thine heart, for love is strong as death",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beloved {
    pub name: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shulamite {
    pub name: &'static str,
}

/// Song 2:7, 3:5, 8:4 — Charge not to stir up nor awake love until it please.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoveTiming {
    Premature,
    UntilLovePleases,
}

pub const fn awaken_love(timing: LoveTiming) -> Result<&'static str, &'static str> {
    match timing {
        LoveTiming::Premature => Err("Stir not up, nor awake my love, till he please"),
        LoveTiming::UntilLovePleases => Ok("The time of the singing of birds is come"),
    }
}

// ============================================================================
// Chapter 2:15: Catching the Little Foxes That Spoil the Vines
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VineyardElement {
    TenderGrape(&'static str),
    VineBlossom(&'static str),
    LittleFox(&'static str),
}

/// Song 2:15 — Filters out every [`VineyardElement::LittleFox`] while preserving tender vines.
pub fn guard_vineyard(mut elements: Vec<VineyardElement>) -> Vec<VineyardElement> {
    elements.retain(|item| !matches!(item, VineyardElement::LittleFox(_)));
    elements
}

pub fn count_little_foxes(elements: &[VineyardElement]) -> usize {
    elements
        .iter()
        .filter(|item| matches!(item, VineyardElement::LittleFox(_)))
        .count()
}

// ============================================================================
// Chapters 4–5: Sealed Garden Typestate ("A Garden Inclosed, A Fountain Sealed")
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Enclosed;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenToBeloved;

/// Song 4:12–5:1 — Typestate ensuring the enclosed garden opens exclusively for a [`Beloved`].
#[derive(Debug, PartialEq, Eq)]
pub struct SealedGarden<State> {
    spices: [&'static str; 4],
    spring_shut_up: bool,
    _state: PhantomData<State>,
}

impl Default for SealedGarden<Enclosed> {
    fn default() -> Self {
        Self::new()
    }
}

impl SealedGarden<Enclosed> {
    pub const fn new() -> Self {
        Self {
            spices: ["Spikenard", "Saffron", "Cinnamon", "Myrrh"],
            spring_shut_up: true,
            _state: PhantomData,
        }
    }

    pub const fn is_enclosed(&self) -> bool {
        self.spring_shut_up
    }
    pub const fn spice_count(&self) -> usize {
        self.spices.len()
    }

    /// Song 4:16–5:1 — "Let my beloved come into his garden, and eat his pleasant fruits."
    pub fn open_for_beloved(self, _beloved: &Beloved) -> SealedGarden<OpenToBeloved> {
        SealedGarden {
            spices: self.spices,
            spring_shut_up: false,
            _state: PhantomData,
        }
    }
}

impl SealedGarden<OpenToBeloved> {
    pub const fn is_enclosed(&self) -> bool {
        self.spring_shut_up
    }
    pub const fn flowing_spices(&self) -> &[&'static str; 4] {
        &self.spices
    }
}

// ============================================================================
// Chapter 8:6–7: Unforgable TrueLove, Unquenchable Waters, Despised Wealth
// ============================================================================

/// All the substance of a house offered in a futile attempt to buy love (Song 8:7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WholeHouseWealth {
    pub estates: u64,
    pub gold_talents: u64,
    pub silver_talents: u64,
}

impl WholeHouseWealth {
    pub const fn total_substance(&self) -> u128 {
        (self.estates as u128)
            .saturating_add(self.gold_talents as u128)
            .saturating_add(self.silver_talents as u128)
    }
}

/// Song 8:7 — Returned whenever [`WholeHouseWealth`] is offered for [`TrueLove`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtterlyDespised;

impl UtterlyDespised {
    pub const fn verdict(self) -> &'static str {
        "If a man would give all the substance of his house for love, it would utterly be contemned"
    }
}

/// Mutual covenant love set as a seal upon the heart (Song of Solomon 2:16, 8:6–7).
///
/// Its fields are strictly private so true love cannot be forged by struct literal or bought
/// with [`WholeHouseWealth`] — it can only be entered through [`TrueLove::covenant`].
///
/// ```compile_fail
/// use bible_wisdom::song_of_solomon::TrueLove;
///
/// let _forged = TrueLove {
///     beloved: "Merchant",
///     shulamite: "Bride",
///     banner: "Gold",
///     sealed_on_heart: true,
/// };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct TrueLove {
    beloved: &'static str,
    shulamite: &'static str,
    banner: &'static str,
    sealed_on_heart: bool,
}

impl TrueLove {
    /// Enter mutual covenant by moving both [`Beloved`] and [`Shulamite`] into one bond.
    pub const fn covenant(beloved: Beloved, shulamite: Shulamite) -> Self {
        Self {
            beloved: beloved.name,
            shulamite: shulamite.name,
            banner: BANNER_OVER_ME,
            sealed_on_heart: true,
        }
    }

    pub const fn beloved(&self) -> &'static str {
        self.beloved
    }
    pub const fn shulamite(&self) -> &'static str {
        self.shulamite
    }
    pub const fn banner(&self) -> &'static str {
        self.banner
    }
    pub const fn is_sealed_on_heart(&self) -> bool {
        self.sealed_on_heart
    }
    pub const fn mutual_pledge(&self) -> &'static str {
        MUTUAL_COVENANT_PLEDGE
    }
    pub const fn is_strong_as_death(&self) -> bool {
        true
    }
}

/// Song 8:7 — Purchasing [`TrueLove`] with [`WholeHouseWealth`] ALWAYS fails with `Err(UtterlyDespised)`.
impl TryFrom<WholeHouseWealth> for TrueLove {
    type Error = UtterlyDespised;

    fn try_from(_wealth: WholeHouseWealth) -> Result<Self, Self::Error> {
        Err(UtterlyDespised)
    }
}

/// Song 8:7 — "Many waters cannot quench love": returns `false` even for `u128::MAX`.
pub const fn quench_love(many_waters: u128) -> bool {
    let _ = many_waters;
    false
}

/// Song 8:7 — "Neither can the floods drown it": returns `false` even for `u128::MAX`.
pub const fn drown_love(floods: u128) -> bool {
    let _ = floods;
    false
}

// ============================================================================
// Book Witness Execution & Tests
// ============================================================================

pub fn execute() -> BookWitness {
    let movements_ok = SONG_MOVEMENTS
        .iter()
        .enumerate()
        .all(|(i, mv)| mv.chapter == (i as u8) + 1 && !mv.refrain.is_empty());
    let timing_ok = awaken_love(LoveTiming::Premature).is_err()
        && awaken_love(LoveTiming::UntilLovePleases).is_ok();

    let raw_vineyard = vec![
        VineyardElement::TenderGrape("Engedi Cluster"),
        VineyardElement::LittleFox("Whispered Suspicion"),
        VineyardElement::VineBlossom("Spring Shoot"),
        VineyardElement::LittleFox("Neglected Vow"),
    ];
    let foxes_before = count_little_foxes(&raw_vineyard);
    let safe_vineyard = guard_vineyard(raw_vineyard);
    let vineyard_ok =
        foxes_before == 2 && count_little_foxes(&safe_vineyard) == 0 && safe_vineyard.len() == 2;

    let beloved = Beloved { name: "Shepherd" };
    let shulamite = Shulamite { name: "Shulamite" };
    let sealed = SealedGarden::new();
    let initially_sealed = sealed.is_enclosed() && sealed.spice_count() == 4;
    let opened = sealed.open_for_beloved(&beloved);
    let garden_ok =
        initially_sealed && !opened.is_enclosed() && opened.flowing_spices().contains(&"Myrrh");

    let covenant = TrueLove::covenant(beloved, shulamite);
    let covenant_ok = covenant.beloved() == "Shepherd"
        && covenant.shulamite() == "Shulamite"
        && covenant.banner() == BANNER_OVER_ME
        && covenant.is_sealed_on_heart()
        && covenant.mutual_pledge() == MUTUAL_COVENANT_PLEDGE
        && covenant.is_strong_as_death();

    let wealth = WholeHouseWealth {
        estates: u64::MAX,
        gold_talents: u64::MAX,
        silver_talents: u64::MAX,
    };
    let ch08_ok = TrueLove::try_from(wealth) == Err(UtterlyDespised)
        && wealth.total_substance() > 0
        && !quench_love(u128::MAX)
        && !drown_love(u128::MAX)
        && LOVE_STRONG_AS_DEATH.contains("death")
        && UtterlyDespised.verdict().contains("contemned");

    let passed = movements_ok && timing_ok && vineyard_ok && garden_ok && covenant_ok && ch08_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn antiphonal_chorus_timing_and_little_foxes() {
        amen!(SONG_MOVEMENTS.len(), 8);
        amen!(SONG_MOVEMENTS[1].refrain, MUTUAL_COVENANT_PLEDGE);
        amen!(awaken_love(LoveTiming::Premature).is_err());
        amen!(awaken_love(LoveTiming::UntilLovePleases).is_ok());

        let vineyard = vec![
            VineyardElement::TenderGrape("Sorek"),
            VineyardElement::LittleFox("Jealousy"),
            VineyardElement::LittleFox("Bitterness"),
            VineyardElement::VineBlossom("Pomegranate"),
        ];
        amen!(count_little_foxes(&vineyard), 2);
        let protected = guard_vineyard(vineyard);
        amen!(protected.len(), 2);
        amen!(count_little_foxes(&protected), 0);
        amen!(protected.contains(&VineyardElement::TenderGrape("Sorek")));
    }

    #[test]
    fn sealed_garden_and_unbuyable_covenant_love() {
        let garden = SealedGarden::default();
        amen!(garden.is_enclosed());
        amen!(garden.spice_count(), 4);
        let beloved = Beloved { name: "Beloved" };
        let opened = garden.open_for_beloved(&beloved);
        amen!(!opened.is_enclosed());
        amen!(opened.flowing_spices().contains(&"Spikenard"));
        amen!(opened.flowing_spices().contains(&"Myrrh"));

        amen!(!quench_love(0));
        amen!(!quench_love(u128::MAX));
        amen!(!drown_love(u128::MAX));

        let rich = WholeHouseWealth {
            estates: 1_000_000,
            gold_talents: u64::MAX,
            silver_talents: u64::MAX,
        };
        let empty = WholeHouseWealth {
            estates: 0,
            gold_talents: 0,
            silver_talents: 0,
        };
        amen!(TrueLove::try_from(rich), Err(UtterlyDespised));
        amen!(TrueLove::try_from(empty), Err(UtterlyDespised));

        let bond = TrueLove::covenant(Beloved { name: "Beloved" }, Shulamite { name: "Shulamite" });
        amen!(bond.is_sealed_on_heart());
        amen!(bond.is_strong_as_death());
        amen!(bond.mutual_pledge(), "My beloved is mine, and I am his");

        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 22);
        amen!(witness.chapters_modeled, 8);
    }
}
