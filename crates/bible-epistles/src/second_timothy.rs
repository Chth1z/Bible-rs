//! # Book 55: 2 Timothy (4 Chapters)
//!
//! Unfeigned faith from Lois and Eunice and the God-given Spirit of power, love, and a
//! sound mind rather than fear (Ch 1), the 4-generation discipleship chain
//! (`Paul -> Timothy -> FaithfulMen -> OthersAlso`), soldier/athlete/farmer endurance,
//! and purging into a vessel unto honor (Ch 2), all Scripture God-breathed
//! (`Theopneustos`: Doctrine, Reproof, Correction, Instruction in righteousness, Ch 3:16),
//! and finishing the race ("I have fought a good fight, I have finished my course,
//! I have kept the faith") to receive the Crown of Righteousness (Ch 4:7-8).

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 55;
pub const NAME: &str = "2 Timothy";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "SpiritOfPower TryFrom / 4-gen discipleship typestate / Theopneustos 4-fold Scripture / FinishedCourse -> Crown";

pub const SPIRIT_OF_POWER_VERSE: &str =
    "For God hath not given us the spirit of fear; but of power, and of love, and of a sound mind";
pub const ALL_SCRIPTURE_BREATHED: &str = "All scripture is given by inspiration of God, and is profitable for doctrine, for reproof, for correction, for instruction in righteousness";
pub const FINISHED_COURSE_DECLARATION: &str =
    "I have fought a good fight, I have finished my course, I have kept the faith";

// --- Ch 1: Unfeigned Faith Lineage & Spirit of Power, Love, and Sound Mind ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnfeignedFaithHeritage {
    pub grandmother: &'static str,
    pub mother: &'static str,
    pub disciple: &'static str,
    pub gift_stirred_up: bool,
    pub unashamed_of_testimony: bool,
}

impl UnfeignedFaithHeritage {
    /// 2 Tim 1:5-8 - Traces Timothy's unfeigned faith from Lois through Eunice.
    pub const fn timothys_heritage() -> Self {
        Self {
            grandmother: "Lois",
            mother: "Eunice",
            disciple: "Timothy",
            gift_stirred_up: true,
            unashamed_of_testimony: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritCandidate {
    SpiritOfFear,
    SpiritOfPowerLoveSoundMind,
}

/// 2 Tim 1:7 - Only the Spirit of power, love, and a sound mind comes from God;
/// `SpiritOfFear` is unconditionally rejected via [`TryFrom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GodGivenSpirit {
    pub power: bool,
    pub love: bool,
    pub sound_mind: bool,
}

impl TryFrom<SpiritCandidate> for GodGivenSpirit {
    type Error = &'static str;

    fn try_from(candidate: SpiritCandidate) -> Result<Self, Self::Error> {
        match candidate {
            SpiritCandidate::SpiritOfFear => {
                Err("2 Tim 1:7 - God hath not given us the spirit of fear")
            }
            SpiritCandidate::SpiritOfPowerLoveSoundMind => Ok(Self {
                power: true,
                love: true,
                sound_mind: true,
            }),
        }
    }
}

impl GodGivenSpirit {
    pub const fn is_complete_triad(&self) -> bool {
        self.power && self.love && self.sound_mind
    }
}

// --- Ch 2: 4-Generation Discipleship Chain, Three Disciplines, & Vessel unto Honor ---

pub struct Paul;
pub struct Timothy;
pub struct FaithfulMen;
pub struct OthersAlso;

/// 2 Tim 2:2 - Four-generation apostolic discipleship chain:
/// `Paul -> Timothy -> FaithfulMen -> OthersAlso`.
#[derive(Debug, PartialEq, Eq)]
pub struct DiscipleshipBaton<Holder> {
    pub gospel_deposit: &'static str,
    pub generation_depth: u8,
    _holder: PhantomData<Holder>,
}

impl DiscipleshipBaton<Paul> {
    pub const fn heard_among_many_witnesses(gospel_deposit: &'static str) -> Self {
        Self {
            gospel_deposit,
            generation_depth: 1,
            _holder: PhantomData,
        }
    }

    pub const fn entrust_to_timothy(self) -> DiscipleshipBaton<Timothy> {
        DiscipleshipBaton {
            gospel_deposit: self.gospel_deposit,
            generation_depth: self.generation_depth + 1,
            _holder: PhantomData,
        }
    }
}

impl DiscipleshipBaton<Timothy> {
    pub const fn commit_to_faithful_men(
        self,
        is_faithful: bool,
        able_to_teach_others: bool,
    ) -> Result<DiscipleshipBaton<FaithfulMen>, &'static str> {
        if !is_faithful || !able_to_teach_others {
            return Err(
                "2 Tim 2:2 - Commit to faithful men who shall be able to teach others also",
            );
        }
        Ok(DiscipleshipBaton {
            gospel_deposit: self.gospel_deposit,
            generation_depth: self.generation_depth + 1,
            _holder: PhantomData,
        })
    }
}

impl DiscipleshipBaton<FaithfulMen> {
    pub const fn teach_others_also(self) -> DiscipleshipBaton<OthersAlso> {
        DiscipleshipBaton {
            gospel_deposit: self.gospel_deposit,
            generation_depth: self.generation_depth + 1,
            _holder: PhantomData,
        }
    }
}

impl DiscipleshipBaton<OthersAlso> {
    pub const fn is_four_generations_complete(&self) -> bool {
        self.generation_depth == 4
    }
}

/// 2 Tim 2:3-6 - Good soldier, lawful athlete, and hardworking husbandman.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnduranceDiscipline {
    pub soldier_unentangled_in_civilian_affairs: bool,
    pub athlete_strives_lawfully: bool,
    pub husbandman_labors_first: bool,
}

impl EnduranceDiscipline {
    pub const fn crowned_and_fruitful(&self) -> bool {
        self.soldier_unentangled_in_civilian_affairs
            && self.athlete_strives_lawfully
            && self.husbandman_labors_first
    }
}

pub struct Dishonor;
pub struct Honor;

/// 2 Tim 2:20-21 - Purging oneself transforms a vessel into a vessel unto honor,
/// sanctified and meet for the Master's use.
#[derive(Debug, PartialEq, Eq)]
pub struct Vessel<Use> {
    pub owner: &'static str,
    pub meet_for_masters_use: bool,
    _use: PhantomData<Use>,
}

impl Vessel<Dishonor> {
    pub const fn unpurged(owner: &'static str) -> Self {
        Self {
            owner,
            meet_for_masters_use: false,
            _use: PhantomData,
        }
    }

    pub const fn purge_oneself(self) -> Vessel<Honor> {
        Vessel {
            owner: self.owner,
            meet_for_masters_use: true,
            _use: PhantomData,
        }
    }
}

impl Vessel<Honor> {
    pub const fn prepared_unto_every_good_work(&self) -> bool {
        self.meet_for_masters_use
    }
}

// --- Ch 3: All Scripture God-Breathed (`Theopneustos`) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptureUse {
    Doctrine,
    Reproof,
    Correction,
    InstructionInRighteousness,
}

impl ScriptureUse {
    pub const ALL: [Self; 4] = [
        Self::Doctrine,
        Self::Reproof,
        Self::Correction,
        Self::InstructionInRighteousness,
    ];
}

/// 2 Tim 3:16-17 - God-breathed Scripture (`Theopneustos`), profitable for all four
/// formative dimensions so the man of God may be complete and thoroughly furnished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theopneustos {
    pub inspiration: &'static str,
    pub fourfold_profit: [ScriptureUse; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ManOfGod {
    pub has_doctrine: bool,
    pub has_reproof: bool,
    pub has_correction: bool,
    pub has_instruction: bool,
}

impl ManOfGod {
    pub const fn is_thoroughly_furnished(&self) -> bool {
        self.has_doctrine && self.has_reproof && self.has_correction && self.has_instruction
    }
}

impl Theopneustos {
    pub const fn all_scripture() -> Self {
        Self {
            inspiration: "God-breathed (Theopneustos)",
            fourfold_profit: ScriptureUse::ALL,
        }
    }

    pub fn equip_man_of_god(&self, servant: &mut ManOfGod) {
        for profit in self.fourfold_profit {
            match profit {
                ScriptureUse::Doctrine => servant.has_doctrine = true,
                ScriptureUse::Reproof => servant.has_reproof = true,
                ScriptureUse::Correction => servant.has_correction = true,
                ScriptureUse::InstructionInRighteousness => servant.has_instruction = true,
            }
        }
    }
}

// --- Ch 4: Finished Course -> Crown of Righteousness & Final Charge ---

pub struct Running;
pub struct FightFought;
pub struct CourseFinished;
pub struct FaithKept;

/// 2 Tim 4:7-8 - Typestate race progression:
/// `Running -> FightFought -> CourseFinished -> FaithKept -> CrownOfRighteousness`.
///
/// Attempting to claim the Crown of Righteousness before finishing the course fails to compile:
/// ```compile_fail
/// use bible_epistles::second_timothy::ApostleRace;
///
/// let in_progress = ApostleRace::start("Paul");
/// let _premature_crown = in_progress.receive_crown_of_righteousness();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ApostleRace<Stage> {
    pub runner: &'static str,
    pub fought_good_fight: bool,
    pub finished_course: bool,
    pub kept_faith: bool,
    _stage: PhantomData<Stage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrownOfRighteousness {
    pub recipient: &'static str,
    pub awarded_by: &'static str,
    pub also_for_all_who_love_his_appearing: bool,
}

impl ApostleRace<Running> {
    pub const fn start(runner: &'static str) -> Self {
        Self {
            runner,
            fought_good_fight: false,
            finished_course: false,
            kept_faith: false,
            _stage: PhantomData,
        }
    }

    pub const fn fight_good_fight(self) -> ApostleRace<FightFought> {
        ApostleRace {
            runner: self.runner,
            fought_good_fight: true,
            finished_course: self.finished_course,
            kept_faith: self.kept_faith,
            _stage: PhantomData,
        }
    }
}

impl ApostleRace<FightFought> {
    pub const fn finish_course(self) -> ApostleRace<CourseFinished> {
        ApostleRace {
            runner: self.runner,
            fought_good_fight: self.fought_good_fight,
            finished_course: true,
            kept_faith: self.kept_faith,
            _stage: PhantomData,
        }
    }
}

impl ApostleRace<CourseFinished> {
    pub const fn keep_the_faith(self) -> ApostleRace<FaithKept> {
        ApostleRace {
            runner: self.runner,
            fought_good_fight: self.fought_good_fight,
            finished_course: self.finished_course,
            kept_faith: true,
            _stage: PhantomData,
        }
    }
}

impl ApostleRace<FaithKept> {
    /// 2 Tim 4:8 - Laid up by the Lord, the righteous Judge, at that day.
    pub const fn receive_crown_of_righteousness(self) -> CrownOfRighteousness {
        CrownOfRighteousness {
            recipient: self.runner,
            awarded_by: "The Lord, the righteous Judge",
            also_for_all_who_love_his_appearing: true,
        }
    }
}

/// 2 Tim 4:10-13 - Final prison companions and Troas parcel (cloak, books, parchments).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalPrisonLog {
    pub luke_alone_with_paul: bool,
    pub mark_profitable_for_ministry: bool,
    pub demas_loved_present_world: bool,
    pub bring_cloak_books_parchments: bool,
}

pub fn execute() -> BookWitness {
    let heritage = UnfeignedFaithHeritage::timothys_heritage();
    let spirit = GodGivenSpirit::try_from(SpiritCandidate::SpiritOfPowerLoveSoundMind);
    let ch1_ok = heritage.grandmother == "Lois"
        && heritage.mother == "Eunice"
        && heritage.gift_stirred_up
        && spirit.is_ok_and(|s| s.is_complete_triad())
        && GodGivenSpirit::try_from(SpiritCandidate::SpiritOfFear).is_err()
        && SPIRIT_OF_POWER_VERSE.contains("sound mind");

    let baton = DiscipleshipBaton::<Paul>::heard_among_many_witnesses("Sound words in Christ")
        .entrust_to_timothy()
        .commit_to_faithful_men(true, true)
        .map(DiscipleshipBaton::teach_others_also);
    let discipline = EnduranceDiscipline {
        soldier_unentangled_in_civilian_affairs: true,
        athlete_strives_lawfully: true,
        husbandman_labors_first: true,
    };
    let vessel = Vessel::<Dishonor>::unpurged("Master").purge_oneself();
    let ch2_ok = baton.is_ok_and(|b| b.is_four_generations_complete())
        && discipline.crowned_and_fruitful()
        && vessel.prepared_unto_every_good_work();

    let scripture = Theopneustos::all_scripture();
    let mut servant = ManOfGod::default();
    scripture.equip_man_of_god(&mut servant);
    let ch3_ok = servant.is_thoroughly_furnished()
        && scripture.fourfold_profit == ScriptureUse::ALL
        && ALL_SCRIPTURE_BREATHED.contains("instruction in righteousness");

    let crown = ApostleRace::start("Paul")
        .fight_good_fight()
        .finish_course()
        .keep_the_faith()
        .receive_crown_of_righteousness();
    let log = FinalPrisonLog {
        luke_alone_with_paul: true,
        mark_profitable_for_ministry: true,
        demas_loved_present_world: true,
        bring_cloak_books_parchments: true,
    };
    let ch4_ok = crown.recipient == "Paul"
        && crown.also_for_all_who_love_his_appearing
        && log.luke_alone_with_paul
        && log.mark_profitable_for_ministry
        && log.demas_loved_present_world
        && log.bring_cloak_books_parchments
        && FINISHED_COURSE_DECLARATION.contains("kept the faith");

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_ok && ch2_ok && ch3_ok && ch4_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_timothy_witness_and_four_generation_chain() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let gen1 = DiscipleshipBaton::<Paul>::heard_among_many_witnesses("Gospel");
        amen!(gen1.generation_depth, 1);
        let gen2 = gen1.entrust_to_timothy();
        amen!(gen2.generation_depth, 2);
        let gen3 = gen2
            .commit_to_faithful_men(true, true)
            .expect("faithful and able to teach");
        amen!(gen3.generation_depth, 3);
        let gen4 = gen3.teach_others_also();
        amen!(gen4.generation_depth, 4);
        amen!(gen4.is_four_generations_complete());
    }

    #[test]
    fn spirit_of_fear_unfaithful_men_and_scripture_edge_cases() {
        amen!(GodGivenSpirit::try_from(SpiritCandidate::SpiritOfFear).is_err());
        let rejected = DiscipleshipBaton::<Paul>::heard_among_many_witnesses("Gospel")
            .entrust_to_timothy()
            .commit_to_faithful_men(true, false);
        amen!(rejected.is_err());
        amen!(!ManOfGod::default().is_thoroughly_furnished());
        let unlawful = EnduranceDiscipline {
            soldier_unentangled_in_civilian_affairs: true,
            athlete_strives_lawfully: false,
            husbandman_labors_first: true,
        };
        amen!(!unlawful.crowned_and_fruitful());
    }
}
