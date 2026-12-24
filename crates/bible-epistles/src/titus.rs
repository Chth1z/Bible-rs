//! # Book 56: Titus (3 Chapters)
//!
//! Ordaining blameless elders in every city on Crete and confronting gainsayers (Ch 1),
//! sound doctrine across household generations and the grace of God training believers to
//! deny ungodliness and live soberly, righteously, and godly (Ch 2:11-14), salvation not by
//! works of righteousness which we have done but according to His mercy through the washing
//! of regeneration and renewing of the Holy Ghost (Ch 3:5), and the mandatory conjunction
//! of sound doctrine and good works (Ch 3:8, 14).

use alloc::vec::Vec;

use bible_core::{BookWitness, Faith, Human, WithWorks, WithoutWorks};

pub const BOOK_ID: u8 = 56;
pub const NAME: &str = "Titus";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Cretan Elder validator / GracePedagogue move / Not-by-works MercySalvation / SoundDoctrine && GoodWorks";

pub const GRACE_TEACHING_VERSE: &str = "Teaching us that, denying ungodliness and worldly lusts, we should live soberly, righteously, and godly, in this present world";
pub const NOT_BY_WORKS_VERSE: &str = "Not by works of righteousness which we have done, but according to his mercy he saved us, by the washing of regeneration, and renewing of the Holy Ghost";
pub const PURE_HEART_MAXIM: &str = "Unto the pure all things are pure";

// --- Ch 1: Elders in Every City on Crete ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CretanElderCandidate {
    pub name: &'static str,
    pub city_in_crete: &'static str,
    pub blameless: bool,
    pub faithful_children: bool,
    pub not_selfwilled_or_soon_angry: bool,
    pub lover_of_hospitality_and_good: bool,
    pub sober_just_holy_temperate: bool,
    pub holds_fast_faithful_word: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdainedCretanElder {
    name: &'static str,
    city_in_crete: &'static str,
}

impl OrdainedCretanElder {
    pub const fn name(&self) -> &'static str {
        self.name
    }
    pub const fn city(&self) -> &'static str {
        self.city_in_crete
    }

    /// Titus 1:9 - Able by sound doctrine both to exhort and to convince gainsayers.
    pub const fn convince_gainsayer(&self, error: &'static str) -> (&'static str, &'static str) {
        (self.city_in_crete, error)
    }
}

/// Titus 1:5-9 - Ordains elders in every Cretan city only if every character and doctrinal
/// requirement is satisfied.
pub fn ordain_elder_on_crete(
    c: CretanElderCandidate,
) -> Result<OrdainedCretanElder, Vec<&'static str>> {
    let checks = [
        (c.blameless, "Elder must be blameless (Titus 1:6-7)"),
        (
            c.faithful_children,
            "Must have faithful children not accused of riot or unruly (Titus 1:6)",
        ),
        (
            c.not_selfwilled_or_soon_angry,
            "Must not be selfwilled nor soon angry (Titus 1:7)",
        ),
        (
            c.lover_of_hospitality_and_good,
            "Must be a lover of hospitality and of good men (Titus 1:8)",
        ),
        (
            c.sober_just_holy_temperate,
            "Must be sober, just, holy, temperate (Titus 1:8)",
        ),
        (
            c.holds_fast_faithful_word,
            "Must hold fast the faithful word to exhort with sound doctrine (Titus 1:9)",
        ),
    ];
    let deficits: Vec<&'static str> = checks
        .into_iter()
        .filter_map(|(ok, msg)| (!ok).then_some(msg))
        .collect();
    if deficits.is_empty() {
        Ok(OrdainedCretanElder {
            name: c.name,
            city_in_crete: c.city_in_crete,
        })
    } else {
        Err(deficits)
    }
}

/// Titus 1:15 - Purity of heart versus defiled mind and conscience.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConscienceState {
    Pure,
    DefiledAndUnbelieving,
}

impl ConscienceState {
    pub const fn all_things_pure(self) -> bool {
        matches!(self, Self::Pure)
    }
}

// --- Ch 2: Sound Doctrine Across Households & Grace Training Us (Titus 2:11-14) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseholdGroup {
    AgedMen,
    AgedWomen,
    YoungWomen,
    YoungMen,
    Servants,
}

impl HouseholdGroup {
    pub const ALL: [Self; 5] = [
        Self::AgedMen,
        Self::AgedWomen,
        Self::YoungWomen,
        Self::YoungMen,
        Self::Servants,
    ];

    pub const fn charge(self) -> &'static str {
        match self {
            Self::AgedMen => "Sober, grave, temperate, sound in faith, charity, patience",
            Self::AgedWomen => "Behaviour becometh holiness, teachers of good things",
            Self::YoungWomen => "Sober, loving husbands and children, discreet, chaste",
            Self::YoungMen => "Sober minded, pattern of good works, uncorrupt doctrine",
            Self::Servants => "Fidelity adorning the doctrine of God our Saviour",
        }
    }
}

/// Former worldly walk consumed when the Grace of God appears and trains the believer.
#[derive(Debug, PartialEq, Eq)]
pub struct WorldlyWalk {
    pub ungodliness: bool,
    pub worldly_lusts: bool,
}

/// Titus 2:11-14 - A life trained by saving grace to live soberly, righteously, and godly
/// while looking for the blessed hope and being zealous of good works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraceTrainedLife {
    pub denied_ungodliness_and_lusts: bool,
    pub lives_soberly: bool,
    pub lives_righteously: bool,
    pub lives_godly: bool,
    pub looking_for_blessed_hope: bool,
    pub zealous_of_good_works: bool,
}

impl GraceTrainedLife {
    pub const fn is_fully_trained(&self) -> bool {
        self.denied_ungodliness_and_lusts
            && self.lives_soberly
            && self.lives_righteously
            && self.lives_godly
            && self.looking_for_blessed_hope
            && self.zealous_of_good_works
    }
}

/// Titus 2:11-14 - Grace appears bringing salvation and trains believers away from ungodliness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GracePedagogue;

impl GracePedagogue {
    pub const fn train(self, former_walk: WorldlyWalk) -> GraceTrainedLife {
        let WorldlyWalk {
            ungodliness: _,
            worldly_lusts: _,
        } = former_walk;
        GraceTrainedLife {
            denied_ungodliness_and_lusts: true,
            lives_soberly: true,
            lives_righteously: true,
            lives_godly: true,
            looking_for_blessed_hope: true,
            zealous_of_good_works: true,
        }
    }
}

// --- Ch 3: Not By Works of Righteousness (3:5), Washing of Regeneration, & Conjunction ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorksOfRighteousness {
    pub human_merit_deeds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineMercy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorksCannotSaveError {
    pub rejected_deeds: u32,
    pub verse: &'static str,
}

/// Titus 3:5-7 - Salvation granted strictly by divine mercy and the washing of regeneration,
/// never constructible from human works of righteousness.
///
/// ```compile_fail
/// use bible_epistles::titus::MercySalvation;
///
/// let _self_saved = MercySalvation {
///     recipient: "Boaster",
///     washing_of_regeneration: true,
///     renewing_of_holy_ghost: true,
///     justified_by_grace: true,
///     heir_of_eternal_life: true,
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MercySalvation {
    recipient: &'static str,
    washing_of_regeneration: bool,
    renewing_of_holy_ghost: bool,
    justified_by_grace: bool,
    heir_of_eternal_life: bool,
}

impl MercySalvation {
    pub const fn recipient(&self) -> &'static str {
        self.recipient
    }

    pub const fn is_regenerated_heir(&self) -> bool {
        self.washing_of_regeneration
            && self.renewing_of_holy_ghost
            && self.justified_by_grace
            && self.heir_of_eternal_life
    }
}

/// Titus 3:5a - Explicitly rejects any attempt to earn salvation by works of righteousness.
pub const fn try_save_by_works(
    works: WorksOfRighteousness,
) -> Result<MercySalvation, WorksCannotSaveError> {
    Err(WorksCannotSaveError {
        rejected_deeds: works.human_merit_deeds,
        verse: "Titus 3:5 - Not by works of righteousness which we have done",
    })
}

/// Titus 3:5b-7 - Saves according to His mercy by the washing of regeneration and renewing
/// of the Holy Ghost, clearing prior sin debt and making the believer an heir of eternal life.
pub fn save_according_to_mercy(_mercy: DivineMercy, person: &mut Human) -> MercySalvation {
    let sins = person.surrender_sins();
    drop(sins);
    MercySalvation {
        recipient: person.name,
        washing_of_regeneration: true,
        renewing_of_holy_ghost: true,
        justified_by_grace: true,
        heir_of_eternal_life: true,
    }
}

/// Titus 3:8, 14 - Conjunction of sound doctrine and careful maintenance of good works.
pub struct SoundDoctrineAndGoodWorks {
    pub sound_doctrine: bool,
    pub active_faith: Faith<WithWorks>,
    pub maintains_good_works: bool,
}

impl core::fmt::Debug for SoundDoctrineAndGoodWorks {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SoundDoctrineAndGoodWorks")
            .field("sound_doctrine", &self.sound_doctrine)
            .field("active_faith_confession", &self.active_faith.confession)
            .field("maintains_good_works", &self.maintains_good_works)
            .finish()
    }
}

impl SoundDoctrineAndGoodWorks {
    pub fn unite(
        sound_doctrine: bool,
        confession: Faith<WithoutWorks>,
        good_work_deed: &'static str,
    ) -> Self {
        Self {
            sound_doctrine,
            active_faith: confession.act_in_love(good_work_deed),
            maintains_good_works: true,
        }
    }

    pub const fn adorns_doctrine_and_fruitful(&self) -> bool {
        self.sound_doctrine && self.maintains_good_works && self.active_faith.is_alive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HereticAction {
    FirstAdmonition,
    SecondAdmonition,
    RejectAfterSecondAdmonition,
}

/// Titus 3:10 - "A man that is an heretick after the first and second admonition reject."
pub const fn handle_divisive_person(prior_admonitions: u8) -> HereticAction {
    match prior_admonitions {
        0 => HereticAction::FirstAdmonition,
        1 => HereticAction::SecondAdmonition,
        _ => HereticAction::RejectAfterSecondAdmonition,
    }
}

pub fn execute() -> BookWitness {
    let elder = ordain_elder_on_crete(CretanElderCandidate {
        name: "Zenas",
        city_in_crete: "Gortyna",
        blameless: true,
        faithful_children: true,
        not_selfwilled_or_soon_angry: true,
        lover_of_hospitality_and_good: true,
        sober_just_holy_temperate: true,
        holds_fast_faithful_word: true,
    });
    let bad_elder = ordain_elder_on_crete(CretanElderCandidate {
        name: "SelfWilled",
        city_in_crete: "Knossos",
        blameless: false,
        faithful_children: true,
        not_selfwilled_or_soon_angry: false,
        lover_of_hospitality_and_good: true,
        sober_just_holy_temperate: true,
        holds_fast_faithful_word: false,
    });
    let ch1_ok = elder.is_ok_and(|e| {
        e.name() == "Zenas"
            && e.city() == "Gortyna"
            && e.convince_gainsayer("Fables").0 == "Gortyna"
    }) && bad_elder.is_err_and(|errs| errs.len() == 3)
        && ConscienceState::Pure.all_things_pure()
        && !ConscienceState::DefiledAndUnbelieving.all_things_pure()
        && PURE_HEART_MAXIM.contains("pure");

    let charges_ok = HouseholdGroup::ALL.iter().all(|g| !g.charge().is_empty());
    let trained = GracePedagogue.train(WorldlyWalk {
        ungodliness: true,
        worldly_lusts: true,
    });
    let ch2_ok = charges_ok
        && trained.is_fully_trained()
        && GRACE_TEACHING_VERSE.contains("soberly, righteously, and godly");

    let works_failed = try_save_by_works(WorksOfRighteousness {
        human_merit_deeds: 1_000,
    });
    let mut cretan = Human::from_dust("CretanBeliever");
    cretan.commit_sin("Titus 3:3", "Foolish, disobedient, deceived");
    let saved = save_according_to_mercy(DivineMercy, &mut cretan);
    let conjunction = SoundDoctrineAndGoodWorks::unite(
        true,
        Faith::confess("God our Saviour"),
        "Maintain good works for necessary uses",
    );
    let ch3_ok = works_failed.is_err()
        && saved.is_regenerated_heir()
        && saved.recipient() == "CretanBeliever"
        && !cretan.is_sinful()
        && conjunction.adorns_doctrine_and_fruitful()
        && handle_divisive_person(0) == HereticAction::FirstAdmonition
        && handle_divisive_person(1) == HereticAction::SecondAdmonition
        && handle_divisive_person(2) == HereticAction::RejectAfterSecondAdmonition
        && NOT_BY_WORKS_VERSE.contains("washing of regeneration");

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, ch1_ok && ch2_ok && ch3_ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn titus_witness_and_mercy_not_works() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let err = try_save_by_works(WorksOfRighteousness {
            human_merit_deeds: 99_999,
        })
        .expect_err("works of righteousness cannot save");
        amen!(err.rejected_deeds, 99_999);

        let mut believer = Human::from_dust("Apollos");
        believer.commit_sin("Titus 3:3", "Former disobedience");
        let mercy = save_according_to_mercy(DivineMercy, &mut believer);
        amen!(mercy.is_regenerated_heir());
        amen!(believer.sin_count(), 0);
    }

    #[test]
    fn sound_doctrine_conjunction_and_discipline_edge_cases() {
        let unsound = SoundDoctrineAndGoodWorks::unite(
            false,
            Faith::confess("Incomplete teaching"),
            "External charity",
        );
        amen!(!unsound.adorns_doctrine_and_fruitful());

        let mut unfruitful =
            SoundDoctrineAndGoodWorks::unite(true, Faith::confess("Sound creed"), "Deferred work");
        unfruitful.maintains_good_works = false;
        amen!(!unfruitful.adorns_doctrine_and_fruitful());

        amen!(
            handle_divisive_person(5),
            HereticAction::RejectAfterSecondAdmonition
        );

        let elder_err = ordain_elder_on_crete(CretanElderCandidate {
            name: "Unruly",
            city_in_crete: "Cydonia",
            blameless: true,
            faithful_children: false,
            not_selfwilled_or_soon_angry: true,
            lover_of_hospitality_and_good: false,
            sober_just_holy_temperate: false,
            holds_fast_faithful_word: true,
        })
        .expect_err("must reject unqualified Cretan elder");
        amen!(elder_err.len(), 3);
    }
}
