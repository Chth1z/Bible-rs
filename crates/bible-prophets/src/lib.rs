//! # `bible-prophets` — Books 23–39: Major Prophets & Twelve Minor Prophets
//!
//! All 17 Prophetic Books (250 chapters) deeply handcrafted in `#![no_std]` Rust,
//! issuing the type-level `Prophecy<P>` tokens fulfilled in the New Testament.

#![no_std]
extern crate alloc;

pub mod amos;
pub mod daniel;
pub mod ezekiel;
pub mod habakkuk;
pub mod haggai;
pub mod hosea;
pub mod isaiah;
pub mod jeremiah;
pub mod joel;
pub mod jonah;
pub mod lamentations;
pub mod malachi;
pub mod micah;
pub mod nahum;
pub mod obadiah;
pub mod zechariah;
pub mod zephaniah;

use bible_core::{
    BethlehemRuler, BookWitness, ElijahForerunner, NewCovenantPromise, Prophecy, SufferingServant,
    VirginBirth,
};

/// Execute all 17 Prophetic Books (Books 23–39) in canonical order.
pub fn run_all_books() -> [BookWitness; 17] {
    [
        isaiah::execute(),
        jeremiah::execute(),
        lamentations::execute(),
        ezekiel::execute(),
        daniel::execute(),
        hosea::execute(),
        joel::execute(),
        amos::execute(),
        obadiah::execute(),
        jonah::execute(),
        micah::execute(),
        nahum::execute(),
        habakkuk::execute(),
        zephaniah::execute(),
        haggai::execute(),
        zechariah::execute(),
        malachi::execute(),
    ]
}

#[derive(Debug)]
pub struct ProphetsArc {
    pub virgin_birth: Prophecy<VirginBirth>,
    pub suffering_servant: Prophecy<SufferingServant>,
    pub new_covenant: Prophecy<NewCovenantPromise>,
    pub bethlehem_ruler: Prophecy<BethlehemRuler>,
    pub elijah_forerunner: Prophecy<ElijahForerunner>,
    pub witnesses: [BookWitness; 17],
}

/// Issues the 5 canonical Messianic prophecies across Isaiah, Jeremiah, Micah, and Malachi
/// and verifies all 17 Prophetic Books.
pub fn execute_division_arc() -> ProphetsArc {
    let virgin_birth = isaiah::prophesy_virgin_birth();
    let suffering_servant = isaiah::prophesy_suffering_servant();
    let new_covenant = jeremiah::prophesy_new_covenant();
    let bethlehem_ruler = micah::prophesy_bethlehem_ruler();
    let elijah_forerunner = malachi::prophesy_elijah_forerunner();
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Prophetic book {} failed verification", w.name);
    }
    ProphetsArc {
        virgin_birth,
        suffering_servant,
        new_covenant,
        bethlehem_ruler,
        elijah_forerunner,
        witnesses,
    }
}
