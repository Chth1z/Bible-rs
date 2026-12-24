//! Genesis Chapter 18: Three Visitors at Mamre and Intercession for Sodom.
//!
//! Models Abraham's hospitality at Mamre, Sarah's inward laughter met by divine
//! omnipotence, and Abraham's intercession as a strictly descending iterator
//! over righteous thresholds (`50 -> 45 -> 40 -> 30 -> 20 -> 10`).

pub const CHAPTER: u8 = 18;
pub const TITLE: &str = "Visitors at Mamre and Intercession for Sodom";
pub const PATTERN: &str = "Monotonically Descending Intercession Iterator (50 -> 10)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MamreHospitality {
    pub visitors_count: u8,
    pub fine_meal_measures: u8,
    pub calf_prepared: bool,
    pub butter_and_milk: bool,
}

impl MamreHospitality {
    pub const fn serve_three_visitors() -> Self {
        Self {
            visitors_count: 3,
            fine_meal_measures: 3,
            calf_prepared: true,
            butter_and_milk: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SarahReaction {
    LaughedWithin,
    DeniedInFear,
}

impl SarahReaction {
    /// Genesis 18:13-15: The LORD knows Sarah's inward laugh and reaffirms the promise.
    pub const fn rebuked_with_promise(self) -> bool {
        matches!(self, Self::LaughedWithin | Self::DeniedInFear)
    }
}

/// Genesis 18:14: "Is any thing too hard for the LORD?"
pub const fn is_anything_too_hard_for_the_lord() -> bool {
    false
}

/// Custom iterator yielding Abraham's six intercessory thresholds in exact descending order.
#[derive(Debug, Clone)]
pub struct IntercessionThresholds {
    index: usize,
}

const THRESHOLD_STEPS: [u32; 6] = [50, 45, 40, 30, 20, 10];

impl IntercessionThresholds {
    pub const fn begin() -> Self {
        Self { index: 0 }
    }
}

impl Iterator for IntercessionThresholds {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let value = *THRESHOLD_STEPS.get(self.index)?;
        self.index += 1;
        Some(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityVerdict {
    SpareEntireCity { threshold_met: u32 },
    ProceedToJudgment,
}

/// Evaluates whether Sodom is spared at a given intercession threshold.
pub const fn judge_sodom(righteous_present: u32, threshold: u32) -> CityVerdict {
    if righteous_present >= threshold {
        CityVerdict::SpareEntireCity {
            threshold_met: threshold,
        }
    } else {
        CityVerdict::ProceedToJudgment
    }
}

/// Runs Abraham's full intercession sequence, verifying strict monotonic descent across all pleas.
pub fn intercede_for_sodom(righteous_present: u32) -> (bool, u32, CityVerdict) {
    let mut prev: Option<u32> = None;
    let mut strictly_descending = true;
    let mut final_threshold = 0;
    let mut verdict = CityVerdict::ProceedToJudgment;

    for threshold in IntercessionThresholds::begin() {
        if prev.is_some_and(|p| threshold >= p) {
            strictly_descending = false;
        }
        prev = Some(threshold);
        final_threshold = threshold;
        verdict = judge_sodom(righteous_present, threshold);
    }

    (strictly_descending, final_threshold, verdict)
}

pub fn execute() -> bool {
    let meal = MamreHospitality::serve_three_visitors();
    let sarah = SarahReaction::LaughedWithin;
    let (desc_ten, final_t, verdict_ten) = intercede_for_sodom(10);
    let (desc_nine, _, verdict_nine) = intercede_for_sodom(9);

    meal.visitors_count == 3
        && meal.fine_meal_measures == 3
        && meal.calf_prepared
        && meal.butter_and_milk
        && sarah.rebuked_with_promise()
        && !is_anything_too_hard_for_the_lord()
        && desc_ten
        && desc_nine
        && final_t == 10
        && verdict_ten == CityVerdict::SpareEntireCity { threshold_met: 10 }
        && verdict_nine == CityVerdict::ProceedToJudgment
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mamre_and_intercession_invariants_hold() {
        assert!(execute());
    }

    #[test]
    fn iterator_emits_exact_descending_sequence() {
        assert!(IntercessionThresholds::begin().eq([50, 45, 40, 30, 20, 10]));
        assert_eq!(
            judge_sodom(10, 10),
            CityVerdict::SpareEntireCity { threshold_met: 10 }
        );
        assert_eq!(judge_sodom(9, 10), CityVerdict::ProceedToJudgment);
    }
}
