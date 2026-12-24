//! # Book 80: 1 Enoch (108 Chapters)
//!
//! Monumental five-book Ethiopian canonical apocalypse:
//! - **Book 1 — Book of Watchers (Ch. 1–36)**: Enoch's Jude 1:14 prophecy, the 200 Watchers
//!   on Mount Hermon, the four Archangels binding Azazel, and cosmic journeys to the Tree of Life.
//! - **Book 2 — Book of Parables (Ch. 37–71)**: The pre-existent [`SonOfMan`] on the Throne of
//!   Glory, culminating in [`walk_with_god_and_be_taken`] (`ManuallyDrop<Human>`) proving Enoch
//!   was translated without ever triggering mortal `Drop`.
//! - **Book 3 — Astronomical Book (Ch. 72–82)**: Archangel Uriel's exact **364-day solar
//!   calendar** (`52` exact weeks, `4` quarters of `30 + 30 + 31 = 91` days).
//! - **Book 4 — Book of Dream Visions (Ch. 83–90)**: Flood vision and the **Animal Apocalypse**
//!   from the first White Bull (Adam) to the Messianic White Bull with great horns.
//! - **Book 5 — Epistle of Enoch (Ch. 91–108)**: The **Ten-Week Apocalypse of Weeks**, Noah's
//!   radiant birth, and endless light for the spirits of the righteous.

use core::mem::ManuallyDrop;
use core::ops::RangeInclusive;

use bible_core::{BookWitness, Human};

pub const BOOK_ID: u8 = 80;
pub const NAME: &str = "1 Enoch";
pub const CHAPTERS: u16 = 108;
pub const PATTERN: &str = "5-Book 108-ch architecture / ManuallyDrop<Human> translation / 364-day 52-week solar calendar / Animal & Weeks apocalypses";

/// 1 Enoch 1:9 (quoted in Jude 1:14–15) — Prophecy of Enoch, seventh from Adam.
pub const ENOCH_1_9_PROPHECY: &str =
    "Behold, He cometh with ten thousands of His holy ones to execute judgment upon all";
/// 1 Enoch 6:6 — Two hundred Watchers who descended upon the summit of Mount Hermon.
pub const MOUNT_HERMON_WATCHERS: u16 = 200;

/// 1 Enoch 72:32, 74:10–12 — Exact 364-day solar year = 52 exact weeks of 7 days.
pub const SOLAR_YEAR_DAYS: u16 = 364;
pub const WEEKS_PER_YEAR: u16 = 52;
pub const DAYS_PER_WEEK: u16 = 7;
pub const LUNAR_YEAR_DAYS: u16 = 354;
pub const ANNUAL_LUNAR_DRIFT_DAYS: u16 = SOLAR_YEAR_DAYS - LUNAR_YEAR_DAYS;
pub const SOLAR_PORTALS_PER_HORIZON: u8 = 6;
/// 1 Enoch 72 & 82 — Twelve months arranged in four identical 91-day quarters (30 + 30 + 31).
pub const SOLAR_MONTH_DAYS: [u16; 12] = [30, 30, 31, 30, 30, 31, 30, 30, 31, 30, 30, 31];

const _: () = {
    assert!(SOLAR_YEAR_DAYS == WEEKS_PER_YEAR * DAYS_PER_WEEK);
    assert!(ANNUAL_LUNAR_DRIFT_DAYS == 10);
    assert!(36 + 35 + 11 + 8 + 18 == CHAPTERS);
};

// --- Complete 5-Book Architecture (36 + 35 + 11 + 8 + 18 == 108 Chapters) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnochBook {
    BookOfWatchers,
    BookOfParables,
    AstronomicalBook,
    BookOfDreamVisions,
    EpistleOfEnoch,
}

impl EnochBook {
    pub const ALL: [Self; 5] = [
        Self::BookOfWatchers,
        Self::BookOfParables,
        Self::AstronomicalBook,
        Self::BookOfDreamVisions,
        Self::EpistleOfEnoch,
    ];

    pub const fn start_chapter(self) -> u16 {
        match self {
            Self::BookOfWatchers => 1,
            Self::BookOfParables => 37,
            Self::AstronomicalBook => 72,
            Self::BookOfDreamVisions => 83,
            Self::EpistleOfEnoch => 91,
        }
    }

    pub const fn end_chapter(self) -> u16 {
        match self {
            Self::BookOfWatchers => 36,
            Self::BookOfParables => 71,
            Self::AstronomicalBook => 82,
            Self::BookOfDreamVisions => 90,
            Self::EpistleOfEnoch => 108,
        }
    }

    pub const fn chapter_range(self) -> RangeInclusive<u16> {
        self.start_chapter()..=self.end_chapter()
    }

    pub const fn chapter_count(self) -> u16 {
        self.end_chapter() - self.start_chapter() + 1
    }

    pub const fn from_chapter(chapter: u16) -> Option<Self> {
        match chapter {
            1..=36 => Some(Self::BookOfWatchers),
            37..=71 => Some(Self::BookOfParables),
            72..=82 => Some(Self::AstronomicalBook),
            83..=90 => Some(Self::BookOfDreamVisions),
            91..=108 => Some(Self::EpistleOfEnoch),
            _ => None,
        }
    }
}

pub fn total_enoch_chapters() -> u16 {
    EnochBook::ALL.iter().map(|b| b.chapter_count()).sum()
}

// --- Book 1 (Ch. 1–36): Book of Watchers & The Four Archangels ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archangel {
    Michael,
    Uriel,
    Raphael,
    Gabriel,
}

impl Archangel {
    pub const ALL: [Self; 4] = [Self::Michael, Self::Uriel, Self::Raphael, Self::Gabriel];

    /// 1 Enoch 9–10, 20, 72 — Each archangel's specific judicial or cosmic office.
    pub const fn commission(self) -> &'static str {
        match self {
            Self::Michael => "Bind Semjaza and watch over the best part of humanity",
            Self::Uriel => "Warn Noah of the Flood and govern the heavenly luminaries",
            Self::Raphael => "Bind Azazel hand and foot in Dudael and heal the earth",
            Self::Gabriel => "Execute judgment against the corrupt Nephilim",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatcherDescent {
    pub mountain: &'static str,
    pub leader: &'static str,
    pub chief_corruptor: &'static str,
    pub watcher_count: u16,
    pub bound_until_judgment: bool,
}

impl WatcherDescent {
    pub const AT_MOUNT_HERMON: Self = Self {
        mountain: "Mount Hermon",
        leader: "Semjaza",
        chief_corruptor: "Azazel",
        watcher_count: MOUNT_HERMON_WATCHERS,
        bound_until_judgment: true,
    };
}

// --- Book 2 (Ch. 37–71): Book of Parables, The Son of Man, & Enoch's Translation ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessianicTitle {
    SonOfMan,
    ChosenOne,
    RighteousOne,
    AnointedOne,
}

/// 1 Enoch 46–48, 62 — The pre-existent Son of Man named before sun and stars were made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SonOfMan {
    pub titles: [MessianicTitle; 4],
    pub named_before_sun_and_stars: bool,
    pub seated_on_throne_of_glory: bool,
    pub light_of_the_gentiles: bool,
}

impl SonOfMan {
    pub const REVEALED_IN_PARABLES: Self = Self {
        titles: [
            MessianicTitle::SonOfMan,
            MessianicTitle::ChosenOne,
            MessianicTitle::RighteousOne,
            MessianicTitle::AnointedOne,
        ],
        named_before_sun_and_stars: true,
        seated_on_throne_of_glory: true,
        light_of_the_gentiles: true,
    };
}

/// 1 Enoch 70–71 (Genesis 5:24, Hebrews 11:5) — Enoch walked with God and was translated
/// without ever seeing mortal death.
///
/// Marks `enoch.mortal = true` to prove that even as a mortal son of Adam, wrapping him in
/// [`ManuallyDrop`] prevents `Human::drop` from ever firing, keeping
/// [`bible_core::dust_returned_count`] strictly unchanged when the wrapper is dropped.
pub fn walk_with_god_and_be_taken(mut enoch: Human) -> ManuallyDrop<Human> {
    enoch.mortal = true;
    ManuallyDrop::new(enoch)
}

// --- Book 3 (Ch. 72–82): Astronomical Book — Exact 364-Day Solar Calendar ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonalSignDay {
    SpringEquinox,
    SummerSolstice,
    AutumnEquinox,
    WinterSolstice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolarCalendarDate {
    pub month: u8,
    pub day: u8,
    pub day_of_year: u16,
    pub week_of_year: u16,
    pub weekday: u8,
    pub sign_day: Option<SeasonalSignDay>,
}

/// 1 Enoch 72–82 — Converts a 1-indexed `(month, day)` in the 364-day Enochic solar calendar.
pub fn resolve_solar_date(month: u8, day: u8) -> Option<SolarCalendarDate> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let month_len = SOLAR_MONTH_DAYS[(month - 1) as usize];
    if day == 0 || u16::from(day) > month_len {
        return None;
    }
    let prior_days: u16 = SOLAR_MONTH_DAYS[..(month - 1) as usize].iter().sum();
    let day_of_year = prior_days + u16::from(day);
    let week_of_year = (day_of_year - 1) / DAYS_PER_WEEK + 1;
    let weekday = ((day_of_year - 1) % DAYS_PER_WEEK + 1) as u8;
    let sign_day = match (month, day) {
        (3, 31) => Some(SeasonalSignDay::SpringEquinox),
        (6, 31) => Some(SeasonalSignDay::SummerSolstice),
        (9, 31) => Some(SeasonalSignDay::AutumnEquinox),
        (12, 31) => Some(SeasonalSignDay::WinterSolstice),
        _ => None,
    };
    Some(SolarCalendarDate {
        month,
        day,
        day_of_year,
        week_of_year,
        weekday,
        sign_day,
    })
}

pub fn solar_year_total_days() -> u16 {
    SOLAR_MONTH_DAYS.iter().sum()
}

/// 1 Enoch 74:10–16 — Over 3 years, the 354-day lunar calendar falls 30 days behind the solar year.
pub const fn lunar_drift_over_years(years: u16) -> u16 {
    years * ANNUAL_LUNAR_DRIFT_DAYS
}

// --- Book 4 (Ch. 83–90): Dream Visions & Animal Apocalypse ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimalSymbol {
    WhiteBullAdam,
    BlackBullCain,
    NoahArkBuilder,
    FlockOfSheepIsrael,
    SeventyShepherdsOfExile,
    GreatHornedRam,
    MessianicWhiteBull,
}

impl AnimalSymbol {
    pub const ARC: [Self; 7] = [
        Self::WhiteBullAdam,
        Self::BlackBullCain,
        Self::NoahArkBuilder,
        Self::FlockOfSheepIsrael,
        Self::SeventyShepherdsOfExile,
        Self::GreatHornedRam,
        Self::MessianicWhiteBull,
    ];

    pub const fn symbolizes(self) -> &'static str {
        match self {
            Self::WhiteBullAdam => "Adam and the righteous pre-flood patriarchs (1 En 85:3)",
            Self::BlackBullCain => "Cain slaying the red bull Abel (1 En 85:3-4)",
            Self::NoahArkBuilder => "White bull becoming a man to build the ark (1 En 89:1)",
            Self::FlockOfSheepIsrael => {
                "Twelve tribes of Israel delivered through the sea (1 En 89:12)"
            }
            Self::SeventyShepherdsOfExile => {
                "Seventy appointed periods of exile judgment (1 En 89:59)"
            }
            Self::GreatHornedRam => "Faithful deliverer resisting predatory birds (1 En 90:9)",
            Self::MessianicWhiteBull => {
                "All nations transformed into white bulls in New House (1 En 90:37-38)"
            }
        }
    }
}

// --- Book 5 (Ch. 91–108): Epistle of Enoch & Ten-Week Apocalypse of Weeks ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApocalypseWeek {
    pub week: u8,
    pub milestone: &'static str,
}

/// 1 Enoch 93:1–10, 91:11–17 — The Ten Weeks of redemptive history culminating in New Heaven.
pub const APOCALYPSE_OF_WEEKS: [ApocalypseWeek; 10] = [
    ApocalypseWeek {
        week: 1,
        milestone: "Enoch born seventh from Adam in righteousness",
    },
    ApocalypseWeek {
        week: 2,
        milestone: "Great wickedness arises and the Flood saves Noah",
    },
    ApocalypseWeek {
        week: 3,
        milestone: "Abraham chosen as the plant of righteous judgment",
    },
    ApocalypseWeek {
        week: 4,
        milestone: "Law and covenant given at Sinai for all generations",
    },
    ApocalypseWeek {
        week: 5,
        milestone: "House of glory and dominion built forever",
    },
    ApocalypseWeek {
        week: 6,
        milestone: "Blindness of heart, Elijah ascends, Temple burned",
    },
    ApocalypseWeek {
        week: 7,
        milestone: "Apostate generation; chosen righteous gain sevenfold wisdom",
    },
    ApocalypseWeek {
        week: 8,
        milestone: "Week of righteousness; sword given and eternal House built",
    },
    ApocalypseWeek {
        week: 9,
        milestone: "Righteous judgment revealed to the whole world",
    },
    ApocalypseWeek {
        week: 10,
        milestone: "Great eternal judgment and new heaven with endless weeks",
    },
];

pub fn execute() -> BookWitness {
    let books_ok = EnochBook::ALL.len() == 5
        && total_enoch_chapters() == CHAPTERS
        && EnochBook::from_chapter(1) == Some(EnochBook::BookOfWatchers)
        && EnochBook::from_chapter(37) == Some(EnochBook::BookOfParables)
        && EnochBook::from_chapter(72) == Some(EnochBook::AstronomicalBook)
        && EnochBook::from_chapter(83) == Some(EnochBook::BookOfDreamVisions)
        && EnochBook::from_chapter(108) == Some(EnochBook::EpistleOfEnoch)
        && EnochBook::from_chapter(109).is_none();

    let watchers_ok = Archangel::ALL.len() == 4
        && WatcherDescent::AT_MOUNT_HERMON.watcher_count == 200
        && WatcherDescent::AT_MOUNT_HERMON.bound_until_judgment
        && ENOCH_1_9_PROPHECY.contains("ten thousands");

    let son_of_man = SonOfMan::REVEALED_IN_PARABLES;
    let parables_ok = son_of_man.titles.len() == 4
        && son_of_man.named_before_sun_and_stars
        && son_of_man.seated_on_throne_of_glory
        && son_of_man.light_of_the_gentiles;

    let enoch_state_ok = {
        let taken = walk_with_god_and_be_taken(Human::from_dust("Enoch"));
        taken.name == "Enoch" && taken.mortal
    };
    let translation_ok = enoch_state_ok
        && core::mem::needs_drop::<Human>()
        && !core::mem::needs_drop::<ManuallyDrop<Human>>();

    let calendar_ok = solar_year_total_days() == 364
        && solar_year_total_days().is_multiple_of(DAYS_PER_WEEK)
        && solar_year_total_days() / DAYS_PER_WEEK == WEEKS_PER_YEAR
        && SOLAR_PORTALS_PER_HORIZON == 6
        && lunar_drift_over_years(3) == 30
        && resolve_solar_date(12, 31).is_some_and(|d| {
            d.day_of_year == 364
                && d.week_of_year == 52
                && d.weekday == 7
                && d.sign_day == Some(SeasonalSignDay::WinterSolstice)
        });

    let visions_and_weeks_ok = AnimalSymbol::ARC.len() == 7
        && APOCALYPSE_OF_WEEKS.len() == 10
        && APOCALYPSE_OF_WEEKS
            .iter()
            .enumerate()
            .all(|(i, w)| w.week as usize == i + 1);

    let passed = books_ok
        && watchers_ok
        && parables_ok
        && translation_ok
        && calendar_ok
        && visions_and_weeks_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::{amen, dust_returned_count};

    #[test]
    fn enoch_five_books_sum_to_108_and_translation_skips_drop() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        amen!(EnochBook::BookOfWatchers.chapter_range(), 1..=36);
        amen!(EnochBook::BookOfParables.chapter_range(), 37..=71);
        amen!(EnochBook::AstronomicalBook.chapter_range(), 72..=82);
        amen!(EnochBook::BookOfDreamVisions.chapter_range(), 83..=90);
        amen!(EnochBook::EpistleOfEnoch.chapter_range(), 91..=108);
        amen!(total_enoch_chapters(), 108);
        amen!(EnochBook::from_chapter(0), None);
        amen!(EnochBook::from_chapter(109), None);

        let before = dust_returned_count();
        {
            let taken = walk_with_god_and_be_taken(Human::from_dust("Enoch"));
            amen!(taken.name, "Enoch");
            amen!(taken.mortal);
        }
        amen!(dust_returned_count(), before);
    }

    #[test]
    fn astronomical_364_day_calendar_and_apocalypse_invariants() {
        amen!(solar_year_total_days(), 364);
        amen!(solar_year_total_days() / DAYS_PER_WEEK, 52);

        let new_year = resolve_solar_date(1, 1).expect("first day of solar year");
        amen!(new_year.day_of_year, 1);
        amen!(new_year.week_of_year, 1);
        amen!(new_year.weekday, 1);
        amen!(new_year.sign_day, None);

        let spring = resolve_solar_date(3, 31).expect("spring equinox sign day");
        amen!(spring.day_of_year, 91);
        amen!(spring.week_of_year, 13);
        amen!(spring.weekday, 7);
        amen!(spring.sign_day, Some(SeasonalSignDay::SpringEquinox));

        amen!(resolve_solar_date(1, 31), None);
        amen!(resolve_solar_date(0, 1), None);
        amen!(resolve_solar_date(13, 1), None);
        amen!(lunar_drift_over_years(3), 30);
        amen!(Archangel::Raphael.commission().contains("Azazel"));
        amen!(
            AnimalSymbol::MessianicWhiteBull
                .symbolizes()
                .contains("New House")
        );
        amen!(APOCALYPSE_OF_WEEKS[9].week, 10);
    }
}
