//! # Book 81: Jubilees (50 Chapters)
//!
//! Ethiopian canonical "Little Genesis" (*Leptogenesis*) dictated to Moses on Mount Sinai by
//! the Angel of the Presence from the eternal [`HeavenlyTablet`]s:
//! - **Exact Jubilee Epoch Calendar**: `1 Jubilee = 7 Weeks of Years = 49 Years`, converting any
//!   1-indexed *Anno Mundi* year via [`to_jubilee_date`] (Year `50` = Jubilee `2`, Week `1`,
//!   Year `1`; Sinai at Year `2,410`; Entry into Canaan at the 50th Jubilee = Year `2,450`).
//! - **Exact 364-Day Solar Year**: `4` identical quarters of `91` days (`30 + 30 + 31`) =
//!   `52` exact Sabbaths with four Days of Remembrance (`1/1`, `4/1`, `7/1`, `10/1`).
//! - **Heavenly Tablets**: Eternal ordinances inscribed before Sinai — **Sabbath**,
//!   **Circumcision**, and **Feast of Weeks** — rooted in Creation itself.
//! - **Redemptive Milestones (Ch. 1–50)**: 22 works of Creation, Enoch's heavenly scribehood,
//!   Mastema's nine-tenths binding, Abraham's ten trials, Levi's priesthood, and Passover.

use core::cmp::Ordering;

use bible_core::{AbrahamicPromise, BookWitness, Covenant, RainbowPromise};

pub const BOOK_ID: u8 = 81;
pub const NAME: &str = "Jubilees";
pub const CHAPTERS: u16 = 50;
pub const PATTERN: &str = "49-year JubileeDate epoch calendar (Year 2450 = Jubilee 50) / 364-day 4x91 solar calendar / HeavenlyTablet ordinances";

/// Jubilees 4:18, 50:4 — Exact Jubilee epoch constants (1 Jubilee = 7 weeks = 49 years).
pub const YEARS_PER_WEEK: u32 = 7;
pub const WEEKS_PER_JUBILEE: u32 = 7;
pub const YEARS_PER_JUBILEE: u32 = YEARS_PER_WEEK * WEEKS_PER_JUBILEE;

/// Jubilees 6:30–32 — Exact 364-day solar year = 4 quarters of 91 days = 52 Sabbaths.
pub const SOLAR_YEAR_DAYS: u16 = 364;
pub const QUARTERS_PER_YEAR: u16 = 4;
pub const DAYS_PER_QUARTER: u16 = 91;
pub const SABBATHS_PER_YEAR: u16 = 52;
pub const DAYS_PER_WEEK: u16 = 7;

/// Jubilees 2:23 — Twenty-two works of Creation matching 22 generations from Adam to Jacob.
pub const WORKS_OF_CREATION: u8 = 22;

/// Jubilees 50:4 — Sinai revelation (49 Jubilees + 1 week + 2 years) and 50th Jubilee completion.
pub const SINAI_ANNO_MUNDI: u32 = 2_410;
pub const WILDERNESS_YEARS: u32 = 40;
pub const GREAT_JUBILEE_ANNO_MUNDI: u32 = 50 * YEARS_PER_JUBILEE;

const _: () = {
    assert!(YEARS_PER_JUBILEE == 49);
    assert!(QUARTERS_PER_YEAR * DAYS_PER_QUARTER == SOLAR_YEAR_DAYS);
    assert!(SABBATHS_PER_YEAR * DAYS_PER_WEEK == SOLAR_YEAR_DAYS);
    assert!(SINAI_ANNO_MUNDI + WILDERNESS_YEARS == GREAT_JUBILEE_ANNO_MUNDI);
    assert!(GREAT_JUBILEE_ANNO_MUNDI == 2_450);
};

// --- Exact 49-Year Jubilee Epoch Calendar (`JubileeDate`) ---

/// 1-indexed Jubilee date: `jubilee >= 1`, `week in 1..=7`, `year_in_week in 1..=7`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JubileeDate {
    pub jubilee: u32,
    pub week: u32,
    pub year_in_week: u32,
}

impl JubileeDate {
    /// Inverse mapping returning the exact 1-indexed *Anno Mundi* year.
    pub const fn to_anno_mundi(self) -> u32 {
        self.jubilee.saturating_sub(1) * YEARS_PER_JUBILEE
            + self.week.saturating_sub(1) * YEARS_PER_WEEK
            + self.year_in_week
    }

    pub const fn is_valid(self) -> bool {
        self.jubilee >= 1
            && matches!(self.week, 1..=WEEKS_PER_JUBILEE)
            && matches!(self.year_in_week, 1..=YEARS_PER_WEEK)
    }
}

impl Ord for JubileeDate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_anno_mundi().cmp(&other.to_anno_mundi())
    }
}

impl PartialOrd for JubileeDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Converts a 1-indexed *Anno Mundi* year into its exact [`JubileeDate`].
///
/// Examples:
/// - Year `1` -> Jubilee `1`, Week `1`, Year `1`
/// - Year `50` -> Jubilee `2`, Week `1`, Year `1`
/// - Year `2,410` (Sinai, Jub 50:4) -> Jubilee `50`, Week `2`, Year `2`
/// - Year `2,450` (50th Jubilee completion, Jub 50:4) -> Jubilee `50`, Week `7`, Year `7`
pub const fn to_jubilee_date(year: u32) -> JubileeDate {
    assert!(year >= 1, "Jubilees Anno Mundi years are 1-indexed (>= 1)");
    let zero_based = year - 1;
    let jubilee = zero_based / YEARS_PER_JUBILEE + 1;
    let rem = zero_based % YEARS_PER_JUBILEE;
    let week = rem / YEARS_PER_WEEK + 1;
    let year_in_week = rem % YEARS_PER_WEEK + 1;
    JubileeDate {
        jubilee,
        week,
        year_in_week,
    }
}

/// Fallible counterpart to [`to_jubilee_date`] returning `None` for year `0`.
pub const fn try_to_jubilee_date(year: u32) -> Option<JubileeDate> {
    if year == 0 {
        None
    } else {
        Some(to_jubilee_date(year))
    }
}

// --- Ch. 6: Exact 364-Day Solar Calendar (4 Quarters x 91 Days = 52 Sabbaths) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolarQuarter {
    pub quarter: u8,
    pub month_days: [u16; 3],
    pub day_of_remembrance_month: u8,
}

impl SolarQuarter {
    pub const ALL: [Self; 4] = [
        Self {
            quarter: 1,
            month_days: [30, 30, 31],
            day_of_remembrance_month: 1,
        },
        Self {
            quarter: 2,
            month_days: [30, 30, 31],
            day_of_remembrance_month: 4,
        },
        Self {
            quarter: 3,
            month_days: [30, 30, 31],
            day_of_remembrance_month: 7,
        },
        Self {
            quarter: 4,
            month_days: [30, 30, 31],
            day_of_remembrance_month: 10,
        },
    ];

    pub const fn days(self) -> u16 {
        self.month_days[0] + self.month_days[1] + self.month_days[2]
    }

    pub const fn sabbaths(self) -> u16 {
        self.days() / DAYS_PER_WEEK
    }
}

/// Jubilees 6:36–38 — Rejects lunar calendars (354 days) that disturb sacred seasons by 10 days/yr.
pub const fn verify_solar_calendar_integrity(days_in_year: u16) -> Result<u16, &'static str> {
    if days_in_year != SOLAR_YEAR_DAYS {
        return Err("Jubilees 6:36-38 - Lunar reckoning corrupts Sabbaths and festivals");
    }
    Ok(SABBATHS_PER_YEAR)
}

// --- Heavenly Tablets: Sabbath, Circumcision, & Feast of Weeks From Creation ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeavenlyOrdinance {
    Sabbath,
    Circumcision,
    FeastOfWeeks,
    SolarCalendar364,
    BloodProhibition,
    Passover,
    JubileeRelease,
}

/// Eternal decree inscribed upon the Heavenly Tablets before Mount Sinai (Jub 1:29, 3:10, 6:17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeavenlyTablet {
    pub ordinance: HeavenlyOrdinance,
    pub reference: &'static str,
    pub inscribed_from_creation: bool,
    pub kept_by_angels_in_heaven: bool,
    pub decree: &'static str,
}

pub const HEAVENLY_TABLETS: [HeavenlyTablet; 7] = [
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::Sabbath,
        reference: "Jubilees 2:17-33, 50:6-13",
        inscribed_from_creation: true,
        kept_by_angels_in_heaven: true,
        decree: "Sanctify the seventh day as the angels of the Presence keep it in heaven",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::Circumcision,
        reference: "Jubilees 15:25-34",
        inscribed_from_creation: true,
        kept_by_angels_in_heaven: true,
        decree: "Eternal sign on the eighth day, ordained as the chief angelic orders were created",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::FeastOfWeeks,
        reference: "Jubilees 6:17-22",
        inscribed_from_creation: true,
        kept_by_angels_in_heaven: true,
        decree: "Feast of Oaths and Firstfruits celebrated in heaven from Creation on month 3 day 15",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::SolarCalendar364,
        reference: "Jubilees 6:30-35",
        inscribed_from_creation: true,
        kept_by_angels_in_heaven: true,
        decree: "Command Israel to keep the 364-day year of 52 exact weeks without omission",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::BloodProhibition,
        reference: "Jubilees 6:7-14",
        inscribed_from_creation: false,
        kept_by_angels_in_heaven: false,
        decree: "No flesh shall consume blood, for the life of all flesh is in the blood",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::Passover,
        reference: "Jubilees 49:8",
        inscribed_from_creation: false,
        kept_by_angels_in_heaven: false,
        decree: "Observe the Passover in its appointed season on the fourteenth of the first month",
    },
    HeavenlyTablet {
        ordinance: HeavenlyOrdinance::JubileeRelease,
        reference: "Jubilees 50:1-5",
        inscribed_from_creation: true,
        kept_by_angels_in_heaven: false,
        decree: "Land keeps its Sabbaths and captives go free upon the Jubilee of Jubilees",
    },
];

pub fn lookup_tablet(ordinance: HeavenlyOrdinance) -> Option<&'static HeavenlyTablet> {
    HEAVENLY_TABLETS.iter().find(|t| t.ordinance == ordinance)
}

// --- Ch. 1–50: Redemptive History Milestones, Mastema's Binding, & Abraham's Ten Trials ---

/// Jubilees 10:7–11 — Nine-tenths of evil spirits bound in judgment; one-tenth left under Mastema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MastemaPartition {
    pub total_spirits: u32,
    pub bound_in_place_of_condemnation: u32,
    pub permitted_under_mastema: u32,
}

impl MastemaPartition {
    pub const fn adjudicate(total_spirits: u32) -> Self {
        let permitted = total_spirits / 10;
        let bound = total_spirits - permitted;
        Self {
            total_spirits,
            bound_in_place_of_condemnation: bound,
            permitted_under_mastema: permitted,
        }
    }
}

/// Jubilees 17:17–19:8 — Abraham proved faithful across ten trials (culminating at Moriah).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JubileeMilestone {
    pub event: &'static str,
    pub chapter: u8,
    pub anno_mundi: u32,
}

pub const EPOCH_MILESTONES: [JubileeMilestone; 6] = [
    JubileeMilestone {
        event: "Adam and Eve leave Eden after 7 years",
        chapter: 3,
        anno_mundi: 8,
    },
    JubileeMilestone {
        event: "Noah's Flood and Feast of Weeks covenant",
        chapter: 6,
        anno_mundi: 1_308,
    },
    JubileeMilestone {
        event: "Birth of Abraham in Ur of the Chaldees",
        chapter: 11,
        anno_mundi: 1_876,
    },
    JubileeMilestone {
        event: "Circumcision covenant on the eighth day",
        chapter: 15,
        anno_mundi: 1_975,
    },
    JubileeMilestone {
        event: "Angel of the Presence dictates to Moses on Sinai",
        chapter: 50,
        anno_mundi: SINAI_ANNO_MUNDI,
    },
    JubileeMilestone {
        event: "50th Jubilee completion: Israel crosses into Canaan",
        chapter: 50,
        anno_mundi: GREAT_JUBILEE_ANNO_MUNDI,
    },
];

pub fn execute() -> BookWitness {
    let year_1 = to_jubilee_date(1);
    let year_50 = to_jubilee_date(50);
    let sinai = to_jubilee_date(SINAI_ANNO_MUNDI);
    let great_jubilee = to_jubilee_date(GREAT_JUBILEE_ANNO_MUNDI);

    let calendar_epoch_ok = year_1
        == JubileeDate {
            jubilee: 1,
            week: 1,
            year_in_week: 1,
        }
        && year_50
            == JubileeDate {
                jubilee: 2,
                week: 1,
                year_in_week: 1,
            }
        && sinai
            == JubileeDate {
                jubilee: 50,
                week: 2,
                year_in_week: 2,
            }
        && great_jubilee
            == JubileeDate {
                jubilee: 50,
                week: 7,
                year_in_week: 7,
            }
        && year_50.to_anno_mundi() == 50
        && great_jubilee.to_anno_mundi() == 2_450
        && try_to_jubilee_date(0).is_none()
        && year_1 < year_50
        && sinai < great_jubilee;

    let quarter_days: u16 = SolarQuarter::ALL.iter().map(|q| q.days()).sum();
    let quarter_sabbaths: u16 = SolarQuarter::ALL.iter().map(|q| q.sabbaths()).sum();
    let solar_ok = quarter_days == SOLAR_YEAR_DAYS
        && quarter_sabbaths == SABBATHS_PER_YEAR
        && SolarQuarter::ALL
            .iter()
            .all(|q| q.days() == 91 && q.sabbaths() == 13)
        && verify_solar_calendar_integrity(364) == Ok(52)
        && verify_solar_calendar_integrity(354).is_err();

    let creation_ordinances = [
        HeavenlyOrdinance::Sabbath,
        HeavenlyOrdinance::Circumcision,
        HeavenlyOrdinance::FeastOfWeeks,
    ];
    let tablets_ok = HEAVENLY_TABLETS.len() == 7
        && creation_ordinances.iter().all(|&ord| {
            lookup_tablet(ord)
                .is_some_and(|t| t.inscribed_from_creation && t.kept_by_angels_in_heaven)
        });

    let mastema = MastemaPartition::adjudicate(1_000);
    let rainbow = Covenant::<RainbowPromise>::establish("Jubilees 6:15-17", "Bow in the cloud");
    let abrahamic =
        Covenant::<AbrahamicPromise>::establish("Jubilees 15:25-28", "Eighth-day circumcision");
    let chronology_ok = EPOCH_MILESTONES
        .windows(2)
        .all(|w| to_jubilee_date(w[0].anno_mundi) < to_jubilee_date(w[1].anno_mundi))
        && EPOCH_MILESTONES
            .iter()
            .all(|m| to_jubilee_date(m.anno_mundi).is_valid())
        && mastema.bound_in_place_of_condemnation == 900
        && mastema.permitted_under_mastema == 100
        && WORKS_OF_CREATION == 22
        && rainbow.reference.contains("6:15")
        && abrahamic.sign.contains("circumcision");

    let passed = calendar_epoch_ok && solar_ok && tablets_ok && chronology_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn jubilees_witness_and_exact_epoch_calendar() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        amen!(try_to_jubilee_date(0), None);
        amen!(
            to_jubilee_date(49),
            JubileeDate {
                jubilee: 1,
                week: 7,
                year_in_week: 7
            }
        );
        amen!(
            to_jubilee_date(50),
            JubileeDate {
                jubilee: 2,
                week: 1,
                year_in_week: 1
            }
        );
        amen!(
            to_jubilee_date(2_450),
            JubileeDate {
                jubilee: 50,
                week: 7,
                year_in_week: 7
            }
        );

        for year in [
            1,
            7,
            8,
            49,
            50,
            98,
            99,
            SINAI_ANNO_MUNDI,
            GREAT_JUBILEE_ANNO_MUNDI,
        ] {
            let jd = to_jubilee_date(year);
            amen!(jd.is_valid());
            amen!(jd.to_anno_mundi(), year);
        }
    }

    #[test]
    fn solar_364_calendar_heavenly_tablets_and_mastema_partition() {
        amen!(verify_solar_calendar_integrity(364), Ok(52));
        amen!(verify_solar_calendar_integrity(354).is_err());
        amen!(verify_solar_calendar_integrity(365).is_err());

        for quarter in SolarQuarter::ALL {
            amen!(quarter.days(), 91);
            amen!(quarter.sabbaths(), 13);
        }

        for ord in [
            HeavenlyOrdinance::Sabbath,
            HeavenlyOrdinance::Circumcision,
            HeavenlyOrdinance::FeastOfWeeks,
        ] {
            let tablet = lookup_tablet(ord).expect("ordinance on Heavenly Tablets");
            amen!(tablet.inscribed_from_creation);
            amen!(tablet.kept_by_angels_in_heaven);
        }

        let partition = MastemaPartition::adjudicate(500);
        amen!(partition.bound_in_place_of_condemnation, 450);
        amen!(partition.permitted_under_mastema, 50);
        amen!(
            partition.bound_in_place_of_condemnation + partition.permitted_under_mastema,
            partition.total_spirits
        );
    }
}
