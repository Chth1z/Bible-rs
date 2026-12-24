//! Genesis Chapter 3 — The Fall and the Protoevangelium.
//!
//! Models the serpent's deception, the lone `unsafe` covenant violation introducing linear
//! non-`Copy` `Sin` and mortal `Drop`, the barring of the [`TreeOfLife`], and the first
//! Messianic prophecy ([`Prophecy<SeedOfWoman>`]).

use bible_core::{ForbiddenFruit, Human, LockedTreeOfLife, Prophecy, SeedOfWoman, TreeOfLife};

pub const CHAPTER: u8 = 3;
pub const TITLE: &str = "The Fall and the Protoevangelium";
pub const PATTERN: &str = "unsafe covenant breach + LockedTreeOfLife + Prophecy<SeedOfWoman>";

/// Genesis 3:1–5 — The serpent questions God's word and denies the consequence of `unsafe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SerpentDeception {
    pub question: &'static str,
    pub false_assurance: &'static str,
}

impl SerpentDeception {
    pub const fn in_eden() -> Self {
        Self {
            question: "Yea, hath God said, Ye shall not eat of every tree of the garden?",
            false_assurance: "Ye shall not surely die",
        }
    }
}

/// Genesis 3:7 vs 3:21 — Self-made fig leaves replaced by coats of skins provided by God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Covering {
    FigLeaves,
    CoatsOfSkins,
}

impl Covering {
    pub const fn is_divinely_provided(self) -> bool {
        matches!(self, Self::CoatsOfSkins)
    }
}

/// Cross-book state produced by the Fall in Genesis 3 and resolved in John 19 & Revelation 20–22.
#[derive(Debug)]
pub struct FallOutcome {
    pub adam: Human,
    pub eve: Human,
    pub locked_tree: LockedTreeOfLife,
    pub protoevangelium: Prophecy<SeedOfWoman>,
}

/// Enacts Genesis 3: Eve and Adam violate the `unsafe` prohibition, Cherubim bar the
/// Tree of Life, and God issues the Protoevangelium (`Genesis 3:15`).
pub fn enact_fall() -> FallOutcome {
    let mut adam = Human::from_dust("Adam");
    let mut eve = Human::form_woman_from_rib(&mut adam, "Eve")
        .expect("Eve formed from Adam's rib before the Fall");

    let deception = SerpentDeception::in_eden();
    assert_eq!(deception.false_assurance, "Ye shall not surely die");

    // SAFETY: Deliberate modeling of Genesis 3:6 covenant breach.
    // Both Eve and Adam break the Eden prohibition, activating Original Sin and mortal Drop.
    let eve_breach = unsafe { eve.eat_forbidden_fruit(ForbiddenFruit) };
    let adam_breach = unsafe { adam.eat_forbidden_fruit(ForbiddenFruit) };
    assert!(eve_breach.is_err());
    assert!(adam_breach.is_err());

    let locked_tree = TreeOfLife::in_eden().bar_with_flaming_sword();
    let protoevangelium = Prophecy::<SeedOfWoman>::issue(
        "Genesis 3:15",
        "It shall bruise thy head, and thou shalt bruise his heel.",
    );

    FallOutcome {
        adam,
        eve,
        locked_tree,
        protoevangelium,
    }
}

/// Runs the Fall narrative and verifies sin, mortality, divine covering, and the 3:15 oracle.
pub fn execute() -> bool {
    let outcome = enact_fall();
    let fig_covering = Covering::FigLeaves;
    let skin_covering = Covering::CoatsOfSkins;

    outcome.adam.mortal
        && outcome.eve.mortal
        && outcome.adam.is_sinful()
        && outcome.eve.is_sinful()
        && outcome.protoevangelium.issued_at == "Genesis 3:15"
        && !fig_covering.is_divinely_provided()
        && skin_covering.is_divinely_provided()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::dust_returned_count;

    #[test]
    fn fall_introduces_mortality_and_issues_protoevangelium() {
        assert_eq!(CHAPTER, 3);
        assert!(execute());

        let before = dust_returned_count();
        {
            let outcome = enact_fall();
            assert_eq!(outcome.adam.sin_count(), 1);
            assert_eq!(outcome.eve.sin_count(), 1);
            assert_eq!(outcome.protoevangelium.issued_at, "Genesis 3:15");
            assert_eq!(
                outcome.protoevangelium.oracle,
                "It shall bruise thy head, and thou shalt bruise his heel."
            );
            let _ = outcome.locked_tree;
        }
        // Dropping mortal Adam and Eve enforces Genesis 3:19 ("unto dust shalt thou return").
        let after = dust_returned_count();
        assert!(after >= before + 2);
    }
}
