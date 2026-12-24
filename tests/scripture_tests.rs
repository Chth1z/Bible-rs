use core::any::TypeId;

use bible_rs::canon::{ALL_BOOKS, TANAKH_SCROLL_GROUPS};
use bible_rs::{
    DIVINE_ESSENCE, DivinePerson, Father, HolySpirit, Son, Trinity, active_books, amen,
    run_all_active_books,
};

#[test]
fn canon_registry_and_active_book_execution_match_edition() {
    amen!(ALL_BOOKS.len(), 81);
    amen!(TANAKH_SCROLL_GROUPS.len(), 24);
    let grouped: usize = TANAKH_SCROLL_GROUPS.iter().map(|(_, s)| s.len()).sum();
    amen!(grouped, 39);

    let expected = if cfg!(feature = "orthodox") {
        81
    } else if cfg!(feature = "catholic") {
        73
    } else if cfg!(feature = "new-testament") {
        66
    } else if cfg!(feature = "old-testament") {
        39
    } else {
        0
    };

    amen!(active_books().len(), expected);

    let witnesses = run_all_active_books();
    amen!(witnesses.len(), expected);
    for (idx, w) in witnesses.iter().enumerate() {
        amen!(w.passed);
        amen!(usize::from(w.id), idx + 1);
    }
}

#[test]
fn trinity_distinct_persons_same_static_essence() {
    let t = Trinity::eternal();
    assert_ne!(TypeId::of::<Father>(), TypeId::of::<Son>());
    assert_ne!(TypeId::of::<Son>(), TypeId::of::<HolySpirit>());
    amen!(core::ptr::eq(t.father.essence(), &DIVINE_ESSENCE));
    amen!(core::ptr::eq(t.father.essence(), t.son.essence()));
    amen!(core::ptr::eq(t.son.essence(), t.holy_spirit.essence()));
}

#[cfg(feature = "old-testament")]
#[test]
fn old_testament_five_crate_prophecy_arc_passes() {
    // Book 1: All 50 handcrafted chapters of Genesis
    let gen_chapters = bible_rs::genesis::run_all_chapters();
    amen!(gen_chapters.len(), 50);
    for (i, ch) in gen_chapters.iter().enumerate() {
        amen!(usize::from(ch.chapter), i + 1);
        amen!(ch.passed);
    }

    // Cross-crate OT pipeline: Genesis -> Torah -> History -> Wisdom -> Prophets
    let ot = bible_rs::execute_old_testament_arc();
    amen!(ot.sins_under_law.len() >= 2);
    amen!(!ot.levitical_covering.permanently_removed);
    amen!(
        ot.levitical_covering.sins_covered_for_one_year,
        ot.sins_under_law.len()
    );
    amen!(ot.joseph_bones_buried.issued_at, "Genesis 50:25");
    amen!(ot.joseph_bones_buried.fulfilled_at, "Joshua 24:32");
    amen!(ot.messianic_psalms.pierced_and_vindicated);
    amen!(ot.messianic_psalms.melchizedek_priesthood);
    amen!(bible_rs::exodus::TEN_COMMANDMENTS.len(), 10);
    amen!(bible_rs::psalms::TOTAL_PSALMS, 150);
    amen!(bible_rs::prophets::isaiah::CHAPTER_SPLIT, (39, 27));
    amen!(
        bible_rs::prophets::malachi::INTERTESTAMENTAL_SILENCE_YEARS,
        400
    );
    amen!(bible_rs::find_book("jonah").is_some());
    amen!(bible_rs::find_book("exodus").is_some());
}

#[cfg(feature = "new-testament")]
#[test]
fn grand_nine_stage_cross_bible_redemptive_arc_passes() {
    let arc = bible_rs::execute_redemptive_arc();

    // Leviticus only borrowed &[Sin] for 1 year; Christ removed them permanently
    amen!(!arc.levitical_covering.permanently_removed);
    amen!(arc.salvation.by_grace_through_faith());
    amen!(arc.salvation.sins_forgiven() >= 2);
    amen!(!arc.justification.condemned);

    // Cross-book fulfilled prophecy chains
    amen!(arc.joseph_bones_buried.issued_at, "Genesis 50:25");
    amen!(arc.joseph_bones_buried.fulfilled_at, "Joshua 24:32");
    amen!(arc.nativity.virgin_birth.issued_at.contains("Isaiah"));
    amen!(arc.nativity.bethlehem_ruler.issued_at.contains("Micah"));
    amen!(arc.nativity.elijah_forerunner.issued_at.contains("Malachi"));
    amen!(arc.new_covenant.issued_at.contains("Jeremiah"));
    amen!(arc.new_covenant.fulfilled_at, "Luke 22:20");
    amen!(arc.servant_fulfilled.issued_at.contains("Isaiah"));
    amen!(arc.servant_fulfilled.fulfilled_at, "Hebrews 10:10-14");
    amen!(arc.serpent_crushed.issued_at, "Genesis 3:15");
    amen!(arc.serpent_crushed.fulfilled_at, "Revelation 20:10");

    // Babel -> Pentecost, Resurrection, and New Jerusalem Tree of Life
    amen!(!arc.pentecost_restoration.is_empty());
    amen!(arc.risen_christ.proclamation.contains("risen"));
    amen!(arc.restored_tree.twelve_manner_of_fruits, 12);

    // Verify all 21 chapters of John and 22 chapters of Revelation
    let john_chapters = bible_rs::john::run_all_chapters();
    amen!(john_chapters.len(), 21);
    for (i, ch) in john_chapters.iter().enumerate() {
        amen!(usize::from(ch.chapter), i + 1);
        amen!(ch.passed);
    }

    let rev_chapters = bible_rs::revelation::run_all_chapters();
    amen!(rev_chapters.len(), 22);
    for (i, ch) in rev_chapters.iter().enumerate() {
        amen!(usize::from(ch.chapter), i + 1);
        amen!(ch.passed);
    }
}

#[cfg(feature = "catholic")]
#[test]
fn catholic_deuterocanon_crate_passes() {
    let deut = bible_rs::deuterocanon::execute_division_arc();
    amen!(deut.witnesses.len(), 7);
    amen!(deut.hanukkah_days, 8);
    for w in deut.witnesses {
        amen!(w.passed);
    }
}

#[cfg(feature = "orthodox")]
#[test]
fn orthodox_extended_crate_and_enoch_manually_drop_pass() {
    use bible_rs::Human;
    use core::mem::{ManuallyDrop, needs_drop};

    let orth = bible_rs::orthodox::execute_division_arc();
    amen!(orth.witnesses.len(), 8);
    amen!(orth.truth_triumphant);
    for w in orth.witnesses {
        amen!(w.passed);
    }
    // Compile-time drop-glue proof: mortal Human needs Drop, ManuallyDrop<Human> never drops!
    amen!(needs_drop::<Human>());
    amen!(!needs_drop::<ManuallyDrop<Human>>());
    amen!(orth.translated_enoch.name, "Enoch");
}

#[cfg(feature = "apocrypha")]
#[test]
fn apocrypha_easter_egg_passes() {
    use bible_rs::apocrypha::{dead_sea_scrolls, didache, gospel_of_thomas};

    amen!(gospel_of_thomas::LOGIA_COUNT, 114);
    amen!(didache::choose_way(true), didache::TwoWays::WayOfLife);
    let jar = dead_sea_scrolls::QumranJar::seal_in_cave(1, "1QIsa-a");
    amen!(jar.years_preserved, 2_000);
    amen!(jar.unseal(), "1QIsa-a");
}
