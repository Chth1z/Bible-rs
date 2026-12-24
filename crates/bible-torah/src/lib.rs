//! # `bible-torah` — Books 2–5: Exodus, Leviticus, Numbers, Deuteronomy
//!
//! The Mosaic Torah deeply handcrafted in zero-dependency `#![no_std]` Rust:
//! - [`exodus`] (40 ch): Burning Bush (`&'static DIVINE_ESSENCE`), 10 Plagues, Passover, Joseph's bones carried out of Egypt, Red Sea `split_at_mut`, `'day` Manna lifetime, Sinai Decalogue, Tabernacle.
//! - [`leviticus`] (27 ch): Five Offerings, Purity typestate, Day of Atonement `&[Sin]` annual borrow (cannot permanently consume `Vec<Sin>` into `Salvation`), Azazel scapegoat, 50-year Jubilee reset.
//! - [`numbers`] (36 ch): Two 12-Tribe Censuses, Nazarite vow typestate, 12 Spies, 40-year wilderness, Balaam's forced blessing, Bronze Serpent look-and-live.
//! - [`deuteronomy`] (34 ch): Immutable Law re-borrow, Shema `const`, Gerizim/Ebal `Result<Blessing, Curse>`, Prophet-like-Moses, Mount Nebo.

#![no_std]
extern crate alloc;

pub mod deuteronomy;
pub mod exodus;
pub mod leviticus;
pub mod numbers;

use bible_core::{BookWitness, JosephBonesPromise, Prophecy, Sin};

/// Execute all 4 Mosaic Torah books (Books 2–5) in canonical order.
pub fn run_all_books() -> [BookWitness; 4] {
    [
        exodus::execute(),
        leviticus::execute(),
        numbers::execute(),
        deuteronomy::execute(),
    ]
}

#[derive(Debug)]
pub struct TorahArc {
    pub carried_bones: exodus::CarriedBones,
    pub annual_covering: leviticus::AnnualCovering,
    pub witnesses: [BookWitness; 4],
}

/// Executes the cohesive Torah journey: carries Joseph's bones from Genesis 50 out of Egypt
/// (Exodus 13:19), demonstrates that Leviticus 16 only borrows `&[Sin]` for annual covering,
/// and verifies all 4 books of the Law.
pub fn execute_division_arc(joseph_bones: Prophecy<JosephBonesPromise>, sins: &[Sin]) -> TorahArc {
    let carried_bones = exodus::carry_josephs_bones(joseph_bones);
    let annual_covering = leviticus::day_of_atonement_cover(sins);
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Torah book {} failed verification", w.name);
    }
    TorahArc {
        carried_bones,
        annual_covering,
        witnesses,
    }
}
