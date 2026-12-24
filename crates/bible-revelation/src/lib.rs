//! # `bible-revelation` — Book 66: Revelation (All 22 Chapters Handcrafted under `#![forbid(unsafe_code)]`)
//!
//! Crate-level `#![forbid(unsafe_code)]` guarantees no serpent may ever smuggle `unsafe` into
//! the eschaton. Completes the cross-book redemptive arc initiated in `bible-genesis::ch03`:
//! - [`ch20::crush_ancient_serpent`] fulfills `Prophecy<SeedOfWoman>`.
//! - [`ch21::Death`] = `core::convert::Infallible` statically proves "no more death".
//! - [`ch22::restore_tree_of_life`] unlocks `LockedTreeOfLife` using `Salvation` from `bible-john::ch19`.

#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;

pub mod ch01;
pub mod ch02;
pub mod ch03;
pub mod ch04;
pub mod ch05;
pub mod ch06;
pub mod ch07;
pub mod ch08;
pub mod ch09;
pub mod ch10;
pub mod ch11;
pub mod ch12;
pub mod ch13;
pub mod ch14;
pub mod ch15;
pub mod ch16;
pub mod ch17;
pub mod ch18;
pub mod ch19;
pub mod ch20;
pub mod ch21;
pub mod ch22;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterSummary {
    pub chapter: u8,
    pub title: &'static str,
    pub pattern: &'static str,
    pub passed: bool,
}

/// Execute all 22 handcrafted chapters of Revelation in canonical order.
pub fn run_all_chapters() -> [ChapterSummary; 22] {
    macro_rules! run_ch {
        ($m:ident) => {
            ChapterSummary {
                chapter: $m::CHAPTER,
                title: $m::TITLE,
                pattern: $m::PATTERN,
                passed: $m::execute(),
            }
        };
    }

    [
        run_ch!(ch01),
        run_ch!(ch02),
        run_ch!(ch03),
        run_ch!(ch04),
        run_ch!(ch05),
        run_ch!(ch06),
        run_ch!(ch07),
        run_ch!(ch08),
        run_ch!(ch09),
        run_ch!(ch10),
        run_ch!(ch11),
        run_ch!(ch12),
        run_ch!(ch13),
        run_ch!(ch14),
        run_ch!(ch15),
        run_ch!(ch16),
        run_ch!(ch17),
        run_ch!(ch18),
        run_ch!(ch19),
        run_ch!(ch20),
        run_ch!(ch21),
        run_ch!(ch22),
    ]
}

/// Cohesive intra-book arc of Revelation (strictly `#![forbid(unsafe_code)]`):
/// `ch05 (7 Seals)` -> `ch16 (7 Bowls)` -> `ch20 (crush_ancient_serpent)`
/// -> `ch21 (NewJerusalem, Death = Infallible)` -> `ch22 (restore_tree_of_life)`.
#[derive(Debug)]
pub struct RevelationArc {
    pub unsealed_decree: &'static str,
    pub bowls_declaration: &'static str,
    pub serpent_crushed: bible_core::Fulfilled<bible_core::SeedOfWoman>,
    pub city: ch21::NewJerusalem,
    pub restored_tree: bible_core::TreeOfLife,
}

/// Executes the cohesive Revelation intra-book eschatological chain.
pub fn execute_book_arc(
    salvation: &bible_core::Salvation,
    protoevangelium: bible_core::Prophecy<bible_core::SeedOfWoman>,
    locked_tree: bible_core::LockedTreeOfLife,
) -> RevelationArc {
    let lamb = ch05::LambOfGod::slain_yet_standing();
    let unsealed_decree = ch05::Scroll::sealed()
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .unseal(&lamb)
        .open();

    let (b, _) = ch16::SevenBowls::begin().pour();
    let (b, _) = b.pour();
    let (b, _) = b.pour();
    let (b, _) = b.pour();
    let (b, _) = b.pour();
    let (b, _) = b.pour();
    let (done, _) = b.pour();
    let bowls_declaration = done.declare_from_throne();

    let serpent_crushed = ch20::crush_ancient_serpent(protoevangelium);
    let city = ch21::NewJerusalem::descend_from_heaven();
    let restored_tree = ch22::restore_tree_of_life(locked_tree, salvation);

    RevelationArc {
        unsealed_decree,
        bowls_declaration,
        serpent_crushed,
        city,
        restored_tree,
    }
}
