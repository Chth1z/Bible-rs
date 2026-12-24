//! # `bible-orthodox` — Books 74–81: Orthodox & Ethiopian Extended Canon
//!
//! All 8 Orthodox & Ethiopian Extended Books (210 chapters) deeply handcrafted in `#![no_std]` Rust:
//! 1–2 Esdras, Prayer of Manasseh, Psalm 151, 3–4 Maccabees, 1 Enoch (`ManuallyDrop<Human>`), and Jubilees.

#![no_std]
extern crate alloc;

pub mod enoch;
pub mod first_esdras;
pub mod fourth_maccabees;
pub mod jubilees;
pub mod prayer_of_manasseh;
pub mod psalm_151;
pub mod second_esdras;
pub mod third_maccabees;

use bible_core::{BookWitness, Human};
use core::mem::ManuallyDrop;

/// Execute all 8 Orthodox Extended Books (Books 74–81) in canonical order.
pub fn run_all_books() -> [BookWitness; 8] {
    [
        first_esdras::execute(),
        second_esdras::execute(),
        prayer_of_manasseh::execute(),
        psalm_151::execute(),
        third_maccabees::execute(),
        fourth_maccabees::execute(),
        enoch::execute(),
        jubilees::execute(),
    ]
}

#[derive(Debug)]
pub struct OrthodoxArc {
    pub translated_enoch: ManuallyDrop<Human>,
    pub truth_triumphant: bool,
    pub witnesses: [BookWitness; 8],
}

/// Executes all 8 Orthodox Extended Books, demonstrating Enoch's translation via
/// `ManuallyDrop<Human>` (never invoking mortal `Drop`) and Truth's triumph in 1 Esdras.
pub fn execute_division_arc() -> OrthodoxArc {
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Orthodox book {} failed verification", w.name);
    }
    let translated_enoch = enoch::walk_with_god_and_be_taken(Human::from_dust("Enoch"));
    OrthodoxArc {
        translated_enoch,
        truth_triumphant: first_esdras::truth_triumphs_above_all(),
        witnesses,
    }
}
