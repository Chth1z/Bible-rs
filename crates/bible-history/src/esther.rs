//! # Book 17: Esther (10 Chapters)
//!
//! Hidden Providence verified at compile time (`ESTHER_NARRATIVE` contains zero
//! explicit occurrences of "God" or "LORD", yet orchestrates every timing hinge);
//! Mordecai's charge ("for such a time as this") and Esther's 3-day fast typestate
//! (Ch 4); the King's sleepless night reading the chronicles and Haman's 50-cubit
//! gallows poetic reversal (Ch 5-7); irrevocable Persian signet-ring decrees,
//! Mordecai's counter-decree across 127 provinces, and the institution of Purim
//! on 14-15 Adar (Ch 8-10).

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 17;
pub const NAME: &str = "Esther";
pub const CHAPTERS: u16 = 10;
pub const PATTERN: &str = "Hidden providence compile-time scanner / 3-day fast typestate / Haman 50-cubit gallows reversal / irrevocable Persian decree / Purim";

pub const PERSIAN_PROVINCES: u8 = 127;
pub const GALLOWS_HEIGHT_CUBITS: u16 = 50;

/// Esther 4:14 - Mordecai's sober charge to Queen Esther.
pub const MORDECAI_CHARGE: &str =
    "Who knoweth whether thou art come to the kingdom for such a time as this?";

/// Esther 4:16 - Esther's courageous resolve before approaching the throne unbidden.
pub const ESTHER_RESOLVE: &str = "And so will I go in unto the king, which is not according to the law: and if I perish, I perish.";

/// Complete narrative summary of Esther 1-10 obeying the Hidden Providence invariant:
/// zero explicit occurrences of "God" or "LORD", matching the canonical book itself.
pub const ESTHER_NARRATIVE: &str = "In Shushan the palace, King Ahasuerus reigned over 127 provinces from India unto Ethiopia. After Queen Vashti was deposed, Hadassah, also called Esther, was brought to the crown while concealing her lineage. Her cousin Mordecai sat at the king's gate, uncovered the plot of Bigthan and Teresh, and saw his deed written in the book of the chronicles. When Haman the Agagite was promoted, Mordecai refused to bow, and Haman cast Pur, the lot, sealing a decree to destroy all Jews on the thirteenth day of Adar. Mordecai charged Esther that deliverance would arise from another place and asked whether she had come to the kingdom for such a time as this. Esther called a three-day fast and entered the inner court unbidden, saying: if I perish, I perish. The king extended the golden scepter and attended her banquet. That very night the king could not sleep, commanded the chronicles to be read, learned Mordecai had gone unrewarded, and ordered Haman to parade Mordecai in royal apparel. At the second banquet Esther exposed Haman, and Haman was hanged upon the fifty-cubit gallows he had erected for Mordecai. Because a decree sealed with the king's ring may never be reversed, a counter-decree empowered the Jews to defend themselves, turning sorrow into gladness and instituting the feast of Purim on the fourteenth and fifteenth days of Adar.";

// --- Compile-Time Hidden Providence Invariant Scanner ---

/// Case-insensitive ASCII substring search usable in `const` contexts.
pub const fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    if n.len() > h.len() {
        return false;
    }
    let limit = h.len() - n.len();
    let mut i = 0;
    while i <= limit {
        let mut j = 0;
        let mut matched = true;
        while j < n.len() {
            if !h[i + j].eq_ignore_ascii_case(&n[j]) {
                matched = false;
                break;
            }
            j += 1;
        }
        if matched {
            return true;
        }
        i += 1;
    }
    false
}

/// Returns `true` iff `text` contains ZERO occurrences of "God" or "LORD" (case-insensitive).
pub const fn hidden_providence_invariant(text: &str) -> bool {
    !contains_ascii_case_insensitive(text, "god") && !contains_ascii_case_insensitive(text, "lord")
}

// Compile-time enforcement: build fails immediately if "God" or "LORD" enters ESTHER_NARRATIVE.
const _: () = {
    if !hidden_providence_invariant(ESTHER_NARRATIVE) {
        panic!("Hidden providence invariant violated in ESTHER_NARRATIVE");
    }
};

/// Six interlocking timing "coincidences" governed by an unseen hand across Esther 1-7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvidenceHinge {
    pub chapter: u8,
    pub event: &'static str,
    pub humanly_unplanned: bool,
}

impl ProvidenceHinge {
    const fn hinge(chapter: u8, event: &'static str) -> Self {
        Self {
            chapter,
            event,
            humanly_unplanned: true,
        }
    }
}

pub const PROVIDENCE_CHAIN: [ProvidenceHinge; 6] = [
    ProvidenceHinge::hinge(2, "Esther wins royal favor before Haman is even promoted"),
    ProvidenceHinge::hinge(
        2,
        "Mordecai overhears Bigthan and Teresh; deed enters chronicles",
    ),
    ProvidenceHinge::hinge(
        3,
        "Pur lot cast in Nisan lands eleven months ahead on 13 Adar",
    ),
    ProvidenceHinge::hinge(
        5,
        "Esther delays her petition until a second banquet next day",
    ),
    ProvidenceHinge::hinge(
        6,
        "King's sleepless night opens chronicles to Mordecai's entry",
    ),
    ProvidenceHinge::hinge(
        6,
        "Haman steps into court the exact instant king asks to honor Mordecai",
    ),
];

// --- Ch 4-5: Three-Day Fast Typestate & Golden Scepter ---

#[derive(Debug)]
pub struct Unfasted;
#[derive(Debug)]
pub struct FastedThreeDays;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenScepter {
    Withheld,
    Extended,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EstherPetition<State> {
    pub queen: &'static str,
    pub resolve: &'static str,
    _state: PhantomData<State>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoyalAudience {
    pub queen: &'static str,
    pub spared_and_heard: bool,
    pub banquets_scheduled: u8,
}

impl EstherPetition<Unfasted> {
    pub const fn receive_mordecai_charge() -> Self {
        Self {
            queen: "Esther",
            resolve: ESTHER_RESOLVE,
            _state: PhantomData,
        }
    }

    /// Esther 4:16 - Three days and nights of fasting across Shushan before entering unbidden.
    pub const fn keep_shushan_fast(
        self,
        days_fasted: u8,
    ) -> Result<EstherPetition<FastedThreeDays>, &'static str> {
        if days_fasted < 3 {
            return Err("Esther 4:16 - Fast three days, night or day, before approaching the king");
        }
        Ok(EstherPetition {
            queen: self.queen,
            resolve: self.resolve,
            _state: PhantomData,
        })
    }
}

impl EstherPetition<FastedThreeDays> {
    /// Esther 5:1-8 - Entering the inner court; only the extended golden scepter spares her life.
    pub const fn enter_inner_court(
        self,
        scepter: GoldenScepter,
    ) -> Result<RoyalAudience, &'static str> {
        match scepter {
            GoldenScepter::Extended => Ok(RoyalAudience {
                queen: self.queen,
                spared_and_heard: true,
                banquets_scheduled: 2,
            }),
            GoldenScepter::Withheld => Err(
                "Esther 4:11 - One law of the inner court: death unless the scepter is held out",
            ),
        }
    }
}

// --- Ch 6-7: Sleepless Night Reading Chronicles & 50-Cubit Gallows Reversal ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChronicleEntry {
    pub hero: &'static str,
    pub conspirators: [&'static str; 2],
    pub previously_rewarded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoyalParadeHonor {
    pub honored_man: &'static str,
    pub unwilling_herald: &'static str,
    pub royal_steed_and_robe: bool,
}

/// Esther 6:1-11 - The king's sleepless night turns Haman into Mordecai's herald.
pub const fn sleepless_night_reading(
    entry: ChronicleEntry,
    visitor_in_outer_court: &'static str,
) -> Option<RoyalParadeHonor> {
    if entry.previously_rewarded {
        return None;
    }
    Some(RoyalParadeHonor {
        honored_man: entry.hero,
        unwilling_herald: visitor_in_outer_court,
        royal_steed_and_robe: true,
    })
}

/// Esther 5:14 & 7:9-10 - Haman's 50-cubit gallows consumed by value into poetic reversal.
#[derive(Debug, PartialEq, Eq)]
pub struct Gallows {
    pub height_cubits: u16,
    pub builder: &'static str,
    pub intended_victim: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoeticReversal {
    pub hanged: &'static str,
    pub spared: &'static str,
    pub height_cubits: u16,
}

impl Gallows {
    pub const fn erect(
        height_cubits: u16,
        builder: &'static str,
        intended_victim: &'static str,
    ) -> Self {
        Self {
            height_cubits,
            builder,
            intended_victim,
        }
    }

    /// Esther 7:10 - "So they hanged Haman on the gallows that he had prepared for Mordecai."
    pub const fn reverse_upon_builder(self) -> PoeticReversal {
        PoeticReversal {
            hanged: self.builder,
            spared: self.intended_victim,
            height_cubits: self.height_cubits,
        }
    }
}

// --- Ch 8-10: Irrevocable Persian Signet Decree, Counter-Decree, & Purim ---

/// Esther 8:8 - "The writing which is written in the king's name, and sealed with the
/// king's ring, may no man reverse."
///
/// Attempting to revoke a sealed Persian decree directly fails to compile:
/// ```compile_fail
/// use bible_history::esther::RoyalDecree;
///
/// let mut decree = RoyalDecree::seal_with_signet("Haman", 13, "Destroy all Jews");
/// decree.revoked = true;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoyalDecree {
    pub author: &'static str,
    pub adar_day: u8,
    pub summary: &'static str,
    revoked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterDecree {
    pub author: &'static str,
    pub provinces_reached: u8,
    pub defense_adar_day: u8,
    pub original_still_irrevocable: bool,
    pub right_to_defend_granted: bool,
}

impl RoyalDecree {
    pub const fn seal_with_signet(
        author: &'static str,
        adar_day: u8,
        summary: &'static str,
    ) -> Self {
        Self {
            author,
            adar_day,
            summary,
            revoked: false,
        }
    }

    pub const fn is_active(&self) -> bool {
        !self.revoked
    }

    /// Because the original edict cannot be reversed, a new signet decree empowers self-defense.
    pub const fn counter_with_signet(
        &self,
        counter_author: &'static str,
        provinces: u8,
    ) -> Result<CounterDecree, &'static str> {
        if provinces != PERSIAN_PROVINCES {
            return Err("Esther 8:9 - Dispatches must reach all 127 provinces in every script");
        }
        Ok(CounterDecree {
            author: counter_author,
            provinces_reached: provinces,
            defense_adar_day: self.adar_day,
            original_still_irrevocable: self.is_active(),
            right_to_defend_granted: true,
        })
    }
}

/// Esther 9:18-32 & 10:3 - The Feast of Purim established for all generations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurimDay {
    FourteenthAdar,
    FifteenthAdar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurimObservance {
    pub provinces_feast_day: PurimDay,
    pub shushan_feast_day: PurimDay,
    pub portions_to_one_another: bool,
    pub gifts_to_the_poor: bool,
    pub mordecai_rank_in_kingdom: u8,
}

impl PurimObservance {
    pub const INSTITUTED: Self = Self {
        provinces_feast_day: PurimDay::FourteenthAdar,
        shushan_feast_day: PurimDay::FifteenthAdar,
        portions_to_one_another: true,
        gifts_to_the_poor: true,
        mordecai_rank_in_kingdom: 2,
    };

    pub const fn is_complete(&self) -> bool {
        matches!(self.provinces_feast_day, PurimDay::FourteenthAdar)
            && matches!(self.shushan_feast_day, PurimDay::FifteenthAdar)
            && self.portions_to_one_another
            && self.gifts_to_the_poor
            && self.mordecai_rank_in_kingdom == 2
    }
}

pub fn execute() -> BookWitness {
    let narrative = ESTHER_NARRATIVE;
    let hidden_ok = hidden_providence_invariant(narrative)
        && PROVIDENCE_CHAIN.len() == 6
        && PROVIDENCE_CHAIN.iter().all(|h| h.humanly_unplanned)
        && MORDECAI_CHARGE.contains("for such a time as this");

    let ch4_5_ok = EstherPetition::<Unfasted>::receive_mordecai_charge()
        .keep_shushan_fast(3)
        .and_then(|fasted| fasted.enter_inner_court(GoldenScepter::Extended))
        .is_ok_and(|aud| aud.spared_and_heard && aud.banquets_scheduled == 2);

    let chronicle = ChronicleEntry {
        hero: "Mordecai",
        conspirators: ["Bigthan", "Teresh"],
        previously_rewarded: false,
    };
    let parade = sleepless_night_reading(chronicle, "Haman");
    let reversal =
        Gallows::erect(GALLOWS_HEIGHT_CUBITS, "Haman", "Mordecai").reverse_upon_builder();
    let ch6_7_ok = parade.is_some_and(|p| {
        p.honored_man == "Mordecai" && p.unwilling_herald == "Haman" && p.royal_steed_and_robe
    }) && reversal.hanged == "Haman"
        && reversal.spared == "Mordecai"
        && reversal.height_cubits == 50;

    let haman_edict = RoyalDecree::seal_with_signet("Haman", 13, "Destroy all Jews on 13 Adar");
    let ch8_10_ok = haman_edict
        .counter_with_signet("Mordecai and Esther", PERSIAN_PROVINCES)
        .is_ok_and(|defense| {
            haman_edict.is_active()
                && defense.original_still_irrevocable
                && defense.provinces_reached == 127
                && defense.defense_adar_day == 13
                && defense.right_to_defend_granted
                && PurimObservance::INSTITUTED.is_complete()
        });

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        hidden_ok && ch4_5_ok && ch6_7_ok && ch8_10_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn esther_witness_and_hidden_providence_scanner() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let narrative = ESTHER_NARRATIVE;
        amen!(hidden_providence_invariant(narrative));
        amen!(!hidden_providence_invariant("The LORD delivered Shushan"));
        amen!(!hidden_providence_invariant("By the hand of God"));
        amen!(!hidden_providence_invariant("praise god forever"));
    }

    #[test]
    fn fast_scepter_gallows_and_counter_decree_edge_cases() {
        amen!(
            EstherPetition::<Unfasted>::receive_mordecai_charge()
                .keep_shushan_fast(2)
                .is_err()
        );

        let fasted = EstherPetition::<Unfasted>::receive_mordecai_charge()
            .keep_shushan_fast(3)
            .expect("3-day fast");
        amen!(fasted.enter_inner_court(GoldenScepter::Withheld).is_err());

        let already_rewarded = ChronicleEntry {
            hero: "Mordecai",
            conspirators: ["Bigthan", "Teresh"],
            previously_rewarded: true,
        };
        amen!(sleepless_night_reading(already_rewarded, "Haman").is_none());

        let reversed = Gallows::erect(50, "Haman", "Mordecai").reverse_upon_builder();
        amen!(reversed.hanged, "Haman");
        amen!(reversed.spared, "Mordecai");
        amen!(reversed.height_cubits, 50);

        let haman_edict = RoyalDecree::seal_with_signet("Haman", 13, "Destroy all Jews");
        amen!(haman_edict.counter_with_signet("Mordecai", 126).is_err());
        let counter = haman_edict
            .counter_with_signet("Mordecai", 127)
            .expect("all 127 provinces");
        amen!(haman_edict.is_active());
        amen!(counter.original_still_irrevocable);
    }
}
