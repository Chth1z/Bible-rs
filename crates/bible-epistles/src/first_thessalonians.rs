//! # Book 52: 1 Thessalonians (5 Chapters)
//!
//! The work of faith, labour of love, and patience of hope triad (Ch 1), gentle apostolic
//! nurture receiving the gospel as the Word of God (Ch 2), Timothy's stabilizing mission
//! amid affliction (Ch 3), sanctified living and the ordered resurrection and catching up
//! ("so shall we ever be with the Lord", Ch 4), children of light, the Ch 5:16-18 triple
//! will of God typestate (`rejoice_evermore`, `pray_without_ceasing`,
//! `in_everything_give_thanks`), testing all things ("Prove all things; hold fast that
//! which is good"), and whole spirit-soul-body preservation (Ch 5).

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;

use bible_core::{BookWitness, Word};

pub const BOOK_ID: u8 = 52;
pub const NAME: &str = "1 Thessalonians";
pub const CHAPTERS: u16 = 5;
pub const PATTERN: &str = "Faith-Love-Hope trait triad / Ordered Resurrection Ord / Triple Will of God typestate / Prove-all-things filter";

pub const EVER_WITH_THE_LORD: &str = "And so shall we ever be with the Lord";
pub const PROVE_ALL_THINGS_MAXIM: &str = "Prove all things; hold fast that which is good";
pub const FAITHFUL_CALLER: &str = "Faithful is he that calleth you, who also will do it";

// --- Ch 1: Faith, Love, and Hope Triad & Turning from Idols ---

pub trait WorkOfFaith {
    fn faith_work(&self) -> &'static str;
}
pub trait LabourOfLove {
    fn love_labour(&self) -> &'static str;
}
pub trait PatienceOfHope {
    fn hope_patience(&self) -> &'static str;
}

/// An idol discarded by ownership move upon conversion (1 Thess 1:9).
#[derive(Debug, PartialEq, Eq)]
pub struct Idol {
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElectionCommendation {
    pub faith: &'static str,
    pub love: &'static str,
    pub hope: &'static str,
    pub sounded_out_in_macedonia_and_achaia: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ThessalonianBeliever {
    pub name: &'static str,
    pub serving_living_god: bool,
    pub waiting_for_son_from_heaven: bool,
    pub idols_forsaken: usize,
}

impl ThessalonianBeliever {
    pub const fn new_convert(name: &'static str) -> Self {
        Self {
            name,
            serving_living_god: false,
            waiting_for_son_from_heaven: false,
            idols_forsaken: 0,
        }
    }

    /// 1 Thess 1:9-10 - Consumes idols by value to serve the living and true God.
    pub fn turn_from_idols(&mut self, idols: Vec<Idol>) {
        self.idols_forsaken += idols.len();
        drop(idols);
        self.serving_living_god = true;
        self.waiting_for_son_from_heaven = true;
    }
}

impl WorkOfFaith for ThessalonianBeliever {
    fn faith_work(&self) -> &'static str {
        "Work of faith"
    }
}
impl LabourOfLove for ThessalonianBeliever {
    fn love_labour(&self) -> &'static str {
        "Labour of love"
    }
}
impl PatienceOfHope for ThessalonianBeliever {
    fn hope_patience(&self) -> &'static str {
        "Patience of hope in our Lord Jesus Christ"
    }
}

/// 1 Thess 1:3-8 - Commends any church embodying the full faith-love-hope triad.
pub fn commend_thessalonian_triad<T: WorkOfFaith + LabourOfLove + PatienceOfHope>(
    church: &T,
) -> ElectionCommendation {
    ElectionCommendation {
        faith: church.faith_work(),
        love: church.love_labour(),
        hope: church.hope_patience(),
        sounded_out_in_macedonia_and_achaia: true,
    }
}

// --- Ch 2-3: Apostolic Nurture, Effectual Word, & Timothy's Mission ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinistryPosture {
    GentleNursingMother,
    ExhortingFather,
    FlatteringWords,
    CloakOfCovetousness,
}

impl MinistryPosture {
    pub const fn approved_by_god(self) -> bool {
        matches!(self, Self::GentleNursingMother | Self::ExhortingFather)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectualWord {
    pub message: Word,
    pub works_effectually_in_believers: bool,
}

/// 1 Thess 2:13 - The word works effectually when received as the Word of God, not of men.
pub const fn receive_gospel_word(
    word: Word,
    received_as_word_of_god: bool,
) -> Result<EffectualWord, &'static str> {
    if !received_as_word_of_god {
        return Err("1 Thess 2:13 - Received merely as the word of men");
    }
    Ok(EffectualWord {
        message: word,
        works_effectually_in_believers: true,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithStatus {
    pub established: bool,
    pub unmoved_by_affliction: bool,
    pub abounding_love: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimothyTidings {
    pub sent_from: &'static str,
    pub faith_confirmed: bool,
    pub hearts_established_unblameable: bool,
}

/// 1 Thess 3:1-13 - Timothy strengthens the church from Athens under appointed afflictions.
pub fn dispatch_timothy_from_athens(status: &mut FaithStatus, afflictions: u32) -> TimothyTidings {
    status.established = true;
    status.unmoved_by_affliction = afflictions > 0;
    status.abounding_love = status.abounding_love.saturating_add(10);
    TimothyTidings {
        sent_from: "Athens",
        faith_confirmed: status.established && status.unmoved_by_affliction,
        hearts_established_unblameable: true,
    }
}

// --- Ch 4: Sanctified Quiet Life & Ordered Resurrection / Catching Up ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaintCondition {
    AsleepInChrist,
    AliveAndRemaining,
}

impl SaintCondition {
    const fn resurrection_rank(self) -> u8 {
        match self {
            Self::AsleepInChrist => 0,
            Self::AliveAndRemaining => 1,
        }
    }
}

impl Ord for SaintCondition {
    fn cmp(&self, other: &Self) -> Ordering {
        self.resurrection_rank().cmp(&other.resurrection_rank())
    }
}

impl PartialOrd for SaintCondition {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saint {
    pub name: &'static str,
    pub condition: SaintCondition,
    pub quiet_and_working_hands: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CaughtUpForever {
    pub risen_first: Vec<&'static str>,
    pub caught_up_together: Vec<&'static str>,
    pub quiet_workers_count: usize,
    pub met_lord_in_air: bool,
    pub promise: &'static str,
}

impl CaughtUpForever {
    pub fn total_with_lord(&self) -> usize {
        self.risen_first.len() + self.caught_up_together.len()
    }
}

/// 1 Thess 4:11-17 - The dead in Christ rise first; then the living are caught up together
/// in the clouds to meet the Lord in the air, "and so shall we ever be with the Lord."
pub fn sound_trump_of_god(mut saints: Vec<Saint>) -> CaughtUpForever {
    saints.sort_by_key(|s| s.condition);
    let mut risen_first = Vec::new();
    let mut caught_up_together = Vec::new();
    let mut quiet_workers_count = 0;
    for saint in saints {
        if saint.quiet_and_working_hands {
            quiet_workers_count += 1;
        }
        match saint.condition {
            SaintCondition::AsleepInChrist => risen_first.push(saint.name),
            SaintCondition::AliveAndRemaining => caught_up_together.push(saint.name),
        }
    }
    CaughtUpForever {
        risen_first,
        caught_up_together,
        quiet_workers_count,
        met_lord_in_air: true,
        promise: EVER_WITH_THE_LORD,
    }
}

// --- Ch 5: Children of Light, Triple Will of God Typestate, & Prove All Things ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayArmor {
    pub breastplate_of_faith_and_love: bool,
    pub helmet_of_hope_of_salvation: bool,
    pub child_of_light: bool,
}

impl DayArmor {
    /// 1 Thess 5:5-8 - Armed children of the day are not overtaken as by a thief in the night.
    pub const fn watch_and_be_sober() -> Self {
        Self {
            breastplate_of_faith_and_love: true,
            helmet_of_hope_of_salvation: true,
            child_of_light: true,
        }
    }

    pub const fn overtaken_as_by_thief(&self) -> bool {
        !(self.breastplate_of_faith_and_love
            && self.helmet_of_hope_of_salvation
            && self.child_of_light)
    }
}

pub struct Unawakened;
pub struct Rejoicing;
pub struct RejoicingAndPraying;
pub struct WillOfGodInChrist;

/// 1 Thess 5:16-18 - Typestate enforcing the complete triple will of God:
/// Rejoice evermore -> Pray without ceasing -> In everything give thanks.
///
/// Attempting to claim the completed will of God before praying and giving thanks fails:
/// ```compile_fail
/// use bible_epistles::first_thessalonians::{WillOfGodWalk, rejoice_evermore};
///
/// let step1 = rejoice_evermore(WillOfGodWalk::begin());
/// let _done = step1.is_complete_will_of_god();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct WillOfGodWalk<State> {
    pub rejoicing_evermore: bool,
    pub praying_without_ceasing: bool,
    pub giving_thanks_in_everything: bool,
    _state: PhantomData<State>,
}

impl WillOfGodWalk<Unawakened> {
    pub const fn begin() -> Self {
        Self {
            rejoicing_evermore: false,
            praying_without_ceasing: false,
            giving_thanks_in_everything: false,
            _state: PhantomData,
        }
    }
}

/// 1 Thess 5:16 - "Rejoice evermore."
pub const fn rejoice_evermore(walk: WillOfGodWalk<Unawakened>) -> WillOfGodWalk<Rejoicing> {
    WillOfGodWalk {
        rejoicing_evermore: true,
        praying_without_ceasing: walk.praying_without_ceasing,
        giving_thanks_in_everything: walk.giving_thanks_in_everything,
        _state: PhantomData,
    }
}

/// 1 Thess 5:17 - "Pray without ceasing."
pub const fn pray_without_ceasing(
    walk: WillOfGodWalk<Rejoicing>,
) -> WillOfGodWalk<RejoicingAndPraying> {
    WillOfGodWalk {
        rejoicing_evermore: walk.rejoicing_evermore,
        praying_without_ceasing: true,
        giving_thanks_in_everything: walk.giving_thanks_in_everything,
        _state: PhantomData,
    }
}

/// 1 Thess 5:18 - "In every thing give thanks: for this is the will of God in Christ Jesus."
pub const fn in_everything_give_thanks(
    walk: WillOfGodWalk<RejoicingAndPraying>,
) -> WillOfGodWalk<WillOfGodInChrist> {
    WillOfGodWalk {
        rejoicing_evermore: walk.rejoicing_evermore,
        praying_without_ceasing: walk.praying_without_ceasing,
        giving_thanks_in_everything: true,
        _state: PhantomData,
    }
}

impl WillOfGodWalk<WillOfGodInChrist> {
    pub const fn is_complete_will_of_god(&self) -> bool {
        self.rejoicing_evermore && self.praying_without_ceasing && self.giving_thanks_in_everything
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimedProphecy {
    pub label: &'static str,
    pub aligns_with_gospel: bool,
    pub has_appearance_of_evil: bool,
}

/// Verified good teaching that may ONLY be produced via [`prove_all_things`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldFastGood {
    label: &'static str,
}

impl HeldFastGood {
    pub const fn label(&self) -> &'static str {
        self.label
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct DiscernmentResult {
    pub held_fast: Vec<HeldFastGood>,
    pub abstained_count: usize,
}

/// 1 Thess 5:21-22 - "Prove all things; hold fast that which is good. Abstain from all appearance of evil."
pub fn prove_all_things(claims: Vec<ClaimedProphecy>) -> DiscernmentResult {
    let mut held_fast = Vec::new();
    let mut abstained_count = 0;
    for claim in claims {
        if claim.aligns_with_gospel && !claim.has_appearance_of_evil {
            held_fast.push(HeldFastGood { label: claim.label });
        } else {
            abstained_count += 1;
        }
    }
    DiscernmentResult {
        held_fast,
        abstained_count,
    }
}

/// 1 Thess 5:23-24 - Whole spirit, soul, and body preserved blameless by the faithful Caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TripartiteBeliever {
    pub spirit_blameless: bool,
    pub soul_blameless: bool,
    pub body_blameless: bool,
}

impl TripartiteBeliever {
    pub const fn preserve_wholly() -> Self {
        Self {
            spirit_blameless: true,
            soul_blameless: true,
            body_blameless: true,
        }
    }
    pub const fn is_wholly_sanctified(&self) -> bool {
        self.spirit_blameless && self.soul_blameless && self.body_blameless
    }
}

pub fn execute() -> BookWitness {
    let mut convert = ThessalonianBeliever::new_convert("Jason");
    convert.turn_from_idols(vec![Idol { name: "Olympus" }, Idol { name: "Cabiri" }]);
    let triad = commend_thessalonian_triad(&convert);
    let ch1_ok = convert.serving_living_god
        && convert.waiting_for_son_from_heaven
        && convert.idols_forsaken == 2
        && triad.sounded_out_in_macedonia_and_achaia
        && triad.faith == "Work of faith";

    let ch2_ok = MinistryPosture::GentleNursingMother.approved_by_god()
        && MinistryPosture::ExhortingFather.approved_by_god()
        && !MinistryPosture::FlatteringWords.approved_by_god()
        && receive_gospel_word(Word::LOGOS, true).is_ok()
        && receive_gospel_word(Word::LOGOS, false).is_err();

    let mut faith = FaithStatus {
        established: false,
        unmoved_by_affliction: false,
        abounding_love: 5,
    };
    let tidings = dispatch_timothy_from_athens(&mut faith, 3);
    let ch3_ok = tidings.faith_confirmed
        && tidings.hearts_established_unblameable
        && faith.abounding_love == 15;

    let caught_up = sound_trump_of_god(vec![
        Saint {
            name: "Silvanus",
            condition: SaintCondition::AliveAndRemaining,
            quiet_and_working_hands: true,
        },
        Saint {
            name: "Stephen",
            condition: SaintCondition::AsleepInChrist,
            quiet_and_working_hands: true,
        },
    ]);
    let ch4_ok = caught_up.met_lord_in_air
        && caught_up.risen_first == vec!["Stephen"]
        && caught_up.caught_up_together == vec!["Silvanus"]
        && caught_up.quiet_workers_count == 2
        && caught_up.total_with_lord() == 2
        && caught_up.promise == EVER_WITH_THE_LORD;

    let armor = DayArmor::watch_and_be_sober();
    let will = in_everything_give_thanks(pray_without_ceasing(rejoice_evermore(
        WillOfGodWalk::begin(),
    )));
    let proven = prove_all_things(vec![
        ClaimedProphecy {
            label: "Resurrection hope",
            aligns_with_gospel: true,
            has_appearance_of_evil: false,
        },
        ClaimedProphecy {
            label: "Idle rumor",
            aligns_with_gospel: false,
            has_appearance_of_evil: true,
        },
        ClaimedProphecy {
            label: "Compromised message",
            aligns_with_gospel: true,
            has_appearance_of_evil: true,
        },
    ]);
    let whole = TripartiteBeliever::preserve_wholly();
    let ch5_ok = !armor.overtaken_as_by_thief()
        && will.is_complete_will_of_god()
        && proven.held_fast.len() == 1
        && proven.held_fast[0].label() == "Resurrection hope"
        && proven.abstained_count == 2
        && whole.is_wholly_sanctified()
        && PROVE_ALL_THINGS_MAXIM.contains("hold fast")
        && FAITHFUL_CALLER.contains("Faithful");

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_ok && ch4_ok && ch5_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_thessalonians_witness_and_resurrection_order() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        amen!(SaintCondition::AsleepInChrist < SaintCondition::AliveAndRemaining);
        let reunion = sound_trump_of_god(vec![
            Saint {
                name: "LivingOne",
                condition: SaintCondition::AliveAndRemaining,
                quiet_and_working_hands: true,
            },
            Saint {
                name: "SleepingOne",
                condition: SaintCondition::AsleepInChrist,
                quiet_and_working_hands: false,
            },
        ]);
        amen!(reunion.risen_first, vec!["SleepingOne"]);
        amen!(reunion.caught_up_together, vec!["LivingOne"]);
        amen!(reunion.quiet_workers_count, 1);
        amen!(reunion.promise, EVER_WITH_THE_LORD);
    }

    #[test]
    fn triple_will_and_prove_all_things_edge_cases() {
        let completed = in_everything_give_thanks(pray_without_ceasing(rejoice_evermore(
            WillOfGodWalk::begin(),
        )));
        amen!(completed.is_complete_will_of_god());

        let all_rejected = prove_all_things(vec![
            ClaimedProphecy {
                label: "False oracle",
                aligns_with_gospel: false,
                has_appearance_of_evil: false,
            },
            ClaimedProphecy {
                label: "Shady speech",
                aligns_with_gospel: true,
                has_appearance_of_evil: true,
            },
        ]);
        amen!(all_rejected.held_fast.is_empty());
        amen!(all_rejected.abstained_count, 2);
        amen!(!MinistryPosture::CloakOfCovetousness.approved_by_god());
        amen!(receive_gospel_word(Word::LOGOS, false).is_err());
    }
}
