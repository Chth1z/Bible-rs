//! # Book 69: Wisdom of Solomon (19 Chapters)
//!
//! - **Ch. 1–5**: Sealed, immutable [`SoulInGodsHand`] proving Wisdom 3:1 ("The souls of
//!   the righteous are in the hand of God, and no torment shall ever touch them") at
//!   compile time; wicked miscalculation (Ch. 2) contrasted with righteous vindication (Ch. 5).
//! - **Ch. 6–9**: Personified Wisdom's `7 x 3 = 21` canonical attributes
//!   ([`WISDOM_ATTRIBUTES_7X3`]), fivefold glory emanation (Wis 7:25–26), four cardinal
//!   virtues (Wis 8:7), worth above all gold ([`WisdomWorth`]), and Solomon's humble
//!   prayer for throne-side Wisdom ([`solomon_prayer_for_wisdom`]).
//! - **Ch. 10–19**: Wisdom's saving work from Adam to Moses ([`CH10_SAVING_WORK`]) and
//!   the seven cosmic antitheses contrasting Egypt vs. Israel ([`SEVEN_EXODUS_ANTITHESES`]).

use bible_core::BookWitness;
use core::cmp::Ordering;

pub const BOOK_ID: u8 = 69;
pub const NAME: &str = "Wisdom of Solomon";
pub const CHAPTERS: u16 = 19;
pub const PATTERN: &str = "Sealed immutable SoulInGodsHand (compile_fail) / 7x3=21 Wisdom attributes / Solomon's prayer / 7 Exodus antitheses";

/// Wisdom 3:1 — Central promise of righteous immortality.
pub const WISDOM_3_1: &str =
    "The souls of the righteous are in the hand of God, and no torment shall ever touch them.";
/// Wisdom 7:25 — Personified Wisdom's radiance from the Almighty.
pub const PURE_EMANATION: &str = "Pure emanation of the glory of the Almighty";
/// Wisdom 11:20 — Cosmic order governing creation and mercy.
pub const MEASURE_NUMBER_WEIGHT: &str =
    "You have arranged all things by measure and number and weight";

// --- Chapters 1–5: Sealed SoulInGodsHand, Wicked Miscalculation, & Vindication ---

/// Linear (non-`Copy`) righteous soul moved once and forever into [`GodsHand`].
#[derive(Debug, PartialEq, Eq)]
pub struct RighteousSoul {
    pub name: &'static str,
}

impl RighteousSoul {
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
}

/// Earthly torment requiring exclusive mutable access (`&mut T`) to strike a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Torment {
    pub affliction: &'static str,
}

impl Torment {
    pub const fn new(affliction: &'static str) -> Self {
        Self { affliction }
    }
    /// Torment can strike only mutable, unprotected targets; [`SoulInGodsHand`]
    /// never exposes `&mut` or leaves [`GodsHand`].
    pub fn strike<T>(&self, target: &mut T) -> &'static str {
        let _ = target;
        self.affliction
    }
}

/// Mortal flesh visible to the foolish (Wisdom 3:2), mutable under earthly trials.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EarthlyBody {
    pub trials_endured: u32,
}

/// Wisdom 3:1 — "The souls of the righteous are in the hand of God, and no torment
/// shall ever touch them."
///
/// Sealed inside [`GodsHand`] with private fields, `!Copy`, `!Clone`, and zero `&mut` or
/// move-out accessors: no [`Torment`] can ever mutate or extract a righteous soul.
///
/// ```compile_fail
/// use bible_deuterocanon::wisdom_of_solomon::{GodsHand, RighteousSoul, Torment};
///
/// let hand = GodsHand::hold(RighteousSoul::new("Abel"));
/// let soul = hand.soul();
/// let torment = Torment::new("Persecution and death");
/// torment.strike(soul);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct SoulInGodsHand {
    name: &'static str,
    at_peace: bool,
    torment_touched: bool,
}

impl SoulInGodsHand {
    pub const fn name(&self) -> &'static str {
        self.name
    }
    pub const fn is_at_peace(&self) -> bool {
        self.at_peace
    }
    pub const fn torment_touched(&self) -> bool {
        self.torment_touched
    }
    /// Wisdom 3:7 — "In the time of their visitation they will shine forth like sparks."
    pub const fn shines_like_sparks(&self) -> bool {
        self.at_peace && !self.torment_touched
    }
}

/// The Almighty's hand permanently sealing [`SoulInGodsHand`]; exposes only `&SoulInGodsHand`.
#[derive(Debug, PartialEq, Eq)]
pub struct GodsHand {
    inner: SoulInGodsHand,
}

impl GodsHand {
    pub fn hold(soul: RighteousSoul) -> Self {
        Self {
            inner: SoulInGodsHand {
                name: soul.name,
                at_peace: true,
                torment_touched: false,
            },
        }
    }
    pub const fn soul(&self) -> &SoulInGodsHand {
        &self.inner
    }
}

/// Wisdom 1:13 — "God did not make death, and he does not delight in the death of the living."
pub const fn god_created_death() -> bool {
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoralAccount {
    pub claims_might_is_right: bool,
    pub persecutes_righteous: bool,
    pub endures_faithfully: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EternalVindication {
    NumberedAmongSonsOfGod,
    VanishedLikeShadow,
}

/// Wisdom 2 & 5 — Wicked miscalculation vs. final righteous vindication.
pub const fn judge_miscalculation(account: MoralAccount) -> EternalVindication {
    if account.endures_faithfully && !account.claims_might_is_right && !account.persecutes_righteous
    {
        EternalVindication::NumberedAmongSonsOfGod
    } else {
        EternalVindication::VanishedLikeShadow
    }
}

// --- Chapters 6–9: Personified Wisdom (7 x 3 = 21 Attributes) & Solomon's Prayer ---

/// Wisdom 7:22–23 — All 21 (`7 x 3`) attributes of the spirit of Wisdom.
pub const WISDOM_ATTRIBUTES_7X3: [[&str; 3]; 7] = [
    ["Intelligent", "Holy", "Unique"],
    ["Manifold", "Subtle", "Mobile"],
    ["Clear", "Unpolluted", "Distinct"],
    ["Invulnerable", "Loving the good", "Keen"],
    ["Irresistible", "Beneficent", "Humane"],
    ["Steadfast", "Sure", "Free from anxiety"],
    ["All-powerful", "Overseeing all", "Penetrating all spirits"],
];

const _: () = {
    if WISDOM_ATTRIBUTES_7X3.len() * WISDOM_ATTRIBUTES_7X3[0].len() != 21 {
        panic!("Wisdom 7:22-23 must declare 7 x 3 = 21 attributes");
    }
};

pub const fn wisdom_attribute_count() -> usize {
    WISDOM_ATTRIBUTES_7X3.len() * WISDOM_ATTRIBUTES_7X3[0].len()
}

/// Wisdom 7:25–26 — Fivefold radiance of personified Wisdom.
pub const FIVEFOLD_GLORY_EMANATION: [&str; 5] = [
    "Breath of the power of God",
    PURE_EMANATION,
    "Reflection of eternal light",
    "Spotless mirror of the working of God",
    "Image of his goodness",
];

/// Wisdom 8:7 — The four cardinal virtues taught by Wisdom.
pub const FOUR_CARDINAL_VIRTUES: [&str; 4] = ["Self-control", "Prudence", "Justice", "Courage"];

/// Wisdom 7:8–10 — Custom `Ord` proving Wisdom outranks every measure of gold and scepters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WisdomWorth {
    SceptersAndGold(u64),
    LadyWisdom,
}

impl Ord for WisdomWorth {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::LadyWisdom, Self::LadyWisdom) => Ordering::Equal,
            (Self::LadyWisdom, Self::SceptersAndGold(_)) => Ordering::Greater,
            (Self::SceptersAndGold(_), Self::LadyWisdom) => Ordering::Less,
            (Self::SceptersAndGold(a), Self::SceptersAndGold(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for WisdomWorth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MortalKing {
    pub name: &'static str,
    pub confesses_mortal_frailty: bool,
    pub petitions_throne_wisdom: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThroneWisdomGrant {
    pub recipient: &'static str,
    pub holy_spirit_from_on_high: bool,
    pub orders_all_things_well: bool,
    pub cardinal_virtues: &'static [&'static str],
}

/// Wisdom 9:1–18 — Solomon's prayer for Wisdom sitting beside God's throne.
pub const fn solomon_prayer_for_wisdom(
    king: MortalKing,
) -> Result<ThroneWisdomGrant, &'static str> {
    if !king.confesses_mortal_frailty || !king.petitions_throne_wisdom {
        return Err("Wisdom 9:4-17 - Only humble petition receives Wisdom and the Holy Spirit");
    }
    Ok(ThroneWisdomGrant {
        recipient: king.name,
        holy_spirit_from_on_high: true,
        orders_all_things_well: true,
        cardinal_virtues: &FOUR_CARDINAL_VIRTUES,
    })
}

// --- Chapters 10–19: Saving Work from Adam to Exodus & 7 Antitheses ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatriarchalRescue {
    pub poetic_title: &'static str,
    pub figure: &'static str,
    pub deliverance: &'static str,
}

/// Wisdom 10:1–21 — Wisdom's saving work across seven righteous generations from Adam to Moses.
pub const CH10_SAVING_WORK: [PatriarchalRescue; 7] = [
    PatriarchalRescue {
        poetic_title: "First-formed father of the world",
        figure: "Adam",
        deliverance: "Delivered from transgression to rule all things",
    },
    PatriarchalRescue {
        poetic_title: "Righteous man in paltry wood",
        figure: "Noah",
        deliverance: "Steered safely through the Flood",
    },
    PatriarchalRescue {
        poetic_title: "Righteous man preserved blameless",
        figure: "Abraham",
        deliverance: "Kept strong above compassion for his child",
    },
    PatriarchalRescue {
        poetic_title: "Righteous man fleeing descending fire",
        figure: "Lot",
        deliverance: "Rescued from the burning Five Cities",
    },
    PatriarchalRescue {
        poetic_title: "Righteous fugitive shown God's kingdom",
        figure: "Jacob",
        deliverance: "Granted victory in an arduous contest",
    },
    PatriarchalRescue {
        poetic_title: "Righteous man sold into a dungeon",
        figure: "Joseph",
        deliverance: "Brought the scepter of a kingdom",
    },
    PatriarchalRescue {
        poetic_title: "Holy people led through deep waters",
        figure: "Moses and Israel",
        deliverance: "Guided by a flame of stars through the Red Sea",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExodusAntithesis {
    pub index: u8,
    pub reference: &'static str,
    pub egypt_judgment: &'static str,
    pub israel_salvation: &'static str,
}

/// Wisdom 11–19 — Seven antitheses: by what Egypt was punished, Israel was saved (Wis 11:5).
pub const SEVEN_EXODUS_ANTITHESES: [ExodusAntithesis; 7] = [
    ExodusAntithesis {
        index: 1,
        reference: "Wis 11:4-14",
        egypt_judgment: "Nile defiled with foul blood",
        israel_salvation: "Fresh water from flinty rock",
    },
    ExodusAntithesis {
        index: 2,
        reference: "Wis 16:1-4",
        egypt_judgment: "Frogs and vermin ruining appetite",
        israel_salvation: "Delicate quails in the wilderness",
    },
    ExodusAntithesis {
        index: 3,
        reference: "Wis 16:5-14",
        egypt_judgment: "Fatal bites of locusts and flies",
        israel_salvation: "Healed by turning to the bronze sign of salvation",
    },
    ExodusAntithesis {
        index: 4,
        reference: "Wis 16:15-29",
        egypt_judgment: "Crops destroyed by hail and fire in water",
        israel_salvation: "Angels' food (manna) adapting to every taste",
    },
    ExodusAntithesis {
        index: 5,
        reference: "Wis 17:1-18:4",
        egypt_judgment: "Imprisoned in chains of terrifying darkness",
        israel_salvation: "Guided by fiery pillar and light of the Law",
    },
    ExodusAntithesis {
        index: 6,
        reference: "Wis 18:5-25",
        egypt_judgment: "Firstborn struck at midnight by the Word",
        israel_salvation: "Spared at Passover and Aaron's incense intercession",
    },
    ExodusAntithesis {
        index: 7,
        reference: "Wis 19:1-18",
        egypt_judgment: "Pursuers drowned in returning Red Sea",
        israel_salvation: "Dry-shod passage as elements re-tuned like a harp",
    },
];

pub fn antitheses_complete() -> bool {
    SEVEN_EXODUS_ANTITHESES
        .iter()
        .enumerate()
        .all(|(i, a)| a.index == (i as u8) + 1 && a.egypt_judgment != a.israel_salvation)
}

pub fn execute() -> BookWitness {
    let hand = GodsHand::hold(RighteousSoul::new("Righteous Martyr"));
    let soul = hand.soul();
    let ch1_5_ok = soul.is_at_peace()
        && !soul.torment_touched()
        && soul.shines_like_sparks()
        && !god_created_death()
        && judge_miscalculation(MoralAccount {
            claims_might_is_right: true,
            persecutes_righteous: true,
            endures_faithfully: false,
        }) == EternalVindication::VanishedLikeShadow
        && judge_miscalculation(MoralAccount {
            claims_might_is_right: false,
            persecutes_righteous: false,
            endures_faithfully: true,
        }) == EternalVindication::NumberedAmongSonsOfGod
        && WISDOM_3_1.contains("hand of God");

    let solomon = MortalKing {
        name: "Solomon",
        confesses_mortal_frailty: true,
        petitions_throne_wisdom: true,
    };
    let ch6_9_ok = wisdom_attribute_count() == 21
        && FIVEFOLD_GLORY_EMANATION.contains(&PURE_EMANATION)
        && FOUR_CARDINAL_VIRTUES.len() == 4
        && WisdomWorth::LadyWisdom > WisdomWorth::SceptersAndGold(u64::MAX)
        && solomon_prayer_for_wisdom(solomon).is_ok_and(|g| {
            g.holy_spirit_from_on_high && g.orders_all_things_well && g.cardinal_virtues.len() == 4
        });

    let ch10_19_ok = CH10_SAVING_WORK.len() == 7
        && CH10_SAVING_WORK[0].figure == "Adam"
        && CH10_SAVING_WORK[6].figure == "Moses and Israel"
        && SEVEN_EXODUS_ANTITHESES.len() == 7
        && antitheses_complete()
        && MEASURE_NUMBER_WEIGHT.contains("measure and number and weight");

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_5_ok && ch6_9_ok && ch10_19_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn wisdom_witness_and_soul_in_gods_hand() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let hand = GodsHand::hold(RighteousSoul::new("Abel"));
        let soul = hand.soul();
        amen!(soul.name(), "Abel");
        amen!(soul.is_at_peace());
        amen!(!soul.torment_touched());
        amen!(soul.shines_like_sparks());

        let mut mortal_body = EarthlyBody::default();
        let torment = Torment::new("Scourging");
        amen!(torment.strike(&mut mortal_body), "Scourging");
        mortal_body.trials_endured += 1;
        amen!(mortal_body.trials_endured, 1);
    }

    #[test]
    fn twenty_one_attributes_prayer_and_antitheses() {
        amen!(wisdom_attribute_count(), 21);
        amen!(WISDOM_ATTRIBUTES_7X3.len(), 7);
        for triad in WISDOM_ATTRIBUTES_7X3 {
            amen!(triad.len(), 3);
        }
        amen!(FIVEFOLD_GLORY_EMANATION[1], PURE_EMANATION);
        amen!(WisdomWorth::LadyWisdom > WisdomWorth::SceptersAndGold(u64::MAX));
        amen!(WisdomWorth::SceptersAndGold(1) < WisdomWorth::SceptersAndGold(2));

        let proud = MortalKing {
            name: "Boaster",
            confesses_mortal_frailty: false,
            petitions_throne_wisdom: true,
        };
        let silent = MortalKing {
            name: "Neglectful",
            confesses_mortal_frailty: true,
            petitions_throne_wisdom: false,
        };
        amen!(solomon_prayer_for_wisdom(proud).is_err());
        amen!(solomon_prayer_for_wisdom(silent).is_err());

        amen!(CH10_SAVING_WORK.len(), 7);
        amen!(SEVEN_EXODUS_ANTITHESES.len(), 7);
        amen!(antitheses_complete());
        amen!(!god_created_death());
    }
}
