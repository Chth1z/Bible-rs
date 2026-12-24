use core::any::TypeId;

use bible_rs::canon::TANAKH_SCROLL_GROUPS;
use bible_rs::{
    DIVINE_ESSENCE, DivinePerson, Father, HolySpirit, Son, Trinity, active_books, amen,
    run_all_active_books,
};

#[test]
fn tanakh_scrolls_and_active_books_match() {
    amen!(TANAKH_SCROLL_GROUPS.len(), 24);
    let grouped: usize = TANAKH_SCROLL_GROUPS.iter().map(|(_, s)| s.len()).sum();
    amen!(grouped, 39);

    let expected = if cfg!(feature = "old-testament") {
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
fn divine_essence_is_static_and_unique() {
    let t = Trinity::eternal();
    assert_ne!(TypeId::of::<Father>(), TypeId::of::<Son>());
    assert_ne!(TypeId::of::<Son>(), TypeId::of::<HolySpirit>());
    amen!(core::ptr::eq(t.father.essence(), &DIVINE_ESSENCE));
}

#[cfg(feature = "old-testament")]
#[test]
fn old_testament_five_crate_prophecy_arc_passes() {
    let gen_chapters = bible_rs::genesis::run_all_chapters();
    amen!(gen_chapters.len(), 50);
    for (i, ch) in gen_chapters.iter().enumerate() {
        amen!(usize::from(ch.chapter), i + 1);
        amen!(ch.passed);
    }

    let ot = bible_rs::execute_old_testament_arc();
    amen!(ot.sins_under_law.len() >= 2);
    amen!(!ot.levitical_covering.permanently_removed);
    amen!(ot.joseph_bones_buried.issued_at, "Genesis 50:25");
    amen!(ot.joseph_bones_buried.fulfilled_at, "Joshua 24:32");
    amen!(ot.messianic_psalms.pierced_and_vindicated);
    amen!(bible_rs::exodus::TEN_COMMANDMENTS.len(), 10);
    amen!(bible_rs::psalms::TOTAL_PSALMS, 150);
    amen!(bible_rs::prophets::isaiah::CHAPTER_SPLIT, (39, 27));
    amen!(
        bible_rs::prophets::malachi::INTERTESTAMENTAL_SILENCE_YEARS,
        400
    );
    amen!(bible_rs::find_book("jonah").is_some());
}
