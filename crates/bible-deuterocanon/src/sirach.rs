//! # Book 70: Sirach (`Ecclesiasticus` / Wisdom of Ben Sira, 51 Chapters)
//!
//! - **Ch. 1–2**: Fear of the LORD as root, fullness, and crown of wisdom; refinement in the
//!   crucible of humiliation.
//! - **Ch. 6:14–17**: [`FaithfulFriend`] as a sturdy shelter — forged strictly through testing in
//!   adversity and outranking every finite measure of silver and gold via custom `Ord`.
//! - **Ch. 24**: Wisdom's cosmic praise from the mouth of the Most High, pitching her tent in
//!   Zion, identified with the Book of the Covenant, and overflowing like Eden's rivers.
//! - **Ch. 38:1–15**: Honoring the physician via a prayer-first healing typestate attributing all
//!   healing to `HealingSource::MostHigh`.
//! - **Ch. 44–51**: "Let us now praise famous men" (Enoch through Simon the High Priest) and
//!   Ben Sira's House of Instruction.

use core::cmp::Ordering;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 70;
pub const NAME: &str = "Sirach";
pub const CHAPTERS: u16 = 51;
pub const PATTERN: &str = "Adversity-tested FaithfulFriend & custom Ord / Cosmic Wisdom in Zion / Prayer-first Physician healing / Ch 44-50 Famous Men Roll";

// --- Chapters 1–2: Fear of the LORD Crown of Wisdom & Crucible of Humiliation ---

/// Sirach 1:18 — "The fear of the Lord is the crown of wisdom."
pub const FEAR_OF_THE_LORD_CROWN: &str = "The fear of the LORD is the crown of wisdom";

/// Sirach 1:14, 16, 18, 20 — Fourfold beginning, fullness, crown, and root of wisdom.
pub const FEAR_OF_LORD_DIMENSIONS: [(&str, &str); 4] = [
    ("Beginning", "Sirach 1:14 - Beginning of wisdom"),
    ("Fullness", "Sirach 1:16 - Fullness of wisdom"),
    ("Crown", "Sirach 1:18 - Crown of wisdom"),
    ("Root", "Sirach 1:20 - Root of wisdom"),
];

/// Sirach 2:1–5 — "Gold is tested in fire, and acceptable men in the furnace of humiliation."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrucibleSoul {
    pub name: &'static str,
    pub steadfast_trust: bool,
    pub purity_score: u8,
}

impl CrucibleSoul {
    pub const fn enter_service(name: &'static str, steadfast_trust: bool) -> Self {
        Self {
            name,
            steadfast_trust,
            purity_score: 50,
        }
    }

    pub const fn endure_furnace(self, heat_rounds: u8) -> Result<Self, &'static str> {
        if !self.steadfast_trust {
            return Err("Sirach 2:12-14 - Faint heart and double path lose endurance");
        }
        let refined = self
            .purity_score
            .saturating_add(heat_rounds.saturating_mul(10));
        let purity_score = if refined > 100 { 100 } else { refined };
        Ok(Self {
            name: self.name,
            steadfast_trust: true,
            purity_score,
        })
    }
}

// --- Chapter 6:14–17: Faithful Friend as Sturdy Shelter ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanionConduct {
    RemainsInAdversity,
    TableCompanionOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FairWeatherCompanion {
    pub name: &'static str,
    pub reference: &'static str,
}

/// Candidate companion prior to testing in adversity (Sirach 6:7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UntestedCompanion {
    pub name: &'static str,
}

impl UntestedCompanion {
    pub const fn meet(name: &'static str) -> Self {
        Self { name }
    }

    /// Sirach 6:7–14 — Only endurance in adversity mints a [`FaithfulFriend`].
    pub const fn test_in_adversity(
        self,
        conduct: CompanionConduct,
    ) -> Result<FaithfulFriend, FairWeatherCompanion> {
        match conduct {
            CompanionConduct::RemainsInAdversity => Ok(FaithfulFriend {
                name: self.name,
                fears_the_lord: true,
                sturdy_shelter: true,
            }),
            CompanionConduct::TableCompanionOnly => Err(FairWeatherCompanion {
                name: self.name,
                reference: "Sirach 6:10 - A table companion will not stand by in affliction",
            }),
        }
    }
}

/// Sirach 6:14–16 — "A faithful friend is a sturdy shelter; he who finds one has found a treasure."
/// Private fields prevent constructing a `FaithfulFriend` without passing [`UntestedCompanion::test_in_adversity`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithfulFriend {
    name: &'static str,
    fears_the_lord: bool,
    sturdy_shelter: bool,
}

impl FaithfulFriend {
    pub const fn name(&self) -> &'static str {
        self.name
    }
    pub const fn is_sturdy_shelter(&self) -> bool {
        self.sturdy_shelter
    }
    pub const fn elixir_of_life(&self) -> bool {
        self.fears_the_lord && self.sturdy_shelter
    }
    pub const fn worth(&self) -> FriendWorth {
        FriendWorth::FaithfulFriend
    }
}

/// Sirach 6:15 — "Nothing is so precious as a faithful friend, and no scales can balance his worth."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendWorth {
    SilverAndGold(u64),
    FaithfulFriend,
}

impl Ord for FriendWorth {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::FaithfulFriend, Self::FaithfulFriend) => Ordering::Equal,
            (Self::FaithfulFriend, Self::SilverAndGold(_)) => Ordering::Greater,
            (Self::SilverAndGold(_), Self::FaithfulFriend) => Ordering::Less,
            (Self::SilverAndGold(a), Self::SilverAndGold(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for FriendWorth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// --- Chapter 24: Wisdom's Cosmic Praise & Dwelling in Zion ---

/// Sirach 24:25–27 — Six rivers overflowing with the Torah-Wisdom of the Most High.
pub const WISDOM_RIVERS: [&str; 6] = ["Pishon", "Tigris", "Euphrates", "Jordan", "Nile", "Gihon"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmicDomain {
    VaultOfHeaven,
    DepthOfAbyss,
    WavesOfSea,
    EveryPeopleAndNation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmicWisdom {
    pub dwelling: &'static str,
    pub identified_with: &'static str,
    pub source: &'static str,
}

impl CosmicWisdom {
    /// Sirach 24:3–11, 23 — Wisdom issues from the mouth of the Most High and pitches her tent in Zion.
    pub const fn pitch_tent_in_zion() -> Self {
        Self {
            dwelling: "Jacob and Israel in holy Zion",
            identified_with: "The Book of the Covenant of the Most High God",
            source: "The mouth of the Most High",
        }
    }

    pub const fn domain_witness(domain: CosmicDomain) -> &'static str {
        match domain {
            CosmicDomain::VaultOfHeaven => "Sirach 24:5 - Alone I compassed the vault of heaven",
            CosmicDomain::DepthOfAbyss => "Sirach 24:5 - Walked in the depths of the abyss",
            CosmicDomain::WavesOfSea => "Sirach 24:6 - Held sway over the waves of the sea",
            CosmicDomain::EveryPeopleAndNation => "Sirach 24:6 - Over every people and nation",
        }
    }

    pub const fn river_count(&self) -> usize {
        WISDOM_RIVERS.len()
    }
}

// --- Chapter 38:1–15: Honoring the Physician (Healing Comes from the Most High) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealingSource {
    MostHigh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Physician {
    pub name: &'static str,
    pub ordained_by: HealingSource,
}

impl Physician {
    /// Sirach 38:1–2 — "Honor the physician... for healing comes from the Most High."
    pub const fn ordained(name: &'static str) -> Self {
        Self {
            name,
            ordained_by: HealingSource::MostHigh,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarthlyMedicine {
    pub compound: &'static str,
    pub created_from_earth: bool,
}

impl EarthlyMedicine {
    /// Sirach 38:4 — "The Lord created medicines from the earth."
    pub const fn from_earth(compound: &'static str) -> Self {
        Self {
            compound,
            created_from_earth: true,
        }
    }
}

#[derive(Debug)]
pub struct Ailing;
#[derive(Debug)]
pub struct Prayerful;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealingVerdict {
    pub patient: &'static str,
    pub physician: &'static str,
    pub medicine: &'static str,
    pub ultimate_healer: HealingSource,
    pub physician_honored: bool,
}

#[derive(Debug)]
pub struct Patient<State> {
    pub name: &'static str,
    _state: PhantomData<State>,
}

impl Patient<Ailing> {
    pub const fn afflicted(name: &'static str) -> Self {
        Self {
            name,
            _state: PhantomData,
        }
    }

    /// Sirach 38:9–11 — Pray to the Lord and cleanse the heart before receiving medical care.
    pub const fn pray_and_cleanse_heart(self) -> Patient<Prayerful> {
        Patient {
            name: self.name,
            _state: PhantomData,
        }
    }
}

impl Patient<Prayerful> {
    /// Sirach 38:12–14 — Give the physician his place; success in healing comes from the Most High.
    pub fn receive_care(
        self,
        physician: &Physician,
        medicine: EarthlyMedicine,
    ) -> Result<HealingVerdict, &'static str> {
        if !medicine.created_from_earth {
            return Err("Sirach 38:4 - Medicine must be grounded in God's creation");
        }
        Ok(HealingVerdict {
            patient: self.name,
            physician: physician.name,
            medicine: medicine.compound,
            ultimate_healer: physician.ordained_by,
            physician_honored: true,
        })
    }
}

// --- Chapters 44–51: "Let Us Now Praise Famous Men" & House of Instruction ---

/// Sirach 44:1 — Opening refrain of the Hymn of the Fathers.
pub const PRAISE_FAMOUS_MEN: &str =
    "Let us now praise famous men, and our fathers in their generations";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamousAncestor {
    pub chapter: u8,
    pub name: &'static str,
    pub tribute: &'static str,
}

/// Canonical roll across Sirach 44–50 from Enoch (44:16) to Simon the High Priest (50:1).
pub const FAMOUS_MEN_ROLL: [FamousAncestor; 16] = [
    FamousAncestor {
        chapter: 44,
        name: "Enoch",
        tribute: "Pleased the Lord and was taken up",
    },
    FamousAncestor {
        chapter: 44,
        name: "Noah",
        tribute: "Perfect and righteous remnant in the flood",
    },
    FamousAncestor {
        chapter: 44,
        name: "Abraham",
        tribute: "Great father of a multitude; faithful in testing",
    },
    FamousAncestor {
        chapter: 44,
        name: "Isaac and Jacob",
        tribute: "Inherited the covenant blessing and twelve tribes",
    },
    FamousAncestor {
        chapter: 45,
        name: "Moses",
        tribute: "Beloved by God and men; given commandments face to face",
    },
    FamousAncestor {
        chapter: 45,
        name: "Aaron",
        tribute: "Exalted in an everlasting priestly covenant",
    },
    FamousAncestor {
        chapter: 45,
        name: "Phinehas",
        tribute: "Third in glory for zeal in the fear of the Lord",
    },
    FamousAncestor {
        chapter: 46,
        name: "Joshua",
        tribute: "Mighty in war; halted the sun so one day became two",
    },
    FamousAncestor {
        chapter: 46,
        name: "Samuel",
        tribute: "Beloved prophet who anointed rulers and took no bribe",
    },
    FamousAncestor {
        chapter: 47,
        name: "David",
        tribute: "Sang praise with all his heart and slew Goliath",
    },
    FamousAncestor {
        chapter: 47,
        name: "Solomon",
        tribute: "Built the house for God's name; filled with proverbs",
    },
    FamousAncestor {
        chapter: 48,
        name: "Elijah",
        tribute: "Prophet like fire taken up in a whirlwind of fiery horses",
    },
    FamousAncestor {
        chapter: 48,
        name: "Hezekiah and Isaiah",
        tribute: "Fortified Zion and comforted mourners with great vision",
    },
    FamousAncestor {
        chapter: 49,
        name: "Josiah",
        tribute: "Memory like blended incense; set his heart upon the Lord",
    },
    FamousAncestor {
        chapter: 49,
        name: "Zerubbabel and Nehemiah",
        tribute: "Signet ring and restorer of Jerusalem's fallen walls",
    },
    FamousAncestor {
        chapter: 50,
        name: "Simon son of Onias",
        tribute: "Great High Priest shining like the morning star among clouds",
    },
];

pub fn famous_men_roll_is_monotonic() -> bool {
    let in_order = FAMOUS_MEN_ROLL
        .windows(2)
        .all(|p| p[0].chapter <= p[1].chapter);
    let first_ok = FAMOUS_MEN_ROLL[0].name == "Enoch" && FAMOUS_MEN_ROLL[0].chapter == 44;
    let last = FAMOUS_MEN_ROLL[FAMOUS_MEN_ROLL.len() - 1];
    in_order && first_ok && last.name == "Simon son of Onias" && last.chapter == 50
}

/// Sirach 51:23–27 — Ben Sira's closing invitation to the House of Instruction without silver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseOfInstruction {
    pub silver_required: u32,
    pub yields_much_rest: bool,
}

impl HouseOfInstruction {
    pub const fn open_doors() -> Self {
        Self {
            silver_required: 0,
            yields_much_rest: true,
        }
    }
}

pub fn execute() -> BookWitness {
    let crucible_ok = CrucibleSoul::enter_service("Disciple", true)
        .endure_furnace(5)
        .is_ok_and(|s| s.purity_score == 100)
        && CrucibleSoul::enter_service("DoubleMinded", false)
            .endure_furnace(5)
            .is_err()
        && FEAR_OF_THE_LORD_CROWN.contains("crown of wisdom")
        && FEAR_OF_LORD_DIMENSIONS.len() == 4;

    let friend_ok = UntestedCompanion::meet("Jonathan")
        .test_in_adversity(CompanionConduct::RemainsInAdversity)
        .is_ok_and(|f| {
            f.is_sturdy_shelter()
                && f.elixir_of_life()
                && f.name() == "Jonathan"
                && f.worth() > FriendWorth::SilverAndGold(u64::MAX)
        })
        && UntestedCompanion::meet("TableGuest")
            .test_in_adversity(CompanionConduct::TableCompanionOnly)
            .is_err();

    let wisdom = CosmicWisdom::pitch_tent_in_zion();
    let ch24_ok = wisdom.dwelling.contains("Zion")
        && wisdom.identified_with.contains("Covenant")
        && wisdom.source.contains("Most High")
        && wisdom.river_count() == 6
        && CosmicWisdom::domain_witness(CosmicDomain::VaultOfHeaven).contains("heaven")
        && CosmicWisdom::domain_witness(CosmicDomain::DepthOfAbyss).contains("abyss")
        && CosmicWisdom::domain_witness(CosmicDomain::WavesOfSea).contains("sea")
        && CosmicWisdom::domain_witness(CosmicDomain::EveryPeopleAndNation).contains("nation");

    let physician = Physician::ordained("Sage Physician");
    let ch38_ok = Patient::afflicted("Believer")
        .pray_and_cleanse_heart()
        .receive_care(&physician, EarthlyMedicine::from_earth("Balm of Gilead"))
        .is_ok_and(|v| {
            v.ultimate_healer == HealingSource::MostHigh
                && v.physician_honored
                && v.medicine == "Balm of Gilead"
        });

    let epilogue = HouseOfInstruction::open_doors();
    let fathers_ok = famous_men_roll_is_monotonic()
        && PRAISE_FAMOUS_MEN.contains("famous men")
        && epilogue.silver_required == 0
        && epilogue.yields_much_rest;

    let passed = crucible_ok && friend_ok && ch24_ok && ch38_ok && fathers_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn sirach_witness_and_faithful_friend_invariants() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 70);
        amen!(witness.name, "Sirach");
        amen!(witness.chapters_modeled, 51);

        let friend = UntestedCompanion::meet("SteadfastBrother")
            .test_in_adversity(CompanionConduct::RemainsInAdversity)
            .expect("proven in adversity");
        amen!(friend.is_sturdy_shelter() && friend.elixir_of_life());
        amen!(friend.worth() > FriendWorth::SilverAndGold(u64::MAX));
        amen!(FriendWorth::SilverAndGold(10) < FriendWorth::SilverAndGold(20));

        let deserter = UntestedCompanion::meet("FairWeather")
            .test_in_adversity(CompanionConduct::TableCompanionOnly)
            .expect_err("table companion fails in trouble");
        amen!(deserter.name, "FairWeather");
    }

    #[test]
    fn crucible_physician_and_famous_men_edge_cases() {
        let low = CrucibleSoul::enter_service("Pilgrim", true)
            .endure_furnace(2)
            .expect("steadfast");
        amen!(low.purity_score, 70);
        amen!(low.endure_furnace(20).expect("capped").purity_score, 100);
        amen!(
            CrucibleSoul::enter_service("Waverer", false)
                .endure_furnace(1)
                .is_err()
        );

        let physician = Physician::ordained("Physician of Zion");
        let false_remedy = EarthlyMedicine {
            compound: "Superstition",
            created_from_earth: false,
        };
        amen!(
            Patient::afflicted("Seeker")
                .pray_and_cleanse_heart()
                .receive_care(&physician, false_remedy)
                .is_err()
        );

        amen!(famous_men_roll_is_monotonic());
        amen!(FAMOUS_MEN_ROLL.len(), 16);
        amen!(FAMOUS_MEN_ROLL[0].name, "Enoch");
        amen!(FAMOUS_MEN_ROLL[15].name, "Simon son of Onias");
        amen!(WISDOM_RIVERS.contains(&"Jordan"));
    }
}
