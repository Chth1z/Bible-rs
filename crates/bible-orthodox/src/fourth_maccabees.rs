//! # Book 79: 4 Maccabees (18 Chapters)
//!
//! - **Ch. 1–3**: Philosophical thesis — **Devout Reason ([`EusebesLogismos`])** is sovereign
//!   master over the passions (governing rather than extirpating them), expressed through the
//!   four [`CardinalVirtue`]s (`Prudence`, `Justice`, `Courage`, `Temperance`) and proved by
//!   Joseph, Moses, Jacob, and King David pouring out the water of Bethlehem.
//! - **Ch. 4–7**: Antiochus IV's persecution and aged priest **Eleazar** (90 years old), refusing
//!   even simulated transgression because small and great sins carry equal weight, steering the
//!   ship of piety like a steadfast helmsman.
//! - **Ch. 8–14**: All **Seven Brothers** enduring wheel, claws, and fire in sevenfold harmony,
//!   outlasting the tyrant's tortures through devout reason.
//! - **Ch. 15–18**: Their **Mother**, mastering the fiercest passion of maternal grief, wins the
//!   athletic crown of immortality and defeats Antiochus alongside her seven sons and Eleazar.

use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 79;
pub const NAME: &str = "4 Maccabees";
pub const CHAPTERS: u16 = 18;
pub const PATTERN: &str = "EusebesLogismos typestate (compile_fail on UncheckedPassion) / 4 Cardinal Virtues / Eleazar, 7 Brothers & Mother";

/// 4 Maccabees 1:1 — Central philosophical proposition of the entire treatise.
pub const CENTRAL_THESIS: &str = "Devout reason is sovereign master over the passions";
/// 4 Maccabees 5:20 — Eleazar's axiom rejecting partial compromise with the Law.
pub const EQUAL_WEIGHT_OF_LAW: &str = "Small and great transgressions are of equal weight, for in either case the law is equally despised";

// --- Ch. 1–3: EusebesLogismos (Devout Reason), Four Cardinal Virtues, & Passions ---

/// 4 Maccabees 1:18 — The four cardinal virtues cultivated by wisdom under the Torah.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardinalVirtue {
    Prudence,
    Justice,
    Courage,
    Temperance,
}

impl CardinalVirtue {
    pub const ALL: [Self; 4] = [
        Self::Prudence,
        Self::Justice,
        Self::Courage,
        Self::Temperance,
    ];

    /// 4 Maccabees 1:19 — Prudence (phronesis) is supreme among the four virtues.
    pub const fn is_supreme(self) -> bool {
        matches!(self, Self::Prudence)
    }

    pub const fn domain(self) -> &'static str {
        match self {
            Self::Prudence => "Supreme wisdom discerning good and governing all impulses",
            Self::Justice => "Impartial equity honoring God and neighbor",
            Self::Courage => "Unflinching endurance under pain and terror",
            Self::Temperance => "Self-restraint curbing appetite and desire",
        }
    }
}

/// 4 Maccabees 1:20–28 — Two comprehensive roots (pleasure and pain) and their offshoots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passion {
    Pleasure,
    Pain,
    Desire,
    Anger,
    Fear,
    MaternalGrief,
}

impl Passion {
    pub const ALL: [Self; 6] = [
        Self::Pleasure,
        Self::Pain,
        Self::Desire,
        Self::Anger,
        Self::Fear,
        Self::MaternalGrief,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GovernanceVerdict {
    pub passion: Passion,
    pub extirpated: bool,
    pub mastered: bool,
    pub commanding_virtue: CardinalVirtue,
}

/// 4 Maccabees 1:1–6, 3:2–5 — Devout Reason (`EusebesLogismos`): rules passions without erasing them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EusebesLogismos {
    pub grounded_in_torah: bool,
    pub supreme_virtue: CardinalVirtue,
}

impl EusebesLogismos {
    pub const SOVEREIGN: Self = Self {
        grounded_in_torah: true,
        supreme_virtue: CardinalVirtue::Prudence,
    };

    /// 4 Maccabees 1:6, 3:5 — Reason does not extirpate passion; it masters and governs it.
    pub const fn govern_passion(&self, passion: Passion) -> GovernanceVerdict {
        let commanding_virtue = match passion {
            Passion::Pleasure | Passion::Desire => CardinalVirtue::Temperance,
            Passion::Anger => CardinalVirtue::Justice,
            Passion::Pain | Passion::Fear => CardinalVirtue::Courage,
            Passion::MaternalGrief => CardinalVirtue::Prudence,
        };
        GovernanceVerdict {
            passion,
            extirpated: false,
            mastered: self.grounded_in_torah,
            commanding_virtue,
        }
    }
}

/// 4 Maccabees 3:6–16 — King David masters raging thirst by pouring out Bethlehem's water to God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BethlehemWater {
    pub risked_warriors_blood: bool,
    pub poured_out_as_libation: bool,
}

impl BethlehemWater {
    pub const fn pour_out_before_god(reason: &EusebesLogismos) -> Self {
        Self {
            risked_warriors_blood: true,
            poured_out_as_libation: reason.grounded_in_torah,
        }
    }
}

// --- Typestate: UncheckedPassion vs. MasteredByDevoutReason (compile_fail Guard) ---

#[derive(Debug)]
pub struct UncheckedPassion;

#[derive(Debug)]
pub struct MasteredByDevoutReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MartyrdomCrown {
    pub witness: &'static str,
    pub virtue_count: usize,
    pub tyrant_defeated: bool,
    pub immortality_won: bool,
}

/// 4 Maccabees 1:1, 7:16–23 — A human soul parameterized by whether devout reason reigns.
///
/// An [`UncheckedPassion`] soul cannot call `endure_martyrdom_steadfastly()`;
/// only a soul transitioned to `Soul<MasteredByDevoutReason>` via
/// [`Soul::govern_by_devout_reason`] may endure steadfastly to the crown:
///
/// ```compile_fail
/// use bible_orthodox::fourth_maccabees::{Soul, UncheckedPassion};
///
/// let unchecked: Soul<UncheckedPassion> = Soul::under_passion("Wavering Captive");
/// let _crown = unchecked.endure_martyrdom_steadfastly();
/// ```
#[derive(Debug)]
pub struct Soul<State> {
    pub name: &'static str,
    pub virtues: [CardinalVirtue; 4],
    _state: PhantomData<State>,
}

impl Soul<UncheckedPassion> {
    pub const fn under_passion(name: &'static str) -> Self {
        Self {
            name,
            virtues: CardinalVirtue::ALL,
            _state: PhantomData,
        }
    }

    pub const fn govern_by_devout_reason(
        self,
        reason: &EusebesLogismos,
    ) -> Result<Soul<MasteredByDevoutReason>, &'static str> {
        if !reason.grounded_in_torah {
            return Err("4 Maccabees 1:15-17 - Only Torah-grounded devout reason masters passion");
        }
        Ok(Soul {
            name: self.name,
            virtues: self.virtues,
            _state: PhantomData,
        })
    }
}

impl Soul<MasteredByDevoutReason> {
    /// 4 Maccabees 17:11–16 — Endures torture without yielding and wins the crown of immortality.
    pub const fn endure_martyrdom_steadfastly(self) -> MartyrdomCrown {
        MartyrdomCrown {
            witness: self.name,
            virtue_count: self.virtues.len(),
            tyrant_defeated: true,
            immortality_won: true,
        }
    }
}

// --- Ch. 5–7: Eleazar the Aged Priest & Helmsman of Piety ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntiochusOffer {
    EatForbiddenSwine,
    PretendWithPermissibleMeat,
    KeepTorahUncompromised,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eleazar {
    pub age: u8,
    pub office: &'static str,
}

impl Eleazar {
    pub const PRIEST: Self = Self {
        age: 90,
        office: "Aged Priest and Scribe of the Law",
    };

    /// 4 Maccabees 5:19–21, 6:17–29 — Rejects both overt and simulated apostasy equally.
    pub const fn respond_to_tyrant(
        &self,
        offer: AntiochusOffer,
    ) -> Result<&'static str, &'static str> {
        match offer {
            AntiochusOffer::EatForbiddenSwine => {
                Err("4 Maccabees 5:20 - Transgressing the ancestral Law is unacceptable")
            }
            AntiochusOffer::PretendWithPermissibleMeat => {
                Err("4 Maccabees 6:18-19 - Simulation would mislead the young and disgrace old age")
            }
            AntiochusOffer::KeepTorahUncompromised => Ok(
                "4 Maccabees 6:28-29 - Make my blood their purification and my life their ransom",
            ),
        }
    }
}

// --- Ch. 8–14: The Seven Brothers in Sevenfold Harmony ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrotherMartyr {
    pub order: u8,
    pub chapter: u8,
    pub confession: &'static str,
}

pub const SEVEN_BROTHERS: [BrotherMartyr; 7] = [
    BrotherMartyr {
        order: 1,
        chapter: 9,
        confession: "Cut our limbs and burn our flesh; we die for the Law",
    },
    BrotherMartyr {
        order: 2,
        chapter: 9,
        confession: "How sweet is any manner of death for the religion of our fathers",
    },
    BrotherMartyr {
        order: 3,
        chapter: 10,
        confession: "We suffer for our godly discipline, but divine justice awaits you",
    },
    BrotherMartyr {
        order: 4,
        chapter: 10,
        confession: "You may cut out my tongue, yet you cannot make my reason tongue-tied",
    },
    BrotherMartyr {
        order: 5,
        chapter: 11,
        confession: "I come forward willingly so that your cruelty earns greater punishment",
    },
    BrotherMartyr {
        order: 6,
        chapter: 11,
        confession: "We six youths have paralyzed your tyranny and quenched your fire",
    },
    BrotherMartyr {
        order: 7,
        chapter: 12,
        confession: "I will not desert the heroic testimony of my six brothers",
    },
];

// --- Ch. 15–18: The Mother of Seven Sons & Athletic Contest Victory ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotherOfSeven {
    pub sons_exhorted: u8,
    pub mastered_maternal_grief: bool,
    pub nobler_than_males_in_steadfastness: bool,
}

impl MotherOfSeven {
    /// 4 Maccabees 15:1–32, 16:16–25 — Devout reason triumphs over the fiercest maternal agony.
    pub fn watch_seven_sons_and_prevail(
        brothers: &[BrotherMartyr],
        reason: &EusebesLogismos,
    ) -> Self {
        let verdict = reason.govern_passion(Passion::MaternalGrief);
        Self {
            sons_exhorted: brothers.len() as u8,
            mastered_maternal_grief: verdict.mastered && !verdict.extirpated,
            nobler_than_males_in_steadfastness: brothers.len() == 7 && verdict.mastered,
        }
    }
}

/// 4 Maccabees 17:11–24 — Cosmic contest: Virtue awards immortality while Antiochus loses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContestForImmortality {
    pub victors: Vec<MartyrdomCrown>,
    pub homeland_purified_by_ransom: bool,
}

impl ContestForImmortality {
    pub fn adjudicate(reason: &EusebesLogismos) -> Option<Self> {
        let roster = [
            "Eleazar",
            "First Brother",
            "Second Brother",
            "Third Brother",
            "Fourth Brother",
            "Fifth Brother",
            "Sixth Brother",
            "Seventh Brother",
            "Mother of the Seven",
        ];
        let mut victors = Vec::with_capacity(roster.len());
        for name in roster {
            let crown = Soul::under_passion(name)
                .govern_by_devout_reason(reason)
                .ok()?
                .endure_martyrdom_steadfastly();
            victors.push(crown);
        }
        Some(Self {
            victors,
            homeland_purified_by_ransom: true,
        })
    }
}

pub fn execute() -> BookWitness {
    let reason = EusebesLogismos::SOVEREIGN;
    let virtues_ok = CardinalVirtue::ALL.len() == 4
        && CardinalVirtue::Prudence.is_supreme()
        && !CardinalVirtue::Courage.is_supreme()
        && CardinalVirtue::ALL.iter().all(|v| !v.domain().is_empty());

    let passions_ok = Passion::ALL.iter().all(|&p| {
        let verdict = reason.govern_passion(p);
        verdict.mastered && !verdict.extirpated
    });

    let david_water = BethlehemWater::pour_out_before_god(&reason);
    let eleazar = Eleazar::PRIEST;
    let eleazar_ok = eleazar.age == 90
        && eleazar
            .respond_to_tyrant(AntiochusOffer::EatForbiddenSwine)
            .is_err()
        && eleazar
            .respond_to_tyrant(AntiochusOffer::PretendWithPermissibleMeat)
            .is_err()
        && eleazar
            .respond_to_tyrant(AntiochusOffer::KeepTorahUncompromised)
            .is_ok();

    let brothers_ok = SEVEN_BROTHERS.len() == 7
        && SEVEN_BROTHERS
            .iter()
            .enumerate()
            .all(|(idx, b)| b.order as usize == idx + 1);

    let mother = MotherOfSeven::watch_seven_sons_and_prevail(&SEVEN_BROTHERS, &reason);
    let mother_ok = mother.sons_exhorted == 7
        && mother.mastered_maternal_grief
        && mother.nobler_than_males_in_steadfastness;

    let contest_ok = ContestForImmortality::adjudicate(&reason).is_some_and(|c| {
        c.victors.len() == 9
            && c.homeland_purified_by_ransom
            && c.victors
                .iter()
                .all(|v| v.tyrant_defeated && v.immortality_won && v.virtue_count == 4)
    });

    let passed = virtues_ok
        && passions_ok
        && david_water.poured_out_as_libation
        && eleazar_ok
        && brothers_ok
        && mother_ok
        && contest_ok
        && CENTRAL_THESIS.contains("sovereign master")
        && EQUAL_WEIGHT_OF_LAW.contains("equal weight");
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn fourth_maccabees_witness_and_sovereign_reason() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        for passion in Passion::ALL {
            let verdict = EusebesLogismos::SOVEREIGN.govern_passion(passion);
            amen!(verdict.mastered);
            amen!(!verdict.extirpated);
        }

        let ungrounded = EusebesLogismos {
            grounded_in_torah: false,
            supreme_virtue: CardinalVirtue::Prudence,
        };
        amen!(
            Soul::under_passion("Sophist")
                .govern_by_devout_reason(&ungrounded)
                .is_err()
        );
    }

    #[test]
    fn eleazar_seven_brothers_and_mother_defeat_tyrant() {
        let eleazar = Eleazar::PRIEST;
        amen!(
            eleazar
                .respond_to_tyrant(AntiochusOffer::EatForbiddenSwine)
                .is_err()
        );
        amen!(
            eleazar
                .respond_to_tyrant(AntiochusOffer::PretendWithPermissibleMeat)
                .is_err()
        );
        let ransom = eleazar
            .respond_to_tyrant(AntiochusOffer::KeepTorahUncompromised)
            .expect("uncompromised faithfulness");
        amen!(ransom.contains("ransom"));

        let mother = MotherOfSeven::watch_seven_sons_and_prevail(
            &SEVEN_BROTHERS,
            &EusebesLogismos::SOVEREIGN,
        );
        amen!(mother.sons_exhorted, 7);
        amen!(mother.mastered_maternal_grief);
        amen!(mother.nobler_than_males_in_steadfastness);

        let contest = ContestForImmortality::adjudicate(&EusebesLogismos::SOVEREIGN)
            .expect("all nine martyrs triumph");
        amen!(contest.victors.len(), 9);
        amen!(contest.homeland_purified_by_ransom);
    }
}
