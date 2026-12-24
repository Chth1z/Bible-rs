//! # Book 53: 2 Thessalonians (3 Chapters)
//!
//! Growing faith and righteous recompense amid persecution (Ch 1), standing fast against
//! forged letters claiming the Day of Christ has already come, the Restrainer typestate
//! holding back the Man of Lawlessness until he is unveiled and consumed by the breath
//! of the Lord's mouth (Ch 2), the Ch 3:10 work invariant ("if any would not work,
//! neither should he eat"), and Paul's handwritten authentication token
//! (`verify_paul_signature`, Ch 3:17).

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 53;
pub const NAME: &str = "2 Thessalonians";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Restrainer typestate / Move-consumed ManOfLawlessness / Work invariant Result / Handwritten signature token";

pub const PAUL_HANDWRITTEN_TOKEN: &str =
    "The salutation of Paul with mine own hand, which is the token in every epistle: so I write.";
pub const WORK_INVARIANT_MAXIM: &str = "If any would not work, neither should he eat";
pub const STAND_FAST_CHARGE: &str = "Stand fast, and hold the traditions which ye have been taught";

// --- Ch 1: Growing Faith Amid Persecution & Righteous Judgment ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralStanding {
    TroubledSaint,
    TroublerWhoRejectsGospel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThessalonicaRecord {
    pub faith_exceedingly_grows: bool,
    pub mutual_charity_abounds: bool,
    pub persecutions_endured: u32,
}

impl ThessalonicaRecord {
    pub const fn endure_persecution(&mut self) {
        self.persecutions_endured += 1;
        self.faith_exceedingly_grows = true;
        self.mutual_charity_abounds = true;
    }

    pub const fn counted_worthy_of_kingdom(&self) -> bool {
        self.faith_exceedingly_grows && self.mutual_charity_abounds && self.persecutions_endured > 0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RighteousRecompense {
    pub saints_given_rest: usize,
    pub troublers_recompensed: usize,
    pub christ_glorified_in_saints: bool,
}

/// 2 Thess 1:6-10 - God's righteous judgment grants rest to the afflicted and recompense to troublers.
pub fn execute_righteous_judgment(persons: &[MoralStanding]) -> RighteousRecompense {
    let mut saints_given_rest = 0;
    let mut troublers_recompensed = 0;
    for standing in persons {
        match standing {
            MoralStanding::TroubledSaint => saints_given_rest += 1,
            MoralStanding::TroublerWhoRejectsGospel => troublers_recompensed += 1,
        }
    }
    RighteousRecompense {
        saints_given_rest,
        troublers_recompensed,
        christ_glorified_in_saints: saints_given_rest > 0,
    }
}

// --- Ch 2: Forged Letter Guard, Restrainer Typestate & Man of Lawlessness ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RumorChannel {
    SpiritClaim,
    SpokenWord,
    ForgedLetterAsFromUs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrematureDayClaim {
    pub channel: RumorChannel,
    pub falling_away_occurred: bool,
    pub lawless_one_revealed: bool,
}

/// 2 Thess 2:1-3 - Do not be shaken by any spirit, word, or forged letter claiming the Day
/// of Christ is already at hand before the apostasy and unveiling of the Man of Lawlessness.
pub const fn verify_day_of_christ_claim(
    claim: PrematureDayClaim,
) -> Result<&'static str, &'static str> {
    if matches!(claim.channel, RumorChannel::ForgedLetterAsFromUs) {
        return Err("2 Thess 2:2 - Rejected forged letter pretending to be from Paul");
    }
    if !claim.falling_away_occurred || !claim.lawless_one_revealed {
        return Err("2 Thess 2:3 - That day shall not come except there come a falling away first");
    }
    Ok("Day of Christ sequence attested")
}

pub struct Restraining;
pub struct TakenOutOfWay;

/// 2 Thess 2:6-7 - The Restrainer holds back the unveiling of the Man of Lawlessness.
#[derive(Debug, PartialEq, Eq)]
pub struct Restrainer<State> {
    _state: PhantomData<State>,
}

/// 2 Thess 2:3-8 - Non-`Copy`, non-`Clone` Man of Sin / Son of Perdition.
/// Can ONLY be revealed once `Restrainer<Restraining>` steps out of the way, and is
/// permanently consumed by value in [`slay_with_breath_of_mouth`].
#[derive(Debug, PartialEq, Eq)]
pub struct ManOfLawlessness {
    pub exalts_above_all_called_god: bool,
    pub lying_wonders: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LawlessnessConsumed {
    pub slain_by: &'static str,
    pub destroyed_by: &'static str,
    pub deception_ended: bool,
}

impl Restrainer<Restraining> {
    pub const fn active() -> Self {
        Self {
            _state: PhantomData,
        }
    }

    pub const fn is_holding_back(&self) -> bool {
        true
    }

    /// 2 Thess 2:7-8 - Only when he who now letteth is taken out of the way is that Wicked revealed.
    pub const fn step_out_of_the_way(self) -> (Restrainer<TakenOutOfWay>, ManOfLawlessness) {
        let Self { _state: _ } = self;
        (
            Restrainer {
                _state: PhantomData,
            },
            ManOfLawlessness {
                exalts_above_all_called_god: true,
                lying_wonders: true,
            },
        )
    }
}

impl Restrainer<TakenOutOfWay> {
    pub const fn is_holding_back(&self) -> bool {
        false
    }
}

/// 2 Thess 2:8 - "Whom the Lord shall consume with the spirit of his mouth, and shall
/// destroy with the brightness of his coming."
pub const fn slay_with_breath_of_mouth(lawless_one: ManOfLawlessness) -> LawlessnessConsumed {
    let ManOfLawlessness {
        exalts_above_all_called_god,
        lying_wonders,
    } = lawless_one;
    LawlessnessConsumed {
        slain_by: "Breath of the Lord's mouth",
        destroyed_by: "Brightness of His coming",
        deception_ended: exalts_above_all_called_god && lying_wonders,
    }
}

// --- Ch 3: Work Invariant & Paul's Handwritten Authentication Token ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkPosture {
    WorkingQuietly,
    RefusingToWork,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunityMember {
    pub name: &'static str,
    pub posture: WorkPosture,
    pub busybody: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnBread {
    pub recipient: &'static str,
    pub earned_in_quietness: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkInvariantViolation {
    UnwillingToWork,
    WalkingDisorderlyAsBusybody,
}

/// 2 Thess 3:10-12 - "If any would not work, neither should he eat."
/// Commands quiet labor so each eats their own bread; disorderly brothers are admonished
/// as brothers, never counted as enemies (3:15).
pub const fn distribute_daily_bread(
    member: &CommunityMember,
) -> Result<OwnBread, WorkInvariantViolation> {
    if matches!(member.posture, WorkPosture::RefusingToWork) {
        return Err(WorkInvariantViolation::UnwillingToWork);
    }
    if member.busybody {
        return Err(WorkInvariantViolation::WalkingDisorderlyAsBusybody);
    }
    Ok(OwnBread {
        recipient: member.name,
        earned_in_quietness: true,
    })
}

/// 2 Thess 3:15 - Withdraw from disorderly conduct while still admonishing as a brother.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrotherlyAdmonition {
    pub target: &'static str,
    pub counted_as_enemy: bool,
    pub admonished_as_brother: bool,
}

pub const fn admonish_disorderly(member: &CommunityMember) -> BrotherlyAdmonition {
    BrotherlyAdmonition {
        target: member.name,
        counted_as_enemy: false,
        admonished_as_brother: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EpistleCandidate {
    pub claimed_author: &'static str,
    pub body: &'static str,
    pub closing_salutation: Option<&'static str>,
    pub handwritten_by_paul: bool,
}

/// An epistle verified by Paul's personal handwritten token (2 Thess 3:17).
/// Private fields prevent constructing a forged authentic letter directly.
///
/// ```compile_fail
/// use bible_epistles::second_thessalonians::AuthenticatedEpistle;
///
/// let _forged = AuthenticatedEpistle {
///     author: "Paul",
///     body: "The day of Christ is already past",
///     token: "forged",
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthenticatedEpistle {
    author: &'static str,
    body: &'static str,
    token: &'static str,
}

impl AuthenticatedEpistle {
    pub const fn author(&self) -> &'static str {
        self.author
    }
    pub const fn body(&self) -> &'static str {
        self.body
    }
    pub const fn token(&self) -> &'static str {
        self.token
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgedEpistleError {
    WrongAuthorClaim,
    MissingSalutation,
    NotPaulsHandwriting,
    TokenMismatch,
}

/// 2 Thess 3:17 - Verifies Paul's handwritten authentication token ("the token in every epistle").
pub fn verify_paul_signature(
    candidate: EpistleCandidate,
) -> Result<AuthenticatedEpistle, ForgedEpistleError> {
    if candidate.claimed_author != "Paul" {
        return Err(ForgedEpistleError::WrongAuthorClaim);
    }
    let Some(salutation) = candidate.closing_salutation else {
        return Err(ForgedEpistleError::MissingSalutation);
    };
    if !candidate.handwritten_by_paul {
        return Err(ForgedEpistleError::NotPaulsHandwriting);
    }
    if salutation != PAUL_HANDWRITTEN_TOKEN {
        return Err(ForgedEpistleError::TokenMismatch);
    }
    Ok(AuthenticatedEpistle {
        author: candidate.claimed_author,
        body: candidate.body,
        token: salutation,
    })
}

pub fn execute() -> BookWitness {
    let mut church = ThessalonicaRecord {
        faith_exceedingly_grows: false,
        mutual_charity_abounds: false,
        persecutions_endured: 0,
    };
    church.endure_persecution();
    let recompense = execute_righteous_judgment(&[
        MoralStanding::TroubledSaint,
        MoralStanding::TroubledSaint,
        MoralStanding::TroublerWhoRejectsGospel,
    ]);
    let ch1_ok = church.counted_worthy_of_kingdom()
        && recompense.saints_given_rest == 2
        && recompense.troublers_recompensed == 1
        && recompense.christ_glorified_in_saints;

    let forged_rumor = PrematureDayClaim {
        channel: RumorChannel::ForgedLetterAsFromUs,
        falling_away_occurred: true,
        lawless_one_revealed: true,
    };
    let early_rumor = PrematureDayClaim {
        channel: RumorChannel::SpokenWord,
        falling_away_occurred: false,
        lawless_one_revealed: false,
    };
    let restrainer = Restrainer::active();
    let was_holding = restrainer.is_holding_back();
    let (removed, lawless_one) = restrainer.step_out_of_the_way();
    let consumed = slay_with_breath_of_mouth(lawless_one);
    let ch2_ok = verify_day_of_christ_claim(forged_rumor).is_err()
        && verify_day_of_christ_claim(early_rumor).is_err()
        && was_holding
        && !removed.is_holding_back()
        && consumed.deception_ended
        && consumed.slain_by.contains("Breath")
        && STAND_FAST_CHARGE.contains("Stand fast");

    let worker = CommunityMember {
        name: "Aristarchus",
        posture: WorkPosture::WorkingQuietly,
        busybody: false,
    };
    let idler = CommunityMember {
        name: "DisorderlyIdler",
        posture: WorkPosture::RefusingToWork,
        busybody: true,
    };
    let bread = distribute_daily_bread(&worker);
    let denied = distribute_daily_bread(&idler);
    let admonition = admonish_disorderly(&idler);
    let genuine = verify_paul_signature(EpistleCandidate {
        claimed_author: "Paul",
        body: STAND_FAST_CHARGE,
        closing_salutation: Some(PAUL_HANDWRITTEN_TOKEN),
        handwritten_by_paul: true,
    });
    let counterfeit = verify_paul_signature(EpistleCandidate {
        claimed_author: "Paul",
        body: "Shaking rumor",
        closing_salutation: Some(PAUL_HANDWRITTEN_TOKEN),
        handwritten_by_paul: false,
    });
    let ch3_ok = bread.is_ok_and(|b| b.earned_in_quietness && b.recipient == "Aristarchus")
        && denied == Err(WorkInvariantViolation::UnwillingToWork)
        && !admonition.counted_as_enemy
        && admonition.admonished_as_brother
        && genuine.is_ok_and(|e| e.author() == "Paul" && e.token() == PAUL_HANDWRITTEN_TOKEN)
        && counterfeit == Err(ForgedEpistleError::NotPaulsHandwriting)
        && WORK_INVARIANT_MAXIM.contains("neither should he eat");

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, ch1_ok && ch2_ok && ch3_ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn second_thessalonians_witness_and_signature_verification() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let valid = verify_paul_signature(EpistleCandidate {
            claimed_author: "Paul",
            body: "The Lord is faithful",
            closing_salutation: Some(PAUL_HANDWRITTEN_TOKEN),
            handwritten_by_paul: true,
        })
        .expect("authentic pauline signature");
        amen!(valid.author(), "Paul");
        amen!(valid.body(), "The Lord is faithful");

        amen!(
            verify_paul_signature(EpistleCandidate {
                claimed_author: "Impostor",
                body: "Fake",
                closing_salutation: Some(PAUL_HANDWRITTEN_TOKEN),
                handwritten_by_paul: true,
            }),
            Err(ForgedEpistleError::WrongAuthorClaim)
        );
        amen!(
            verify_paul_signature(EpistleCandidate {
                claimed_author: "Paul",
                body: "Unsigned",
                closing_salutation: None,
                handwritten_by_paul: true,
            }),
            Err(ForgedEpistleError::MissingSalutation)
        );
        amen!(
            verify_paul_signature(EpistleCandidate {
                claimed_author: "Paul",
                body: "Wrong token",
                closing_salutation: Some("Greetings from someone else"),
                handwritten_by_paul: true,
            }),
            Err(ForgedEpistleError::TokenMismatch)
        );
    }

    #[test]
    fn work_invariant_and_restrainer_edge_cases() {
        let busybody = CommunityMember {
            name: "Meddler",
            posture: WorkPosture::WorkingQuietly,
            busybody: true,
        };
        amen!(
            distribute_daily_bread(&busybody),
            Err(WorkInvariantViolation::WalkingDisorderlyAsBusybody)
        );

        let valid_day = PrematureDayClaim {
            channel: RumorChannel::SpiritClaim,
            falling_away_occurred: true,
            lawless_one_revealed: true,
        };
        amen!(verify_day_of_christ_claim(valid_day).is_ok());

        let (removed, lawless) = Restrainer::active().step_out_of_the_way();
        amen!(!removed.is_holding_back());
        let defeated = slay_with_breath_of_mouth(lawless);
        amen!(defeated.deception_ended);
        amen!(defeated.destroyed_by, "Brightness of His coming");
        amen!(
            execute_righteous_judgment(&[MoralStanding::TroubledSaint]).saints_given_rest,
            1
        );
    }
}
