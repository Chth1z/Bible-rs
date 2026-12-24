//! # `bible-john` — Book 43: The Gospel of John (All 21 Chapters Handcrafted in `#![no_std]` Rust)
//!
//! Spans the Book of Signs (`ch01`–`ch11`) and the Book of Glory (`ch12`–`ch21`),
//! connecting directly to `bible-core`:
//! - [`ch01::Jesus`] implements `From<Word>` (Incarnation).
//! - [`ch19::crucify_and_atone`] consumes non-`Copy` `Vec<Sin>` from `bible-genesis::ch03` into `Salvation`.
//! - [`ch20::ResurrectionFuture`] resolves on the 3rd poll to `&'static RisenChrist`.
//! - [`ch21::restore_peter`] consumes [`ch18::ThreefoldDenial`] by value into `RestoredShepherd`.

#![no_std]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterSummary {
    pub chapter: u8,
    pub title: &'static str,
    pub pattern: &'static str,
    pub passed: bool,
}

/// Execute all 21 handcrafted chapters of the Gospel of John in canonical order.
pub fn run_all_chapters() -> [ChapterSummary; 21] {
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
    ]
}

/// Cohesive intra-book arc of the Gospel of John:
/// `ch01 (Word -> Jesus)` -> `ch15 (True Vine)` -> `ch18 (ThreefoldDenial)`
/// -> `ch19 (Jesus::offer_once_for_all)` -> `ch20 (ResurrectionFuture -> &'static)`
/// -> `ch21 (restore_peter consuming ch18::ThreefoldDenial)`.
#[derive(Debug)]
pub struct JohnArc {
    pub salvation: bible_core::Salvation,
    pub risen_christ: &'static ch20::RisenChrist,
    pub restored_peter: ch21::RestoredShepherd,
    pub abiding_fruit_clusters: u32,
}

/// Executes the cohesive Gospel of John intra-book narrative chain.
pub fn execute_book_arc(sins: alloc::vec::Vec<bible_core::Sin>) -> JohnArc {
    let jesus = ch01::Jesus::from(bible_core::Word::LOGOS);
    let vine = ch15::Vine::true_vine();
    let mut branch = vine.abide("Beloved Disciple");
    ch15::Vinedresser::prune(&mut branch);
    let abiding_fruit_clusters = branch.bear_fruit().clusters;

    let denial = ch18::ThreefoldDenial::before_cockcrow();
    let salvation = jesus.offer_once_for_all(sins);
    let risen_christ = bible_core::block_on(ch20::ResurrectionFuture::new());
    let restored_peter = ch21::restore_peter(
        denial,
        [
            "Yea, Lord; thou knowest that I love thee.",
            "Yea, Lord; thou knowest that I love thee.",
            "Lord, thou knowest all things; thou knowest that I love thee.",
        ],
    )
    .expect("Threefold love cancels threefold denial");

    JohnArc {
        salvation,
        risen_christ,
        restored_peter,
        abiding_fruit_clusters,
    }
}
