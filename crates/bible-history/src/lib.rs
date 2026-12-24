//! # `bible-history` — Books 6–17: Joshua through Esther
//!
//! All 12 Historical Books (249 chapters) deeply handcrafted in `#![no_std]` Rust,
//! bridging the fulfillment of Joseph's bones oath at Shechem (Joshua 24:32) through
//! the eternal Davidic Covenant (2 Samuel 7:16), divided monarchy, exile, and return.

#![no_std]
extern crate alloc;

pub mod esther;
pub mod ezra;
pub mod first_chronicles;
pub mod first_kings;
pub mod first_samuel;
pub mod joshua;
pub mod judges;
pub mod nehemiah;
pub mod ruth;
pub mod second_chronicles;
pub mod second_kings;
pub mod second_samuel;

use bible_core::{BookWitness, Covenant, DavidicThrone, Fulfilled, JosephBonesPromise, Prophecy};

/// Execute all 12 Historical Books (Books 6–17) in canonical order.
pub fn run_all_books() -> [BookWitness; 12] {
    [
        joshua::execute(),
        judges::execute(),
        ruth::execute(),
        first_samuel::execute(),
        second_samuel::execute(),
        first_kings::execute(),
        second_kings::execute(),
        first_chronicles::execute(),
        second_chronicles::execute(),
        ezra::execute(),
        nehemiah::execute(),
        esther::execute(),
    ]
}

#[derive(Debug)]
pub struct HistoryArc {
    pub joseph_bones_buried: Fulfilled<JosephBonesPromise>,
    pub davidic_covenant: Covenant<DavidicThrone>,
    pub witnesses: [BookWitness; 12],
}

/// Fulfills Joseph's Exodus oath at Shechem (Joshua 24:32), establishes the eternal
/// Davidic Throne Covenant (2 Samuel 7:16), and verifies all 12 Historical Books.
pub fn execute_division_arc(joseph_bones: Prophecy<JosephBonesPromise>) -> HistoryArc {
    let joseph_bones_buried = joshua::bury_josephs_bones_at_shechem(joseph_bones);
    let davidic_covenant = second_samuel::establish_davidic_covenant();
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "History book {} failed verification", w.name);
    }
    HistoryArc {
        joseph_bones_buried,
        davidic_covenant,
        witnesses,
    }
}
