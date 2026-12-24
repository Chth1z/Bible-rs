//! # `bible-epistles` — Books 45–65: 13 Pauline Epistles & 8 General Epistles
//!
//! All 21 Epistles (121 chapters) deeply handcrafted in `#![no_std]` Rust,
//! expounding justification by grace, the Body of Christ, the Full Armor of God,
//! the supremacy of Christ's once-for-all sacrifice, and living faith.

#![no_std]
extern crate alloc;

pub mod colossians;
pub mod ephesians;
pub mod first_corinthians;
pub mod first_john;
pub mod first_peter;
pub mod first_thessalonians;
pub mod first_timothy;
pub mod galatians;
pub mod hebrews;
pub mod james;
pub mod jude;
pub mod philemon;
pub mod philippians;
pub mod romans;
pub mod second_corinthians;
pub mod second_john;
pub mod second_peter;
pub mod second_thessalonians;
pub mod second_timothy;
pub mod third_john;
pub mod titus;

use bible_core::{BookWitness, Fulfilled, Prophecy, Salvation, SufferingServant};

/// Execute all 21 Epistles (Books 45–65) in canonical order.
pub fn run_all_books() -> [BookWitness; 21] {
    [
        romans::execute(),
        first_corinthians::execute(),
        second_corinthians::execute(),
        galatians::execute(),
        ephesians::execute(),
        philippians::execute(),
        colossians::execute(),
        first_thessalonians::execute(),
        second_thessalonians::execute(),
        first_timothy::execute(),
        second_timothy::execute(),
        titus::execute(),
        philemon::execute(),
        hebrews::execute(),
        james::execute(),
        first_peter::execute(),
        second_peter::execute(),
        first_john::execute(),
        second_john::execute(),
        third_john::execute(),
        jude::execute(),
    ]
}

#[derive(Debug)]
pub struct EpistlesArc {
    pub justification: romans::JustificationVerdict,
    pub servant_fulfilled: Fulfilled<SufferingServant>,
    pub witnesses: [BookWitness; 21],
}

/// Applies `Salvation` from the Cross to declare zero condemnation (Romans 8:1),
/// verifies once-for-all supremacy fulfilling Isaiah 53 (Hebrews 10), and checks all 21 Epistles.
pub fn execute_division_arc(
    salvation: &Salvation,
    suffering_servant: Prophecy<SufferingServant>,
) -> EpistlesArc {
    let justification = romans::declare_no_condemnation(salvation);
    let servant_fulfilled = hebrews::verify_once_for_all_supremacy(salvation, suffering_servant);
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Epistle {} failed verification", w.name);
    }
    EpistlesArc {
        justification,
        servant_fulfilled,
        witnesses,
    }
}
