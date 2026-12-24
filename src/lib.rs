//! # `bible-rs` (`v1.0.0`) — The Old Testament (Tanakh Edition) in Pure `#![no_std]` Rust
//!
//! All **39 Old Testament books** (24 traditional Tanakh scrolls, **929 chapters**) deeply
//! handcrafted across 6 zero-dependency `#![no_std]` crates:
//! - [`core`] (`bible-core`): Unified `#![no_std]` type ontology.
//! - [`genesis`] (`bible-genesis`): Book 1 — all **50 chapters** handcrafted as independent `.rs` modules.
//! - [`torah`] (`bible-torah`): Books 2–5 — Exodus, Leviticus, Numbers, Deuteronomy.
//! - [`history`] (`bible-history`): Books 6–17 — Joshua through Esther.
//! - [`wisdom`] (`bible-wisdom`): Books 18–22 — Job, all 5 Psalter Books (150 Psalms), Proverbs, Ecclesiastes, Song of Solomon.
//! - [`prophets`] (`bible-prophets`): Books 23–39 — Isaiah through Malachi, closing with 5 unfulfilled Messianic `Prophecy<P>` tokens awaiting `v2.0.0`.

#![no_std]
extern crate alloc;

pub use bible_core as core;
pub use bible_core::{
    AbrahamicPromise, BethlehemRuler, BookWitness, Covenant, DIVINE_ESSENCE, DavidicThrone,
    DivinePerson, Dust, ElijahForerunner, Essence, Faith, Father, ForbiddenFruit, Fulfilled,
    HolySpirit, Human, JosephBonesPromise, LockedTreeOfLife, NewCovenantPromise, Prophecy,
    RainbowPromise, Rib, Salvation, SeedOfWoman, Sin, SinlessLamb, Son, SufferingServant,
    TreeOfLife, Trinity, VirginBirth, WithWorks, WithoutWorks, Word, amen, block_on, canon,
    dust_returned_count,
};

#[cfg(feature = "old-testament")]
pub use bible_genesis as genesis;
#[cfg(feature = "old-testament")]
pub use bible_history as history;
#[cfg(feature = "old-testament")]
pub use bible_prophets as prophets;
#[cfg(feature = "old-testament")]
pub use bible_torah as torah;
#[cfg(feature = "old-testament")]
pub use bible_wisdom as wisdom;

#[cfg(feature = "apocrypha")]
pub mod apocrypha;

#[cfg(feature = "old-testament")]
pub use bible_torah::{deuteronomy, exodus, leviticus, numbers};
#[cfg(feature = "old-testament")]
pub use bible_wisdom::{ecclesiastes, job, proverbs, psalms, song_of_solomon};

use alloc::vec::Vec;
use canon::{ALL_BOOKS, BookMeta, CanonTier};

pub const fn active_edition_name() -> &'static str {
    if cfg!(feature = "old-testament") {
        "Old Testament / Tanakh Edition v1.0.0 (39 Books / 24 Scrolls across 6 Crates)"
    } else {
        "Pre-Creation Core (Trinity & Ontology only)"
    }
}

pub fn active_books() -> Vec<&'static BookMeta> {
    ALL_BOOKS
        .iter()
        .filter(|b| matches!(b.tier, CanonTier::OldTestament) && cfg!(feature = "old-testament"))
        .collect()
}

pub fn find_book(query: &str) -> Option<&'static BookMeta> {
    let q = query.trim();
    active_books()
        .into_iter()
        .find(|b| b.slug.eq_ignore_ascii_case(q) || b.name.eq_ignore_ascii_case(q))
}

/// Executes and verifies all 39 Old Testament canonical books in order.
pub fn run_all_active_books() -> Vec<BookWitness> {
    #[allow(unused_mut)]
    let mut witnesses = Vec::new();

    #[cfg(feature = "old-testament")]
    {
        let gen_ok = bible_genesis::run_all_chapters().iter().all(|c| c.passed);
        witnesses.push(BookWitness::verified(
            1,
            "Genesis",
            50,
            "All 50 handcrafted chapter modules (Creation -> Joseph)",
            gen_ok,
        ));
        witnesses.extend_from_slice(&bible_torah::run_all_books());
        witnesses.extend_from_slice(&bible_history::run_all_books());
        witnesses.extend_from_slice(&bible_wisdom::run_all_books());
        witnesses.extend_from_slice(&bible_prophets::run_all_books());
    }

    witnesses
}

/// Unified Old Testament (Tanakh) narrative & prophecy arc across all 5 OT crates.
#[cfg(feature = "old-testament")]
#[derive(Debug)]
pub struct OldTestamentArcOutcome {
    pub sins_under_law: Vec<Sin>,
    pub protoevangelium: Prophecy<SeedOfWoman>,
    pub locked_tree: LockedTreeOfLife,
    pub babel_error: ::core::str::Utf8Error,
    pub levitical_covering: bible_torah::leviticus::AnnualCovering,
    pub joseph_bones_buried: Fulfilled<JosephBonesPromise>,
    pub davidic_covenant: Covenant<DavidicThrone>,
    pub messianic_psalms: bible_wisdom::psalms::MessianicWitness,
    pub virgin_birth: Prophecy<VirginBirth>,
    pub suffering_servant: Prophecy<SufferingServant>,
    pub new_covenant: Prophecy<NewCovenantPromise>,
    pub bethlehem_ruler: Prophecy<BethlehemRuler>,
    pub elijah_forerunner: Prophecy<ElijahForerunner>,
}

/// Executes the 5-crate Old Testament arc (`Genesis -> Torah -> History -> Wisdom -> Prophets`).
#[cfg(feature = "old-testament")]
pub fn execute_old_testament_arc() -> OldTestamentArcOutcome {
    let mut gen_arc = bible_genesis::execute_book_arc();
    let mut sins_under_law = gen_arc.fall.adam.surrender_sins();
    sins_under_law.extend(gen_arc.fall.eve.surrender_sins());

    let torah_arc = bible_torah::execute_division_arc(gen_arc.joseph_bones, &sins_under_law);
    let history_arc = bible_history::execute_division_arc(torah_arc.carried_bones.into_promise());
    let wisdom_arc = bible_wisdom::execute_division_arc();
    let prophets_arc = bible_prophets::execute_division_arc();

    OldTestamentArcOutcome {
        sins_under_law,
        protoevangelium: gen_arc.fall.protoevangelium,
        locked_tree: gen_arc.fall.locked_tree,
        babel_error: gen_arc.babel_error,
        levitical_covering: torah_arc.annual_covering,
        joseph_bones_buried: history_arc.joseph_bones_buried,
        davidic_covenant: history_arc.davidic_covenant,
        messianic_psalms: wisdom_arc.messianic_psalms,
        virgin_birth: prophets_arc.virgin_birth,
        suffering_servant: prophets_arc.suffering_servant,
        new_covenant: prophets_arc.new_covenant,
        bethlehem_ruler: prophets_arc.bethlehem_ruler,
        elijah_forerunner: prophets_arc.elijah_forerunner,
    }
}
