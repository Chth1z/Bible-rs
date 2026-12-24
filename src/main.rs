use std::env;

use bible_rs::canon::{DepthLevel, TANAKH_SCROLL_GROUPS};
use bible_rs::{
    DivinePerson, Trinity, active_books, active_edition_name, find_book, run_all_active_books,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("arc") => cmd_arc(),
        Some("verify") => cmd_verify(),
        Some("genesis") => cmd_genesis(args.get(2).map(String::as_str)),
        Some("books" | "--list") => print_book_list(),
        Some("canon" | "--canon") => print_canon_info(),
        Some("book" | "--book") => {
            if let Some(q) = args.get(2) {
                print_book_lookup(q);
            } else {
                println!("Usage: bible-rs book <name|slug>  (e.g. `bible-rs book exodus`)");
            }
        }
        Some("--help" | "-h" | "help") => print_help(),
        _ => run_showcase(),
    }
}

fn print_help() {
    println!("Bible-rs v1.0.0 — The Old Testament (Tanakh Edition) in Pure #![no_std] Rust");
    println!("Active Edition: {}\n", active_edition_name());
    println!("Commands:");
    println!("  (default)          Execute all 6 OT crates, 39 books, and the Prophecy Arc");
    println!("  arc                Trace the 5-crate Old Testament Prophecy Arc (Gen -> Mal)");
    println!("  verify             Execute & verify all 39 Old Testament books (929 chapters)");
    println!("  genesis [chapter]  Execute all 50 handcrafted chapters of Genesis (1..=50)");
    println!("  books / --list     List all 39 Old Testament books and Rust architectures");
    println!("  canon / --canon    Display the 24-scroll Tanakh grouping");
    println!("  book <name|slug>   Inspect a single book's metadata and Rust pattern");
}

fn cmd_arc() {
    #[cfg(feature = "old-testament")]
    {
        let ot = bible_rs::execute_old_testament_arc();
        println!("====================================================================");
        println!("  Old Testament / Tanakh 5-Crate Prophecy Arc (Genesis -> Malachi)");
        println!("====================================================================");
        println!(
            "  1. [Genesis 1-50]     Fall emitted {} sin(s), LockedTreeOfLife, Prophecy<SeedOfWoman>, Joseph's Oath",
            ot.sins_under_law.len()
        );
        println!(
            "  2. [Torah / Lev 16]   Exodus carries Joseph's bones; Leviticus borrows &[Sin] (permanently_removed={})",
            ot.levitical_covering.permanently_removed
        );
        println!(
            "  3. [History / 2 Sam]  Joseph's bones buried ({} -> {}) | Davidic Covenant: {}",
            ot.joseph_bones_buried.issued_at,
            ot.joseph_bones_buried.fulfilled_at,
            ot.davidic_covenant.reference
        );
        println!(
            "  4. [Wisdom / Psalms]  Messianic Psalms ({} & {})",
            ot.messianic_psalms.psalm_22_ref, ot.messianic_psalms.psalm_110_ref
        );
        println!(
            "  5. [Prophets]         Unfulfilled tokens awaiting Messiah: {}, {}, {}, {}, {}",
            ot.virgin_birth.issued_at,
            ot.suffering_servant.issued_at,
            ot.new_covenant.issued_at,
            ot.bethlehem_ruler.issued_at,
            ot.elijah_forerunner.issued_at
        );
        println!(
            "  -> 400 years of prophetic silence; New Testament fulfillment arrives in v2.0.0."
        );
    }
    #[cfg(not(feature = "old-testament"))]
    {
        println!("Core ontology only; enable `--features tanakh`.");
    }
}

fn cmd_verify() {
    let witnesses = run_all_active_books();
    let passed = witnesses.iter().filter(|w| w.passed).count();
    let total_chapters: u32 = witnesses
        .iter()
        .map(|w| u32::from(w.chapters_modeled))
        .sum();
    println!("====================================================================");
    println!(
        "  Tanakh Verification: {}/{} Books Passed ({} Chapters Modeled)",
        passed,
        witnesses.len(),
        total_chapters
    );
    println!("====================================================================");
    for w in &witnesses {
        let status = if w.passed { "PASS" } else { "FAIL" };
        println!(
            "  [{status}] #{:>2} {:<20} ({:>3} ch) | {}",
            w.id, w.name, w.chapters_modeled, w.pattern
        );
    }
    assert_eq!(passed, witnesses.len(), "All Tanakh books must pass");
}

fn cmd_genesis(chapter_arg: Option<&str>) {
    #[cfg(feature = "old-testament")]
    {
        let summaries = bible_rs::genesis::run_all_chapters();
        if let Some(arg) = chapter_arg
            && let Ok(ch) = arg.parse::<u8>()
            && let Some(s) = summaries.iter().find(|s| s.chapter == ch)
        {
            println!("Genesis Chapter {}: {}", s.chapter, s.title);
            println!("  Rust Architecture : {}", s.pattern);
            println!("  Invariants Passed : {}", s.passed);
            return;
        }
        let passed = summaries.iter().filter(|s| s.passed).count();
        println!("============================================================");
        println!(
            "  Book 1: Genesis — All 50 Handcrafted Chapters ({}/50 passed)",
            passed
        );
        println!("============================================================");
        for s in summaries {
            println!("  [{:>2}] {:<42} | {}", s.chapter, s.title, s.pattern);
        }
    }
    #[cfg(not(feature = "old-testament"))]
    {
        let _ = chapter_arg;
        println!("Old Testament feature is disabled.");
    }
}

fn print_canon_info() {
    let books = active_books();
    let total_chapters: u32 = books.iter().map(|b| u32::from(b.chapters)).sum();
    println!("============================================================");
    println!("  Active Edition: {}", active_edition_name());
    println!(
        "  Active Books: {} | Traditional Scrolls: 24 | Total Chapters: {}",
        books.len(),
        total_chapters
    );
    println!("============================================================\n");
    for (idx, (name, slugs)) in TANAKH_SCROLL_GROUPS.iter().enumerate() {
        println!(
            "  {:>2}. {:<28} ({} book{})",
            idx + 1,
            name,
            slugs.len(),
            if slugs.len() == 1 { "" } else { "s" }
        );
    }
}

fn print_book_list() {
    let books = active_books();
    println!("============================================================");
    println!("  {} — {} Books", active_edition_name(), books.len());
    println!("============================================================");
    for b in books {
        let badge = match b.depth {
            DepthLevel::FullChapterByChapter => "CH-BY-CH",
            DepthLevel::DeepBookCrate => "CRATE   ",
        };
        println!(
            "{:>2}. [{badge}] {:<18} | {:>3} ch | [{:<18}] => {}",
            b.id,
            b.name,
            b.chapters,
            b.division.label(),
            b.rust_pattern
        );
    }
}

fn print_book_lookup(query: &str) {
    match find_book(query) {
        Some(b) => {
            println!("Book #{}: {}", b.id, b.name);
            println!("  Division     : {}", b.division.label());
            println!("  Chapters     : {}", b.chapters);
            println!("  Depth        : {:?}", b.depth);
            println!("  Module slug  : {}", b.slug);
            println!("  Rust Pattern : {}", b.rust_pattern);
        }
        None => println!("Book \"{}\" not found in Tanakh v1.0.0.", query),
    }
}

fn run_showcase() {
    let witnesses = run_all_active_books();
    let passed = witnesses.iter().filter(|w| w.passed).count();
    let total_chapters: u32 = witnesses
        .iter()
        .map(|w| u32::from(w.chapters_modeled))
        .sum();

    println!("====================================================================");
    println!("  Bible-rs v1.0.0 — The Old Testament (Tanakh Edition)");
    println!(
        "  Verified: {passed}/{} Books | {total_chapters} Chapters | 0 External Deps",
        witnesses.len()
    );
    println!("====================================================================\n");

    let trinity = Trinity::eternal();
    println!(
        "[Essence]      {} / {} / {} -> shared 'static ptr: {}",
        trinity.father.person_name(),
        trinity.son.person_name(),
        trinity.holy_spirit.person_name(),
        core::ptr::eq(trinity.father.essence(), trinity.son.essence())
    );

    #[cfg(feature = "old-testament")]
    {
        let gen_ok = bible_rs::genesis::run_all_chapters()
            .iter()
            .filter(|s| s.passed)
            .count();
        let torah_ok = bible_rs::torah::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        let hist_ok = bible_rs::history::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        let wis_ok = bible_rs::wisdom::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        let prop_ok = bible_rs::prophets::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        println!(
            "[Tanakh 39]    Genesis {gen_ok}/50 ch | Torah {torah_ok}/4 | History {hist_ok}/12 | Wisdom {wis_ok}/5 | Prophets {prop_ok}/17"
        );
    }

    println!();
    cmd_arc();
}
