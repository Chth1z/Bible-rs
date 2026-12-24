//! # `bible-deuterocanon` — Books 67–73: Catholic Deuterocanonical Books
//!
//! All 7 Deuterocanonical Books (137 chapters) deeply handcrafted in `#![no_std]` Rust:
//! Tobit, Judith, Wisdom of Solomon, Sirach (Ecclesiasticus), Baruch, 1 Maccabees, and 2 Maccabees.

#![no_std]
extern crate alloc;

pub mod baruch;
pub mod first_maccabees;
pub mod judith;
pub mod second_maccabees;
pub mod sirach;
pub mod tobit;
pub mod wisdom_of_solomon;

use bible_core::BookWitness;

/// Execute all 7 Catholic Deuterocanonical Books (Books 67–73) in canonical order.
pub fn run_all_books() -> [BookWitness; 7] {
    [
        tobit::execute(),
        judith::execute(),
        wisdom_of_solomon::execute(),
        sirach::execute(),
        baruch::execute(),
        first_maccabees::execute(),
        second_maccabees::execute(),
    ]
}

#[derive(Debug)]
pub struct DeuterocanonArc {
    pub hanukkah_days: u8,
    pub witnesses: [BookWitness; 7],
}

/// Executes all 7 Catholic Deuterocanonical Books and verifies the 8-day Temple rededication.
pub fn execute_division_arc() -> DeuterocanonArc {
    let witnesses = run_all_books();
    for w in &witnesses {
        assert!(w.passed, "Deuterocanon book {} failed verification", w.name);
    }
    DeuterocanonArc {
        hanukkah_days: first_maccabees::HANUKKAH_DAYS,
        witnesses,
    }
}
