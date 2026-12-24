//! # `bible-rs` (`v2.0.0`) — The Complete 81-Book Bible in Pure `#![no_std]` Rust
//!
//! A 12-crate, zero-dependency, `#![no_std]` (with `alloc`) Rust rewrite of the entire Bible
//! across four historical canonical editions (`tanakh`, `protestant`, `catholic`, `orthodox`)
//! plus optional `apocrypha`.
//!
//! ## 12-Crate Canonical Workspace
//! - [`core`] (`bible-core`): Unified theological & narrative type ontology connecting Genesis 1:1
//!   to Revelation 22:21 through real Rust ownership, lifetimes, traits, and typestates.
//! - [`genesis`] (`bible-genesis`): Book 1 — all **50 chapters** handcrafted as independent `.rs` modules.
//! - [`torah`] (`bible-torah`): Books 2–5 — Exodus, Leviticus, Numbers, Deuteronomy.
//! - [`history`] (`bible-history`): Books 6–17 — Joshua through Esther.
//! - [`wisdom`] (`bible-wisdom`): Books 18–22 — Job, all 5 Psalter Books (150 Psalms), Proverbs, Ecclesiastes, Song of Solomon.
//! - [`prophets`] (`bible-prophets`): Books 23–39 — Isaiah through Malachi (5 Major + 12 Minor Prophets).
//! - [`synoptics`] (`bible-synoptics`): Books 40–42 & 44 — Matthew, Mark, Luke, Acts.
//! - [`john`] (`bible-john`): Book 43 — all **21 chapters** handcrafted as independent `.rs` modules.
//! - [`epistles`] (`bible-epistles`): Books 45–65 — Romans through Jude (13 Pauline + 8 General Epistles).
//! - [`revelation`] (`bible-revelation`): Book 66 — all **22 chapters** under crate-level `#![forbid(unsafe_code)]`.
//! - [`deuterocanon`] (`bible-deuterocanon`): Books 67–73 — Tobit through 2 Maccabees (`catholic` feature).
//! - [`orthodox`] (`bible-orthodox`): Books 74–81 — 1 Esdras through Jubilees, incl. `ManuallyDrop<Human>` 1 Enoch (`orthodox` feature).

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

#[cfg(feature = "new-testament")]
pub use bible_epistles as epistles;
#[cfg(feature = "new-testament")]
pub use bible_john as john;
#[cfg(feature = "new-testament")]
pub use bible_revelation as revelation;
#[cfg(feature = "new-testament")]
pub use bible_synoptics as synoptics;

#[cfg(feature = "catholic")]
pub use bible_deuterocanon as deuterocanon;

#[cfg(feature = "orthodox")]
pub use bible_orthodox as orthodox;

#[cfg(feature = "apocrypha")]
pub mod apocrypha;

// Direct convenience re-exports for frequently referenced books
#[cfg(feature = "new-testament")]
pub use bible_epistles::{ephesians, first_corinthians, hebrews, james, philippians, romans};
#[cfg(feature = "new-testament")]
pub use bible_synoptics::{acts, luke, mark, matthew};
#[cfg(feature = "old-testament")]
pub use bible_torah::{deuteronomy, exodus, leviticus, numbers};
#[cfg(feature = "old-testament")]
pub use bible_wisdom::{ecclesiastes, job, proverbs, psalms, song_of_solomon};

use alloc::vec::Vec;
use canon::{ALL_BOOKS, BookMeta, CanonTier};

pub const fn active_edition_name() -> &'static str {
    if cfg!(feature = "orthodox") {
        "Orthodox / Ethiopian Extended Canon (81 Books across 12 Crates)"
    } else if cfg!(feature = "catholic") {
        "Catholic Canon Edition (73 Books across 11 Crates)"
    } else if cfg!(feature = "protestant") || cfg!(feature = "new-testament") {
        "Protestant Canon Edition (66 Books across 10 Crates)"
    } else if cfg!(feature = "tanakh") || cfg!(feature = "old-testament") {
        "Old Testament / Tanakh Edition (39 Books / 24 Scrolls across 6 Crates)"
    } else {
        "Pre-Creation Core (Trinity & Ontology only)"
    }
}

pub fn active_books() -> Vec<&'static BookMeta> {
    ALL_BOOKS
        .iter()
        .filter(|b| match b.tier {
            CanonTier::OldTestament => cfg!(feature = "old-testament"),
            CanonTier::NewTestament => cfg!(feature = "new-testament"),
            CanonTier::CatholicDeuterocanon => cfg!(feature = "catholic"),
            CanonTier::OrthodoxExtended => cfg!(feature = "orthodox"),
        })
        .collect()
}

pub fn find_book(query: &str) -> Option<&'static BookMeta> {
    let q = query.trim();
    active_books()
        .into_iter()
        .find(|b| b.slug.eq_ignore_ascii_case(q) || b.name.eq_ignore_ascii_case(q))
}

/// Executes and verifies EVERY canonical book active in the current Cargo edition
/// (39 in Tanakh, 66 in Protestant, 73 in Catholic, 81 in Orthodox) in canonical order.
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

    #[cfg(feature = "new-testament")]
    {
        let synoptics = bible_synoptics::run_all_books();
        // Canonical order: Matthew (40), Mark (41), Luke (42), John (43), Acts (44)
        witnesses.push(synoptics[0]);
        witnesses.push(synoptics[1]);
        witnesses.push(synoptics[2]);
        let john_ok = bible_john::run_all_chapters().iter().all(|c| c.passed);
        witnesses.push(BookWitness::verified(
            43,
            "John",
            21,
            "All 21 handcrafted chapter modules (Logos -> Cross -> Resurrection)",
            john_ok,
        ));
        witnesses.push(synoptics[3]);
        witnesses.extend_from_slice(&bible_epistles::run_all_books());
        let rev_ok = bible_revelation::run_all_chapters()
            .iter()
            .all(|c| c.passed);
        witnesses.push(BookWitness::verified(
            66,
            "Revelation",
            22,
            "All 22 handcrafted chapter modules (#![forbid(unsafe_code)])",
            rev_ok,
        ));
    }

    #[cfg(feature = "catholic")]
    {
        witnesses.extend_from_slice(&bible_deuterocanon::run_all_books());
    }

    #[cfg(feature = "orthodox")]
    {
        witnesses.extend_from_slice(&bible_orthodox::run_all_books());
    }

    witnesses
}

/// Unified Old Testament (Tanakh) narrative & prophecy arc across all 5 OT crates:
/// `Genesis` -> `Torah` (Joseph's bones carried; Leviticus `&[Sin]` borrow-only covering)
/// -> `History` (Joseph's bones buried at Shechem; Davidic Throne Covenant)
/// -> `Wisdom` (Messianic Psalms 22 & 110) -> `Prophets` (5 unfulfilled Messianic prophecies awaiting Messiah).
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
    // 1. Genesis (Book 1, 50 ch): Creation, Fall, Babel, Moriah, Israel, Joseph's bones oath.
    let mut gen_arc = bible_genesis::execute_book_arc();
    let mut sins_under_law = gen_arc.fall.adam.surrender_sins();
    sins_under_law.extend(gen_arc.fall.eve.surrender_sins());

    // 2. Mosaic Torah (Books 2–5): Exodus carries Joseph's bones; Leviticus 16 only borrows `&[Sin]`.
    let torah_arc = bible_torah::execute_division_arc(gen_arc.joseph_bones, &sins_under_law);

    // 3. History (Books 6–17): Joshua 24:32 buries Joseph's bones at Shechem; 2 Sam 7 establishes Davidic Throne.
    let history_arc = bible_history::execute_division_arc(torah_arc.carried_bones.into_promise());

    // 4. Wisdom (Books 18–22): Job through Song, yielding Messianic Psalms 22 & 110.
    let wisdom_arc = bible_wisdom::execute_division_arc();

    // 5. Prophets (Books 23–39): Isaiah, Jeremiah, Micah, Malachi issue unfulfilled Messianic prophecies.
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

/// The Grand Cross-Bible Type-Checked Redemptive Pipeline spanning Genesis 1 to Revelation 22:
///
/// 1. `Genesis` (Fall, Babel `Utf8Error`, `Prophecy<SeedOfWoman>`, `Prophecy<JosephBonesPromise>`, `LockedTreeOfLife`)
/// 2. `Torah` (`Exodus 13:19` carries Joseph's bones; `Leviticus 16` borrows `&[Sin]` without permanently removing them)
/// 3. `History` (`Joshua 24:32` fulfills `JosephBonesPromise`; `2 Samuel 7:16` establishes `Covenant<DavidicThrone>`)
/// 4. `Wisdom` (`Psalms 22 & 110` witness to the pierced Priest-King)
/// 5. `Prophets` (`Isaiah 7 & 53`, `Jeremiah 31`, `Micah 5`, `Malachi 4` emit 5 typed `Prophecy<P>` tokens)
/// 6. `Synoptics & Acts` (`Matthew` fulfills Virgin Birth, Bethlehem, Davidic Heir, Elijah; `Luke 22` fulfills New Covenant; `Acts 2` heals Babel `Utf8Error`)
/// 7. `John` (`Jesus::offer_once_for_all(self, Vec<Sin>) -> Salvation`, `'static RisenChrist`)
/// 8. `Epistles` (`Romans 8:1` zero condemnation; `Hebrews 10` fulfills `SufferingServant` superseding Levitical sacrifices)
/// 9. `Revelation` (`#![forbid(unsafe_code)]`: fulfills `SeedOfWoman`, proves `Death = Infallible`, unlocks `TreeOfLife`)
#[cfg(feature = "new-testament")]
#[derive(Debug)]
pub struct RedemptiveArcOutcome {
    pub levitical_covering: bible_torah::leviticus::AnnualCovering,
    pub joseph_bones_buried: Fulfilled<JosephBonesPromise>,
    pub messianic_psalms: bible_wisdom::psalms::MessianicWitness,
    pub nativity: bible_synoptics::matthew::NativityFulfillment,
    pub new_covenant: Fulfilled<NewCovenantPromise>,
    pub pentecost_restoration: &'static str,
    pub salvation: Salvation,
    pub risen_christ: &'static bible_john::ch20::RisenChrist,
    pub justification: bible_epistles::romans::JustificationVerdict,
    pub servant_fulfilled: Fulfilled<SufferingServant>,
    pub serpent_crushed: Fulfilled<SeedOfWoman>,
    pub restored_tree: TreeOfLife,
}

/// Executes the complete 9-stage type-checked Redemptive Pipeline across all Old & New Testament crates.
#[cfg(feature = "new-testament")]
pub fn execute_redemptive_arc() -> RedemptiveArcOutcome {
    // Stages 1–5: Complete Old Testament arc
    let ot = execute_old_testament_arc();

    // Stage 6: Synoptics & Acts fulfill the Prophets' tokens & reverse Babel at Pentecost
    let synoptics_arc = bible_synoptics::execute_division_arc(
        ot.virgin_birth,
        ot.bethlehem_ruler,
        ot.davidic_covenant,
        ot.elijah_forerunner,
        ot.new_covenant,
        ot.babel_error,
    );

    // Stage 7: Gospel of John consumes all `Sin` by value once for all on the Cross
    let john_arc = bible_john::execute_book_arc(ot.sins_under_law);

    // Stage 8: Epistles apply `Salvation` to declare No Condemnation (Rom 8) & fulfill Suffering Servant (Heb 10)
    let epistles_arc =
        bible_epistles::execute_division_arc(&john_arc.salvation, ot.suffering_servant);

    // Stage 9: Revelation (#![forbid(unsafe_code)]) crushes the Serpent & unlocks Eden's Tree of Life
    let rev_arc =
        bible_revelation::execute_book_arc(&john_arc.salvation, ot.protoevangelium, ot.locked_tree);

    RedemptiveArcOutcome {
        levitical_covering: ot.levitical_covering,
        joseph_bones_buried: ot.joseph_bones_buried,
        messianic_psalms: ot.messianic_psalms,
        nativity: synoptics_arc.nativity,
        new_covenant: synoptics_arc.new_covenant,
        pentecost_restoration: synoptics_arc.pentecost_restoration,
        salvation: john_arc.salvation,
        risen_christ: john_arc.risen_christ,
        justification: epistles_arc.justification,
        servant_fulfilled: epistles_arc.servant_fulfilled,
        serpent_crushed: rev_arc.serpent_crushed,
        restored_tree: rev_arc.restored_tree,
    }
}
