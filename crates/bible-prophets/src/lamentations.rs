//! # Book 25: Lamentations (5 Chapters)
//!
//! Five funeral dirges in limping Qinah (`3 + 2`) meter weeping over fallen Jerusalem:
//! exact 22-letter Hebrew alphabetic acrostic architecture across all 5 chapters — Ch 1 (22
//! standard Ayin-Pe), Ch 2 (22 Pe-Ayin), Ch 3 (triple acrostic `22 * 3 = 66` verses with the
//! `Cheth` stanza vv. 22-24 at the emotional heart), Ch 4 (22 Pe-Ayin), and Ch 5 (22-verse
//! non-acrostic communal prayer) — alongside the Wormwood-to-Hope typestate and the infinite
//! daily mercy refresh iterator ("They are new every morning: great is thy faithfulness").

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 25;
pub const NAME: &str = "Lamentations";
pub const CHAPTERS: u16 = 5;
pub const PATTERN: &str = "22-letter Hebrew acrostic (22/22/66/22/22) / Pe-Ayin Masoretic order / Ch 3:22-23 daily mercy refresh Iterator / Wormwood-to-Hope typestate";

pub const HEBREW_ALPHABET_LEN: usize = 22;
pub const TRIPLE_ACROSTIC_VERSES: u16 = (HEBREW_ALPHABET_LEN as u16) * 3;
pub const TOTAL_VERSES: u16 = 22 + 22 + TRIPLE_ACROSTIC_VERSES + 22 + 22;

/// Elegiac Qinah meter (3 beats followed by 2 limping beats).
pub const QINAH_METER: (u8, u8) = (3, 2);

/// Standard Hebrew alphabetic order used in Lamentations 1 (Ayin before Pe).
pub const HEBREW_LETTERS_STANDARD: [&str; HEBREW_ALPHABET_LEN] = [
    "Aleph", "Beth", "Gimel", "Daleth", "He", "Vav", "Zayin", "Cheth", "Teth", "Yod", "Kaph",
    "Lamed", "Mem", "Nun", "Samekh", "Ayin", "Pe", "Tsade", "Qoph", "Resh", "Shin", "Tav",
];

/// Masoretic Pe-before-Ayin order used in Lamentations 2, 3, and 4.
pub const HEBREW_LETTERS_PE_AYIN: [&str; HEBREW_ALPHABET_LEN] = [
    "Aleph", "Beth", "Gimel", "Daleth", "He", "Vav", "Zayin", "Cheth", "Teth", "Yod", "Kaph",
    "Lamed", "Mem", "Nun", "Samekh", "Pe", "Ayin", "Tsade", "Qoph", "Resh", "Shin", "Tav",
];

// --- 1. Exact 5-Chapter Hebrew Acrostic Architecture (22, 22, 66, 22, 22) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcrosticForm {
    SingleStandard,
    SinglePeBeforeAyin,
    TriplePeBeforeAyin,
    NonAcrosticPrayer,
}

impl AcrosticForm {
    pub const fn is_acrostic(self) -> bool {
        !matches!(self, Self::NonAcrosticPrayer)
    }
    pub const fn lines_per_letter(self) -> u8 {
        match self {
            Self::TriplePeBeforeAyin => 3,
            Self::SingleStandard | Self::SinglePeBeforeAyin | Self::NonAcrosticPrayer => 1,
        }
    }
    pub const fn verse_count(self) -> u16 {
        (HEBREW_ALPHABET_LEN as u16) * (self.lines_per_letter() as u16)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterDesign {
    pub chapter: u8,
    pub form: AcrosticForm,
    pub verses: u16,
    pub incipit: &'static str,
    pub theme: &'static str,
}

impl ChapterDesign {
    const fn new(
        chapter: u8,
        form: AcrosticForm,
        incipit: &'static str,
        theme: &'static str,
    ) -> Self {
        Self {
            chapter,
            form,
            verses: form.verse_count(),
            incipit,
            theme,
        }
    }
}

pub const CHAPTER_DESIGNS: [ChapterDesign; 5] = [
    ChapterDesign::new(
        1,
        AcrosticForm::SingleStandard,
        "How doth the city sit solitary!",
        "Widowed Zion weeps with none to comfort her",
    ),
    ChapterDesign::new(
        2,
        AcrosticForm::SinglePeBeforeAyin,
        "How hath the Lord covered the daughter of Zion with a cloud!",
        "The day of the LORD's fierce anger",
    ),
    ChapterDesign::new(
        3,
        AcrosticForm::TriplePeBeforeAyin,
        "I am the man that hath seen affliction",
        "Triple acrostic centerpiece: wormwood pivoted into morning mercy",
    ),
    ChapterDesign::new(
        4,
        AcrosticForm::SinglePeBeforeAyin,
        "How is the gold become dim!",
        "Tarnished glory and end of Zion's punishment",
    ),
    ChapterDesign::new(
        5,
        AcrosticForm::NonAcrosticPrayer,
        "Remember, O LORD, what is come upon us",
        "Non-acrostic communal prayer for restoration",
    ),
];

pub const fn chapter_design(chapter: u8) -> Option<&'static ChapterDesign> {
    match chapter {
        1..=5 => Some(&CHAPTER_DESIGNS[(chapter - 1) as usize]),
        _ => None,
    }
}

pub const fn total_book_verses() -> u16 {
    let (mut sum, mut i) = (0u16, 0);
    while i < CHAPTER_DESIGNS.len() {
        sum += CHAPTER_DESIGNS[i].verses;
        i += 1;
    }
    sum
}

// --- 2. Acrostic Verse Iterator (Single, Triple 66-Verse, & Non-Acrostic Ch 5) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcrosticVerse {
    pub chapter: u8,
    pub verse: u16,
    pub letter: Option<&'static str>,
    pub stanza_line: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct AcrosticChapterIter {
    chapter: u8,
    form: AcrosticForm,
    total_verses: u16,
    cursor: u16,
}

impl AcrosticChapterIter {
    pub const fn for_chapter(chapter: u8) -> Option<Self> {
        let Some(design) = chapter_design(chapter) else {
            return None;
        };
        Some(Self {
            chapter: design.chapter,
            form: design.form,
            total_verses: design.verses,
            cursor: 0,
        })
    }
}

impl Iterator for AcrosticChapterIter {
    type Item = AcrosticVerse;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor >= self.total_verses {
            return None;
        }
        let idx = self.cursor;
        self.cursor += 1;
        let stride = self.form.lines_per_letter() as u16;
        let letter_idx = (idx / stride) as usize;
        let stanza_line = (idx % stride) as u8 + 1;
        let letter = match self.form {
            AcrosticForm::SingleStandard => Some(HEBREW_LETTERS_STANDARD[letter_idx]),
            AcrosticForm::SinglePeBeforeAyin | AcrosticForm::TriplePeBeforeAyin => {
                Some(HEBREW_LETTERS_PE_AYIN[letter_idx])
            }
            AcrosticForm::NonAcrosticPrayer => None,
        };
        Some(AcrosticVerse {
            chapter: self.chapter,
            verse: idx + 1,
            letter,
            stanza_line,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.total_verses.saturating_sub(self.cursor) as usize;
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for AcrosticChapterIter {}

// --- 3. Ch 3:19-33: Wormwood-to-Hope Typestate & Daily Mercy Refresh Iterator ---

#[derive(Debug)]
pub struct InWormwood;
#[derive(Debug)]
pub struct AnchoredInHope;

/// Lamentations 3:19-24 - The theological hinge turning affliction into hope.
#[derive(Debug)]
pub struct LamentSoul<State> {
    pub witness: &'static str,
    pub humbled_in_soul: bool,
    _state: PhantomData<State>,
}

impl LamentSoul<InWormwood> {
    pub const fn remember_affliction(witness: &'static str) -> Self {
        Self {
            witness,
            humbled_in_soul: true,
            _state: PhantomData,
        }
    }
    /// Lamentations 3:21 - "This I recall to my mind, therefore have I hope."
    pub const fn call_to_mind_mercy(self) -> LamentSoul<AnchoredInHope> {
        let Self {
            witness,
            humbled_in_soul,
            ..
        } = self;
        LamentSoul {
            witness,
            humbled_in_soul,
            _state: PhantomData,
        }
    }
}

impl LamentSoul<AnchoredInHope> {
    pub const fn portion(&self) -> &'static str {
        "The LORD is my portion, saith my soul; therefore will I hope in him"
    }
    pub const fn daily_mercy_refresh(&self) -> DailyMercyRefresh {
        DailyMercyRefresh::new()
    }
}

/// Lamentations 3:22-23 - A fresh portion of divine mercy delivered each new morning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MorningMercy {
    pub morning: u64,
    pub consumed: bool,
    pub compassions_failed: bool,
    pub renewed_this_morning: bool,
    pub faithfulness: &'static str,
}

/// Lamentations 3:22-23 - Daily mercy refresh iterator ("They are new every morning").
#[derive(Debug, Clone, Copy, Default)]
pub struct DailyMercyRefresh {
    day: u64,
}

impl DailyMercyRefresh {
    pub const fn new() -> Self {
        Self { day: 0 }
    }
    pub const fn mercy_for_morning(morning: u64) -> Option<MorningMercy> {
        if morning == 0 {
            return None;
        }
        Some(MorningMercy {
            morning,
            consumed: false,
            compassions_failed: false,
            renewed_this_morning: true,
            faithfulness: "Great is thy faithfulness",
        })
    }
}

impl Iterator for DailyMercyRefresh {
    type Item = MorningMercy;

    fn next(&mut self) -> Option<Self::Item> {
        self.day = self.day.checked_add(1)?;
        Self::mercy_for_morning(self.day)
    }
}

/// Lamentations 3:31-33 - The Lord does not cast off forever nor afflict willingly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompassionInvariant {
    pub casts_off_forever: bool,
    pub afflicts_willingly: bool,
    pub abundant_mercies_prevail: bool,
}

pub const fn divine_compassion_invariant() -> CompassionInvariant {
    CompassionInvariant {
        casts_off_forever: false,
        afflicts_willingly: false,
        abundant_mercies_prevail: true,
    }
}

// --- 4. Ch 4-5: Dimmed Gold & Eternal Throne Prayer ---

/// Lamentations 4:1, 22 & 5:19-21 - From dimmed sanctuary gold to the eternal throne plea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestorationPrayer {
    pub zion_punishment_accomplished: bool,
    pub throne_endures_forever: bool,
    pub acrostic_broken_by_grief: bool,
    pub plea: &'static str,
    pub reference: &'static str,
}

pub const fn lift_chapter_five_prayer() -> RestorationPrayer {
    RestorationPrayer {
        zion_punishment_accomplished: true,
        throne_endures_forever: true,
        acrostic_broken_by_grief: true,
        plea: "Turn thou us unto thee, O LORD, and we shall be turned; renew our days as of old",
        reference: "Lamentations 5:19-21",
    }
}

const _: () = {
    if CHAPTER_DESIGNS.len() != CHAPTERS as usize
        || TRIPLE_ACROSTIC_VERSES != 66
        || total_book_verses() != TOTAL_VERSES
        || TOTAL_VERSES != 154
    {
        panic!("Lamentations verse architecture must be 22 + 22 + 66 + 22 + 22 = 154");
    }
    if CHAPTER_DESIGNS[0].verses != 22
        || CHAPTER_DESIGNS[1].verses != 22
        || CHAPTER_DESIGNS[2].verses != 66
        || CHAPTER_DESIGNS[3].verses != 22
        || CHAPTER_DESIGNS[4].verses != 22
    {
        panic!("Chapter verse counts must be 22, 22, 66, 22, 22");
    }
};

pub fn execute() -> BookWitness {
    let structure_ok = total_book_verses() == 154
        && QINAH_METER == (3, 2)
        && chapter_design(1).is_some_and(|c| c.verses == 22 && c.form.is_acrostic())
        && chapter_design(2).is_some_and(|c| c.verses == 22 && c.form.is_acrostic())
        && chapter_design(3).is_some_and(|c| c.verses == 66 && c.form.lines_per_letter() == 3)
        && chapter_design(4).is_some_and(|c| c.verses == 22 && c.form.is_acrostic())
        && chapter_design(5).is_some_and(|c| c.verses == 22 && !c.form.is_acrostic())
        && chapter_design(6).is_none();

    let ch1: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(1).expect("ch 1").collect();
    let ch3: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(3).expect("ch 3").collect();
    let ch5: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(5).expect("ch 5").collect();
    let acrostic_ok = ch1.len() == 22
        && ch1[15].letter == Some("Ayin")
        && ch1[16].letter == Some("Pe")
        && ch3.len() == 66
        && ch3[21..24].iter().all(|v| v.letter == Some("Cheth"))
        && ch5.len() == 22
        && ch5.iter().all(|v| v.letter.is_none());

    let anchored = LamentSoul::remember_affliction("Weeping Watchman").call_to_mind_mercy();
    let week: Vec<MorningMercy> = anchored.daily_mercy_refresh().take(7).collect();
    let comp = divine_compassion_invariant();
    let prayer = lift_chapter_five_prayer();
    let mercy_ok = anchored.portion().contains("portion")
        && week.len() == 7
        && week[0].morning == 1
        && week[6].morning == 7
        && week.iter().all(|m| {
            !m.consumed
                && !m.compassions_failed
                && m.renewed_this_morning
                && m.faithfulness == "Great is thy faithfulness"
        })
        && !comp.casts_off_forever
        && !comp.afflicts_willingly
        && comp.abundant_mercies_prevail
        && prayer.zion_punishment_accomplished
        && prayer.throne_endures_forever
        && prayer.acrostic_broken_by_grief;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        structure_ok && acrostic_ok && mercy_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn lamentations_exact_five_chapter_acrostic_structure() {
        let witness = execute();
        amen!(witness.passed);
        amen!((witness.id, witness.chapters_modeled), (BOOK_ID, CHAPTERS));
        amen!(total_book_verses(), 154);
        amen!(AcrosticChapterIter::for_chapter(0).is_none());
        amen!(AcrosticChapterIter::for_chapter(6).is_none());

        let counts: Vec<usize> = (1..=5)
            .map(|ch| {
                AcrosticChapterIter::for_chapter(ch)
                    .expect("valid chapter")
                    .len()
            })
            .collect();
        amen!(counts, [22, 22, 66, 22, 22]);

        let ch1: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(1).expect("ch 1").collect();
        let ch2: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(2).expect("ch 2").collect();
        amen!((ch1[15].letter, ch1[16].letter), (Some("Ayin"), Some("Pe")));
        amen!((ch2[15].letter, ch2[16].letter), (Some("Pe"), Some("Ayin")));

        let ch3: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(3).expect("ch 3").collect();
        amen!(
            (ch3[0].letter, ch3[65].letter, ch3[65].stanza_line),
            (Some("Aleph"), Some("Tav"), 3)
        );
        for (offset, v) in ch3[21..24].iter().enumerate() {
            amen!(
                (v.verse, v.letter, v.stanza_line),
                (22 + offset as u16, Some("Cheth"), (offset + 1) as u8)
            );
        }

        let ch5: Vec<AcrosticVerse> = AcrosticChapterIter::for_chapter(5).expect("ch 5").collect();
        amen!(ch5.len() == 22 && ch5.iter().all(|v| v.letter.is_none()));
    }

    #[test]
    fn lamentations_daily_mercy_refresh_and_restoration_prayer() {
        amen!(DailyMercyRefresh::mercy_for_morning(0), None);
        let day_thousand = DailyMercyRefresh::mercy_for_morning(1_000).expect("day 1000");
        amen!(day_thousand.renewed_this_morning && !day_thousand.compassions_failed);

        let soul = LamentSoul::remember_affliction("Jeremiah").call_to_mind_mercy();
        amen!(soul.humbled_in_soul);
        let mornings: Vec<MorningMercy> = soul.daily_mercy_refresh().take(365).collect();
        amen!(
            (mornings.len(), mornings[0].morning, mornings[364].morning),
            (365, 1, 365)
        );
        amen!(
            mornings
                .iter()
                .all(|m| m.renewed_this_morning && !m.consumed)
        );

        let mut at_horizon = DailyMercyRefresh { day: u64::MAX };
        amen!(at_horizon.next(), None);

        let prayer = lift_chapter_five_prayer();
        amen!(prayer.throne_endures_forever && prayer.plea.contains("renew our days as of old"));
    }
}
