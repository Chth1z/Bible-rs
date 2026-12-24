use std::env;

use bible_rs::canon::{ALL_BOOKS, DepthLevel, TANAKH_SCROLL_GROUPS};
use bible_rs::{
    DivinePerson, Trinity, active_books, active_edition_name, find_book, run_all_active_books,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("arc") => cmd_arc(),
        Some("verify") => cmd_verify(),
        Some("genesis") => cmd_genesis(args.get(2).map(String::as_str)),
        Some("john") => cmd_john(args.get(2).map(String::as_str)),
        Some("revelation") => cmd_revelation(args.get(2).map(String::as_str)),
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
    println!("Bible-rs v2.0.0 — The Complete 81-Book Bible in Pure #![no_std] Rust");
    println!("Active Edition: {}\n", active_edition_name());
    println!("Commands:");
    println!(
        "  (default)             Execute all active crates, books, and the Grand Redemptive Arc"
    );
    println!(
        "  arc                   Trace the 9-stage cross-crate type-checked pipeline (Gen 1 -> Rev 22)"
    );
    println!(
        "  verify                Execute & verify every single active canonical book in order"
    );
    println!(
        "  genesis [chapter]     Execute all 50 handcrafted chapters of Genesis (or inspect 1..=50)"
    );
    println!(
        "  john [chapter]        Execute all 21 handcrafted chapters of John (or inspect 1..=21)"
    );
    println!(
        "  revelation [chapter]  Execute all 22 handcrafted chapters of Revelation (#![forbid(unsafe_code)])"
    );
    println!(
        "  books / --list        List all active canonical books and their Rust architectures"
    );
    println!(
        "  canon / --canon       Compare the 4 canonical editions & 24-scroll Tanakh grouping"
    );
    println!("  book <name|slug>      Inspect a single book's metadata and Rust pattern");
}

fn cmd_arc() {
    #[cfg(feature = "new-testament")]
    {
        let arc = bible_rs::execute_redemptive_arc();
        println!("====================================================================");
        println!("  Grand 9-Stage Cross-Crate Type-Checked Redemptive Arc (Gen -> Rev)");
        println!("====================================================================");
        println!(
            "  1. [Genesis 1-50]     Creation -> Fall (non-Copy Sin, LockedTreeOfLife, SeedOfWoman) -> Babel -> Joseph's Oath"
        );
        println!(
            "  2. [Torah / Lev 16]   Exodus carries Joseph's bones; Leviticus borrows &[Sin] (covered={}, permanently_removed={})",
            arc.levitical_covering.sins_covered_for_one_year,
            arc.levitical_covering.permanently_removed
        );
        println!(
            "  3. [History / Josh]   Fulfilled<JosephBonesPromise> ({} -> {}) + Covenant<DavidicThrone>",
            arc.joseph_bones_buried.issued_at, arc.joseph_bones_buried.fulfilled_at
        );
        println!(
            "  4. [Wisdom / Psalms]  Messianic witness ({} & {}): pierced={}, melchizedek={}",
            arc.messianic_psalms.psalm_22_ref,
            arc.messianic_psalms.psalm_110_ref,
            arc.messianic_psalms.pierced_and_vindicated,
            arc.messianic_psalms.melchizedek_priesthood
        );
        println!(
            "  5. [Prophets -> Matt] VirginBirth ({}->{}), Bethlehem ({}->{}), Elijah ({}->{})",
            arc.nativity.virgin_birth.issued_at,
            arc.nativity.virgin_birth.fulfilled_at,
            arc.nativity.bethlehem_ruler.issued_at,
            arc.nativity.bethlehem_ruler.fulfilled_at,
            arc.nativity.elijah_forerunner.issued_at,
            arc.nativity.elijah_forerunner.fulfilled_at
        );
        println!(
            "  6. [Luke 22 & Acts 2] NewCovenant ({}->{}) | Babel Utf8Error -> \"{}\"",
            arc.new_covenant.issued_at, arc.new_covenant.fulfilled_at, arc.pentecost_restoration
        );
        println!(
            "  7. [John 19-20]       Jesus::offer_once_for_all dropped {} sin(s) -> {:?} | \"{}\"",
            arc.salvation.sins_forgiven(),
            arc.salvation,
            arc.risen_christ.proclamation
        );
        println!(
            "  8. [Rom 8 & Heb 10]   Condemned={} | SufferingServant ({} -> {})",
            arc.justification.condemned,
            arc.servant_fulfilled.issued_at,
            arc.servant_fulfilled.fulfilled_at
        );
        println!(
            "  9. [Revelation 20-22] SeedOfWoman ({}->{}) | TreeOfLife unlocked (#![forbid(unsafe_code)]): {} fruits",
            arc.serpent_crushed.issued_at,
            arc.serpent_crushed.fulfilled_at,
            arc.restored_tree.twelve_manner_of_fruits
        );
    }
    #[cfg(all(feature = "old-testament", not(feature = "new-testament")))]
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
        println!("  -> New Testament fulfillment arrives in v2.0.0 (`--features protestant`).");
    }
    #[cfg(not(feature = "old-testament"))]
    {
        println!("Core ontology only; enable `tanakh`, `protestant`, `catholic`, or `orthodox`.");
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
        "  Canonical Verification: {}/{} Books Passed ({} Chapters Modeled)",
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
    assert_eq!(passed, witnesses.len(), "All active books must pass");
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

fn cmd_john(chapter_arg: Option<&str>) {
    #[cfg(feature = "new-testament")]
    {
        let summaries = bible_rs::john::run_all_chapters();
        if let Some(arg) = chapter_arg
            && let Ok(ch) = arg.parse::<u8>()
            && let Some(s) = summaries.iter().find(|s| s.chapter == ch)
        {
            println!("John Chapter {}: {}", s.chapter, s.title);
            println!("  Rust Architecture : {}", s.pattern);
            println!("  Invariants Passed : {}", s.passed);
            return;
        }
        let passed = summaries.iter().filter(|s| s.passed).count();
        println!("============================================================");
        println!(
            "  Book 43: Gospel of John — All 21 Handcrafted Chapters ({}/21 passed)",
            passed
        );
        println!("============================================================");
        for s in summaries {
            println!("  [{:>2}] {:<42} | {}", s.chapter, s.title, s.pattern);
        }
    }
    #[cfg(not(feature = "new-testament"))]
    {
        let _ = chapter_arg;
        println!("New Testament feature is disabled in this edition.");
    }
}

fn cmd_revelation(chapter_arg: Option<&str>) {
    #[cfg(feature = "new-testament")]
    {
        let summaries = bible_rs::revelation::run_all_chapters();
        if let Some(arg) = chapter_arg
            && let Ok(ch) = arg.parse::<u8>()
            && let Some(s) = summaries.iter().find(|s| s.chapter == ch)
        {
            println!("Revelation Chapter {}: {}", s.chapter, s.title);
            println!("  Rust Architecture : {}", s.pattern);
            println!("  Safety Guarantee  : #![forbid(unsafe_code)]");
            println!("  Invariants Passed : {}", s.passed);
            return;
        }
        let passed = summaries.iter().filter(|s| s.passed).count();
        println!("============================================================");
        println!(
            "  Book 66: Revelation — All 22 Handcrafted Chapters ({}/22 passed, #![forbid(unsafe_code)])",
            passed
        );
        println!("============================================================");
        for s in summaries {
            println!("  [{:>2}] {:<42} | {}", s.chapter, s.title, s.pattern);
        }
    }
    #[cfg(not(feature = "new-testament"))]
    {
        let _ = chapter_arg;
        println!("New Testament feature is disabled in this edition.");
    }
}

fn print_canon_info() {
    let books = active_books();
    let total_chapters: u32 = books.iter().map(|b| u32::from(b.chapters)).sum();
    let chapter_modules: u16 = books
        .iter()
        .filter(|b| b.depth == DepthLevel::FullChapterByChapter)
        .map(|b| b.chapters)
        .sum();
    println!("============================================================");
    println!("  Active Edition: {}", active_edition_name());
    println!(
        "  Active Books: {} / {} | Total Chapters: {} | 1-File/Chapter Modules: {}",
        books.len(),
        ALL_BOOKS.len(),
        total_chapters,
        chapter_modules
    );
    println!("============================================================\n");
    println!("Switch Canonical Editions via Cargo Features:");
    println!(
        "  1) Tanakh (39 OT / 24 scrolls) : cargo run --no-default-features --features tanakh"
    );
    println!("  2) Protestant (66 books)       : cargo run");
    println!("  3) Catholic (73 books)         : cargo run --features catholic");
    println!("  4) Orthodox (81 books)         : cargo run --features orthodox");
    println!("  5) All Features (+Apocrypha)   : cargo run --all-features");
    println!("\nTraditional Tanakh 24-Scroll Grouping (39 Old Testament Books):");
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
        None => {
            println!("Book \"{}\" not found in {}.", query, active_edition_name());
            println!(
                "Tip: Enable `--features catholic` or `--features orthodox` for extended canons."
            );
        }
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
    println!("  Bible-rs v2.0.0 — The Complete 81-Book Bible in #![no_std] Rust");
    println!("  Edition: {}", active_edition_name());
    println!(
        "  Verified: {}/{} Books | {} Chapters Modeled | 0 External Dependencies",
        passed,
        witnesses.len(),
        total_chapters
    );
    println!("====================================================================\n");

    let trinity = Trinity::eternal();
    println!(
        "[Trinity]      {} / {} / {} -> shared 'static Essence ptr: {}",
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
            "[Old Test.]    Genesis {gen_ok}/50 ch | Torah {torah_ok}/4 | History {hist_ok}/12 | Wisdom {wis_ok}/5 | Prophets {prop_ok}/17"
        );
    }

    #[cfg(feature = "new-testament")]
    {
        let syn_ok = bible_rs::synoptics::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        let john_ok = bible_rs::john::run_all_chapters()
            .iter()
            .filter(|s| s.passed)
            .count();
        let epi_ok = bible_rs::epistles::run_all_books()
            .iter()
            .filter(|w| w.passed)
            .count();
        let rev_ok = bible_rs::revelation::run_all_chapters()
            .iter()
            .filter(|s| s.passed)
            .count();
        println!(
            "[New Test.]    Synoptics+Acts {syn_ok}/4 | John {john_ok}/21 ch | Epistles {epi_ok}/21 | Revelation {rev_ok}/22 ch (#![forbid(unsafe_code)])"
        );
    }

    #[cfg(feature = "catholic")]
    {
        let deut = bible_rs::deuterocanon::execute_division_arc();
        println!(
            "[Catholic +7]  {}/7 Deuterocanonical books passed | Hanukkah = {} days",
            deut.witnesses.iter().filter(|w| w.passed).count(),
            deut.hanukkah_days
        );
    }

    #[cfg(feature = "orthodox")]
    {
        use bible_rs::dust_returned_count;
        let before = dust_returned_count();
        let (ok_count, truth_won) = {
            let orth = bible_rs::orthodox::execute_division_arc();
            (
                orth.witnesses.iter().filter(|w| w.passed).count(),
                orth.truth_triumphant,
            )
        };
        println!(
            "[Orthodox +8]  {ok_count}/8 Extended books passed | 1 Esdras Truth won={truth_won} | Enoch ManuallyDrop dust: {before} -> {}",
            dust_returned_count()
        );
    }

    #[cfg(feature = "apocrypha")]
    {
        use bible_rs::apocrypha::{dead_sea_scrolls, gospel_of_thomas};
        let jar = dead_sea_scrolls::QumranJar::seal_in_cave(1, "Great Isaiah Scroll (1QIsa-a)");
        println!(
            "[Apocrypha]    Gospel of Thomas={} logia | Dead Sea Scrolls={}",
            gospel_of_thomas::LOGIA_COUNT,
            jar.unseal()
        );
    }

    println!();
    cmd_arc();
    println!(
        "\nTry: `bible-rs verify`, `bible-rs arc`, `bible-rs genesis`, `bible-rs john`, `bible-rs revelation`, `bible-rs books`, `bible-rs canon`."
    );
}
