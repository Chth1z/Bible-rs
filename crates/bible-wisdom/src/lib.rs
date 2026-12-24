//! # `bible-wisdom` — Books 18–22: Job, Psalms, Proverbs, Ecclesiastes, Song of Solomon
//!
//! All 243 chapters of Hebrew Wisdom & Poetry deeply handcrafted in `#![no_std]` Rust:
//! - [`job`] (42 ch): Sovereign Hedge, stripped external fields preserving private integrity, Whirlwind Leviathan/Behemoth, double restoration.
//! - [`psalms`] (150 ch): All 5 Books of the Psalter (1–41, 42–72, 73–89, 90–106, 107–150), Messianic Psalms 22 & 110, infallible Psalm 23 Shepherd, Psalm 119 22-letter acrostic.
//! - [`proverbs`] (31 ch): Fear of the LORD root, Wisdom vs Folly typestate, Proverbs 31 acrostic.
//! - [`ecclesiastes`] (12 ch): `Vanity<T>` Zero-Sized Type (`size_of == 0`), 14 pairs of Seasons, Threefold Cord.
//! - [`song_of_solomon`] (8 ch): `TryFrom<WholeHouseWealth>` failing with `UtterlyDespised`, unquenchable love.

#![no_std]
extern crate alloc;

pub mod ecclesiastes;
pub mod job;
pub mod proverbs;
pub mod psalms;
pub mod song_of_solomon;

use bible_core::BookWitness;

/// Execute all 5 Wisdom & Poetry books (Books 18–22) in canonical order.
pub fn run_all_books() -> [BookWitness; 5] {
    [
        job::execute(),
        psalms::execute(),
        proverbs::execute(),
        ecclesiastes::execute(),
        song_of_solomon::execute(),
    ]
}

#[derive(Debug)]
pub struct WisdomArc {
    pub messianic_psalms: psalms::MessianicWitness,
    pub witnesses: [BookWitness; 5],
}

/// Executes all 5 Wisdom books and yields the Messianic Psalter witness (Psalms 22 & 110).
pub fn execute_division_arc() -> WisdomArc {
    let messianic_psalms = psalms::messianic_psalm_22_and_110();
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Wisdom book {} failed verification", w.name);
    }
    WisdomArc {
        messianic_psalms,
        witnesses,
    }
}
