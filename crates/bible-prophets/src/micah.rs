//! # Book 33: Micah (7 Chapters)
//!
//! - **Ch. 1–3**: Judgment against Samaria and Jerusalem, exposing rulers who judge for bribes,
//!   priests who teach for hire, and false prophets who cry "Peace" only when fed.
//! - **Ch. 4**: Mountain of the LORD's house exalted; ownership-consuming transformation beating
//!   [`Sword`] into [`Plowshare`] and [`Spear`] into [`Pruninghook`] so nations learn war no more.
//! - **Ch. 5**: [`prophesy_bethlehem_ruler`] issuing a [`Prophecy`] of [`BethlehemRuler`]
//!   for the eternal Ruler emerging from little Bethlehem Ephratah (Mic 5:2 -> Matt 2:5–6).
//! - **Ch. 6**: Rejecting ten thousand rivers of oil in favor of the **Triple Trait Bound**
//!   [`what_the_lord_requires`] requiring [`ActJustly`] + [`LoveMercy`] + [`WalkHumbly`] (Mic 6:8).
//! - **Ch. 7**: "Who is a God like unto thee?" — moving all [`bible_core::Sin`] by value into
//!   the [`DepthsOfTheSea`] so they can never be retrieved (Mic 7:18–19).

use alloc::vec;
use alloc::vec::Vec;

use bible_core::{BethlehemRuler, BookWitness, Prophecy, Sin};

pub const BOOK_ID: u8 = 33;
pub const NAME: &str = "Micah";
pub const CHAPTERS: u16 = 7;
pub const PATTERN: &str = "Micah 6:8 triple trait bound (ActJustly + LoveMercy + WalkHumbly) / BethlehemRuler prophecy / Swords to plowshares";

/// Micah 6:8 — Summary of the covenant requirement.
pub const MICAH_6_8_TEXT: &str = "He hath shewed thee, O man, what is good; and what doth the LORD require of thee, but to do justly, and to love mercy, and to walk humbly with thy God?";

/// Micah 7:18 — Wordplay on the prophet's own name ("Who is like Yahweh?").
pub const WHO_IS_A_GOD_LIKE_UNTO_THEE: &str = "Who is a God like unto thee, that pardoneth iniquity, and passeth by the transgression of the remnant of his heritage?";

// --- Chapters 1–3: Corrupt Rulers & Mercenary Prophets ---

/// Micah 3:11 — Civic and religious leadership corrupted by bribes and hire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeadershipAudit {
    pub judges_for_reward: bool,
    pub teaches_for_hire: bool,
    pub divines_for_money: bool,
}

impl LeadershipAudit {
    pub const fn is_corrupt(&self) -> bool {
        self.judges_for_reward || self.teaches_for_hire || self.divines_for_money
    }
}

/// Micah 3:5 — False prophets who proclaim peace only when their mouths are fed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MercenaryProphet {
    pub mouth_fed: bool,
}

impl MercenaryProphet {
    pub const fn oracle(&self) -> &'static str {
        if self.mouth_fed {
            "Peace"
        } else {
            "Prepare war against him"
        }
    }
}

// --- Chapter 4: Swords into Plowshares, Spears into Pruninghooks ---

/// Weapon of war intentionally omitting `Copy` so forging it permanently ends warfare.
#[derive(Debug, PartialEq, Eq)]
pub struct Sword {
    pub iron_weight_grams: u32,
}

/// Weapon of war intentionally omitting `Copy` so forging it permanently ends warfare.
#[derive(Debug, PartialEq, Eq)]
pub struct Spear {
    pub iron_weight_grams: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plowshare {
    pub iron_weight_grams: u32,
    pub reference: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pruninghook {
    pub iron_weight_grams: u32,
    pub reference: &'static str,
}

impl Sword {
    /// Micah 4:3 — Consumes a [`Sword`] by value and reforges it into a peaceful [`Plowshare`].
    pub const fn beat_into_plowshare(self) -> Plowshare {
        Plowshare {
            iron_weight_grams: self.iron_weight_grams,
            reference: "Micah 4:3",
        }
    }
}

impl Spear {
    /// Micah 4:3 — Consumes a [`Spear`] by value and reforges it into a [`Pruninghook`].
    pub const fn beat_into_pruninghook(self) -> Pruninghook {
        Pruninghook {
            iron_weight_grams: self.iron_weight_grams,
            reference: "Micah 4:3",
        }
    }
}

/// Micah 4:3–4 — Every person sits under vine and fig tree with none to make them afraid.
#[derive(Debug, PartialEq, Eq)]
pub struct PeaceableKingdom {
    pub plowshares: Vec<Plowshare>,
    pub pruninghooks: Vec<Pruninghook>,
    pub learns_war_anymore: bool,
}

impl PeaceableKingdom {
    pub fn forge_from_arsenal(swords: Vec<Sword>, spears: Vec<Spear>) -> Self {
        Self {
            plowshares: swords.into_iter().map(Sword::beat_into_plowshare).collect(),
            pruninghooks: spears
                .into_iter()
                .map(Spear::beat_into_pruninghook)
                .collect(),
            learns_war_anymore: false,
        }
    }

    pub fn dwells_in_safety(&self) -> bool {
        !self.learns_war_anymore && !self.plowshares.is_empty() && !self.pruninghooks.is_empty()
    }
}

// --- Chapter 5: Bethlehem Ephratah Messianic Prophecy ---

/// Micah 5:2 — Issues the cross-Bible [`Prophecy`] of [`BethlehemRuler`] fulfilled in Matthew 2:5–6.
pub const fn prophesy_bethlehem_ruler() -> Prophecy<BethlehemRuler> {
    Prophecy::issue(
        "Micah 5:2",
        "But thou, Bethlehem Ephratah, though thou be little among the thousands of Judah, yet out of thee shall he come forth unto me that is to be ruler in Israel; whose goings forth have been from of old, from everlasting.",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClanOfJudah {
    pub name: &'static str,
    pub little_among_thousands: bool,
    pub ruler_from_everlasting: bool,
}

pub const BETHLEHEM_EPHRATAH: ClanOfJudah = ClanOfJudah {
    name: "Bethlehem Ephratah",
    little_among_thousands: true,
    ruler_from_everlasting: true,
};

// --- Chapter 6: Triple Trait Bound (ActJustly + LoveMercy + WalkHumbly) ---

/// Micah 6:6–7 — Even thousands of rams and ten thousands of rivers of oil cannot replace obedience.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LavishOfferings {
    pub burnt_offerings: u32,
    pub thousands_of_rams: u32,
    pub ten_thousands_rivers_of_oil: u32,
}

impl LavishOfferings {
    pub const fn replaces_covenant_obedience(&self) -> bool {
        false
    }
}

/// Micah 6:8 — First covenant requirement: "to do justly".
pub trait ActJustly {}

/// Micah 6:8 — Second covenant requirement: "to love mercy".
pub trait LoveMercy {}

/// Micah 6:8 — Third covenant requirement: "to walk humbly with thy God".
pub trait WalkHumbly {}

/// Micah 6:8 — Enforces at compile time that all three covenant traits are satisfied simultaneously.
///
/// A struct implementing only [`ActJustly`] and [`LoveMercy`] while omitting [`WalkHumbly`]
/// fails to compile:
///
/// ```compile_fail
/// use bible_prophets::micah::{what_the_lord_requires, ActJustly, LoveMercy};
///
/// struct PartialDisciple;
/// impl ActJustly for PartialDisciple {}
/// impl LoveMercy for PartialDisciple {}
///
/// let partial = PartialDisciple;
/// let _accepted = what_the_lord_requires(&partial);
/// ```
pub fn what_the_lord_requires<T: ActJustly + LoveMercy + WalkHumbly>(_person: &T) -> bool {
    true
}

/// Concrete faithful believer satisfying all three bounds of Micah 6:8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulRemnant {
    pub name: &'static str,
}

impl ActJustly for FaithfulRemnant {}
impl LoveMercy for FaithfulRemnant {}
impl WalkHumbly for FaithfulRemnant {}

// --- Chapter 7: Casting All Sins into the Depths of the Sea ---

/// Micah 7:18–19 — Permanent burial of forgiven sins in the depths of the sea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthsOfTheSea {
    pub sins_cast_away: usize,
    pub retrievable: bool,
    pub delights_in_mercy: bool,
    pub reference: &'static str,
}

/// Micah 7:19 — Consumes ownership of all [`Sin`] values and casts them irretrievably into the sea.
pub fn cast_sins_into_depths_of_sea(sins: Vec<Sin>) -> DepthsOfTheSea {
    let count = sins.len();
    drop(sins);
    DepthsOfTheSea {
        sins_cast_away: count,
        retrievable: false,
        delights_in_mercy: true,
        reference: "Micah 7:18-19",
    }
}

/// Micah 7:8 — Confident hope of rising again when the LORD is a light in darkness.
pub const fn when_i_fall(trusts_in_lord: bool) -> &'static str {
    if trusts_in_lord {
        "When I fall, I shall arise; the LORD shall be a light unto me"
    } else {
        "Sitting in darkness"
    }
}

pub fn execute() -> BookWitness {
    let corrupt = LeadershipAudit {
        judges_for_reward: true,
        teaches_for_hire: true,
        divines_for_money: true,
    };
    let righteous = LeadershipAudit {
        judges_for_reward: false,
        teaches_for_hire: false,
        divines_for_money: false,
    };
    let fed = MercenaryProphet { mouth_fed: true };
    let unfed = MercenaryProphet { mouth_fed: false };
    let ch01_03_ok = corrupt.is_corrupt()
        && !righteous.is_corrupt()
        && fed.oracle() == "Peace"
        && unfed.oracle().contains("war");

    let kingdom = PeaceableKingdom::forge_from_arsenal(
        vec![
            Sword {
                iron_weight_grams: 1_200,
            },
            Sword {
                iron_weight_grams: 1_400,
            },
        ],
        vec![Spear {
            iron_weight_grams: 950,
        }],
    );
    let ch04_ok = kingdom.dwells_in_safety()
        && kingdom.plowshares.len() == 2
        && kingdom.pruninghooks.len() == 1
        && kingdom.plowshares[0].iron_weight_grams == 1_200;

    let prophecy = prophesy_bethlehem_ruler();
    let fulfilled = prophecy.fulfill("Matthew 2:5-6");
    let ch05_ok = fulfilled.issued_at == "Micah 5:2"
        && fulfilled.fulfilled_at == "Matthew 2:5-6"
        && BETHLEHEM_EPHRATAH.little_among_thousands
        && BETHLEHEM_EPHRATAH.ruler_from_everlasting;

    let lavish = LavishOfferings {
        burnt_offerings: 100,
        thousands_of_rams: 1_000,
        ten_thousands_rivers_of_oil: 10_000,
    };
    let disciple = FaithfulRemnant { name: "Micah" };
    let ch06_ok = !lavish.replaces_covenant_obedience()
        && what_the_lord_requires(&disciple)
        && MICAH_6_8_TEXT.contains("walk humbly");

    let sins = vec![
        Sin::new("Micah 1:5", "Transgression of Jacob"),
        Sin::new("Micah 6:11", "Wicked balances and deceitful weights"),
        Sin::new("Micah 7:9", "Iniquity confessed before the LORD"),
    ];
    let sea = cast_sins_into_depths_of_sea(sins);
    let ch07_ok = sea.sins_cast_away == 3
        && !sea.retrievable
        && sea.delights_in_mercy
        && when_i_fall(true).contains("I shall arise")
        && WHO_IS_A_GOD_LIKE_UNTO_THEE.contains("pardoneth iniquity");

    let passed = ch01_03_ok && ch04_ok && ch05_ok && ch06_ok && ch07_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn bethlehem_prophecy_and_triple_trait_bound() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let prophecy = prophesy_bethlehem_ruler();
        amen!(prophecy.issued_at, "Micah 5:2");
        amen!(prophecy.oracle.contains("Bethlehem Ephratah"));
        amen!(prophecy.oracle.contains("everlasting"));
        let fulfilled = prophecy.fulfill("Matthew 2:5-6");
        amen!(fulfilled.fulfilled_at, "Matthew 2:5-6");

        let faithful = FaithfulRemnant { name: "Remnant" };
        amen!(what_the_lord_requires(&faithful));

        let rivers_of_oil = LavishOfferings {
            burnt_offerings: 500,
            thousands_of_rams: 5_000,
            ten_thousands_rivers_of_oil: 10_000,
        };
        amen!(!rivers_of_oil.replaces_covenant_obedience());
    }

    #[test]
    fn swords_to_plowshares_and_sins_cast_into_sea() {
        let plow = Sword {
            iron_weight_grams: 1_500,
        }
        .beat_into_plowshare();
        let hook = Spear {
            iron_weight_grams: 800,
        }
        .beat_into_pruninghook();
        amen!(plow.iron_weight_grams, 1_500);
        amen!(hook.iron_weight_grams, 800);

        let sins = vec![
            Sin::new("Micah 2:2", "Coveting fields by violence"),
            Sin::new("Micah 3:11", "Judging for a bribe"),
        ];
        let buried = cast_sins_into_depths_of_sea(sins);
        amen!(buried.sins_cast_away, 2);
        amen!(!buried.retrievable);
        amen!(buried.delights_in_mercy);
        amen!(when_i_fall(false), "Sitting in darkness");
    }
}
