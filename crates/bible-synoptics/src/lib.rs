//! # `bible-synoptics` — Books 40–42 & 44: Matthew, Mark, Luke, and Acts
//!
//! All 96 chapters of the Synoptic Gospels and Acts deeply handcrafted in `#![no_std]` Rust,
//! fulfilling the Old Testament messianic prophecies, instituting the New Covenant cup,
//! and reversing the Babel `Utf8Error` at Pentecost.

#![no_std]
extern crate alloc;

pub mod acts;
pub mod luke;
pub mod mark;
pub mod matthew;

use bible_core::{
    BethlehemRuler, BookWitness, Covenant, DavidicThrone, ElijahForerunner, Fulfilled,
    NewCovenantPromise, Prophecy, VirginBirth,
};

/// Execute all 4 Synoptic & Acts books (Books 40, 41, 42, 44) in canonical order.
pub fn run_all_books() -> [BookWitness; 4] {
    [
        matthew::execute(),
        mark::execute(),
        luke::execute(),
        acts::execute(),
    ]
}

#[derive(Debug)]
pub struct SynopticsArc {
    pub nativity: matthew::NativityFulfillment,
    pub new_covenant: Fulfilled<NewCovenantPromise>,
    pub pentecost_restoration: &'static str,
    pub witnesses: [BookWitness; 4],
}

/// Fulfills the Prophets' messianic tokens in Matthew & Luke, heals Genesis 11's Babel
/// `Utf8Error` at Pentecost in Acts 2, and verifies all 4 Synoptic & Acts books.
pub fn execute_division_arc(
    virgin: Prophecy<VirginBirth>,
    bethlehem: Prophecy<BethlehemRuler>,
    davidic: Covenant<DavidicThrone>,
    elijah: Prophecy<ElijahForerunner>,
    new_covenant_promise: Prophecy<NewCovenantPromise>,
    babel_error: core::str::Utf8Error,
) -> SynopticsArc {
    let nativity = matthew::fulfill_incarnation_prophecies(virgin, bethlehem, davidic, elijah);
    let new_covenant = luke::institute_new_covenant_cup(new_covenant_promise);
    let Ok(pentecost_restoration) = acts::pentecost_reverse_babel(Err(babel_error));
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(
            w.passed,
            "Synoptic/Acts book {} failed verification",
            w.name
        );
    }
    SynopticsArc {
        nativity,
        new_covenant,
        pentecost_restoration,
        witnesses,
    }
}
