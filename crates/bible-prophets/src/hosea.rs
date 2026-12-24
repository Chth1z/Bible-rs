//! # Book 28: Hosea (14 Chapters)
//!
//! - **Ch. 1–2**: Prophetic children (`Jezreel`, `LoRuhamah`, `LoAmmi`) reversed by covenant
//!   grace into `JezreelSown`, `Ruhamah`, and `Ammi`; Valley of Achor opened as a Door of Hope;
//!   eternal betrothal in righteousness, judgment, lovingkindness, mercies, and faithfulness.
//! - **Ch. 3**: Unconditional covenant redemption of Gomer (`Gomer<Estranged>` -> `Gomer<Redeemed>`)
//!   for 15 pieces of silver and 1.5 homers of barley (1 homer + 1 half-homer = 15 ephahs).
//! - **Ch. 4–6**: Covenant controversy (*rib*) and "I desired mercy, and not sacrifice" (Hos 6:6).
//! - **Ch. 7–13**: Unturned cake, sowing wind vs. righteousness, and the Father's bands of love.
//! - **Ch. 14**: Healing of backsliding ("I will love them freely") and flourishing like Lebanon.

use core::marker::PhantomData;

use bible_core::{BookWitness, Covenant};

pub const BOOK_ID: u8 = 28;
pub const NAME: &str = "Hosea";
pub const CHAPTERS: u16 = 14;
pub const PATTERN: &str =
    "Unconditional Gomer redemption typestate / Prophetic name reversal / Mercy over sacrifice";

/// Hosea 6:6 — Quoted by Jesus in Matthew 9:13 and 12:7.
pub const MERCY_NOT_SACRIFICE: &str =
    "For I desired mercy, and not sacrifice; and the knowledge of God more than burnt offerings.";

/// Hosea 3:2 — 15 shekels of silver and 1.5 homers (15 ephahs) of barley.
pub const GOMER_SILVER_SHEKELS: u32 = 15;
pub const GOMER_BARLEY_EPHAHS: u32 = 15;

/// Hosea 2:19–20 — Five covenant virtues of Israel's eternal betrothal.
pub const BETROTHAL_ATTRIBUTES: [&str; 5] = [
    "Righteousness",
    "Judgment",
    "Lovingkindness",
    "Mercies",
    "Faithfulness",
];

// --- Chapters 1–2: Reversal of Prophetic Children & Valley of Achor ---

#[derive(Debug, PartialEq, Eq)]
pub struct JezreelScattered;
#[derive(Debug, PartialEq, Eq)]
pub struct JezreelSown;
#[derive(Debug, PartialEq, Eq)]
pub struct LoRuhamah;
#[derive(Debug, PartialEq, Eq)]
pub struct Ruhamah;
#[derive(Debug, PartialEq, Eq)]
pub struct LoAmmi;
#[derive(Debug, PartialEq, Eq)]
pub struct Ammi;

/// Linear typestate child whose judgment name is consumed and reversed by divine mercy.
#[derive(Debug, PartialEq, Eq)]
pub struct PropheticChild<NameState> {
    pub reference: &'static str,
    _state: PhantomData<NameState>,
}

impl PropheticChild<JezreelScattered> {
    pub const fn born_in_judgment() -> Self {
        Self {
            reference: "Hosea 1:4",
            _state: PhantomData,
        }
    }
    pub const fn label(&self) -> &'static str {
        "Jezreel (Scattered)"
    }
    pub fn sow_in_the_earth(self) -> PropheticChild<JezreelSown> {
        PropheticChild {
            reference: "Hosea 2:23",
            _state: PhantomData,
        }
    }
}

impl PropheticChild<JezreelSown> {
    pub const fn label(&self) -> &'static str {
        "Jezreel (Sown by God)"
    }
}

impl PropheticChild<LoRuhamah> {
    pub const fn born_without_mercy() -> Self {
        Self {
            reference: "Hosea 1:6",
            _state: PhantomData,
        }
    }
    pub const fn has_mercy(&self) -> bool {
        false
    }
    /// Hosea 2:1, 23 — Reverses `LoRuhamah` ("no mercy") into `Ruhamah` ("obtained mercy").
    pub fn show_mercy(self) -> PropheticChild<Ruhamah> {
        PropheticChild {
            reference: "Hosea 2:23",
            _state: PhantomData,
        }
    }
}

impl PropheticChild<Ruhamah> {
    pub const fn has_mercy(&self) -> bool {
        true
    }
}

impl PropheticChild<LoAmmi> {
    pub const fn born_estranged() -> Self {
        Self {
            reference: "Hosea 1:9",
            _state: PhantomData,
        }
    }
    pub const fn is_covenant_people(&self) -> bool {
        false
    }
    /// Hosea 2:1, 23 — Reverses `LoAmmi` ("not my people") into `Ammi` ("my people").
    pub fn reclaim_as_people(self) -> PropheticChild<Ammi> {
        PropheticChild {
            reference: "Hosea 2:23",
            _state: PhantomData,
        }
    }
}

impl PropheticChild<Ammi> {
    pub const fn is_covenant_people(&self) -> bool {
        true
    }
}

/// Hosea 2:15–16 — Valley of Achor ("trouble") becomes a Door of Hope; Baali replaced by Ishi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantAddress {
    Baali,
    Ishi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValleyOfAchor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorOfHope {
    pub address: CovenantAddress,
    pub reference: &'static str,
}

impl ValleyOfAchor {
    pub const fn open_as_door_of_hope(self) -> DoorOfHope {
        DoorOfHope {
            address: CovenantAddress::Ishi,
            reference: "Hosea 2:15-16",
        }
    }
}

// --- Chapter 3: Unconditional Covenant Redemption of Gomer ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForeverBetrothal;

/// Hosea 3:2 — Exact ransom paid: 15 pieces of silver + 1.5 homers (15 ephahs) of barley.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedemptionPrice {
    pub silver_shekels: u32,
    pub barley_ephahs: u32,
}

impl RedemptionPrice {
    pub const GOMER_RANSOM: Self = Self {
        silver_shekels: GOMER_SILVER_SHEKELS,
        barley_ephahs: GOMER_BARLEY_EPHAHS,
    };

    /// Expresses barley measure in tenths of a homer (`15` == `1.5` homers).
    pub const fn barley_homers_tenths(&self) -> u32 {
        self.barley_ephahs
    }

    pub const fn meets_hos_3_2(&self) -> bool {
        self.silver_shekels == GOMER_SILVER_SHEKELS && self.barley_ephahs == GOMER_BARLEY_EPHAHS
    }
}

#[derive(Debug)]
pub struct Estranged;
#[derive(Debug)]
pub struct Redeemed;

/// Hosea 3:1–3 — Gomer redeemed unconditionally, portraying Yahweh's steadfast *hesed*.
#[derive(Debug)]
pub struct Gomer<State> {
    pub unfaithful_past: bool,
    pub ransom_paid: Option<RedemptionPrice>,
    _state: PhantomData<State>,
}

impl Gomer<Estranged> {
    pub const fn in_bondage() -> Self {
        Self {
            unfaithful_past: true,
            ransom_paid: None,
            _state: PhantomData,
        }
    }

    /// Unconditional redemption: ignores prior unfaithfulness and tenders the Hos 3:2 price.
    pub fn redeem(self, price: RedemptionPrice) -> Result<Gomer<Redeemed>, &'static str> {
        if !price.meets_hos_3_2() {
            return Err(
                "Hosea 3:2 - Ransom requires 15 shekels of silver and 1.5 homers of barley",
            );
        }
        Ok(Gomer {
            unfaithful_past: self.unfaithful_past,
            ransom_paid: Some(price),
            _state: PhantomData,
        })
    }
}

impl Gomer<Redeemed> {
    pub const fn is_restored(&self) -> bool {
        self.ransom_paid.is_some()
    }

    pub const fn seal_betrothal(&self) -> Covenant<ForeverBetrothal> {
        Covenant::establish("Hosea 2:19-20", "Righteousness, Mercy, and Faithfulness")
    }
}

// --- Chapters 4–6: Covenant Controversy & Mercy Rather Than Sacrifice ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantControversy {
    pub truth: bool,
    pub mercy: bool,
    pub knowledge_of_god: bool,
}

impl CovenantControversy {
    pub const fn faces_destruction(&self) -> bool {
        !self.truth || !self.mercy || !self.knowledge_of_god
    }
}

/// Hosea 6:6 — Mercy (*hesed*) and knowledge of God outweigh every burnt offering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorshipPosture {
    pub mercy: bool,
    pub knowledge_of_god: bool,
    pub burnt_offerings: u32,
}

impl WorshipPosture {
    pub const fn delights_the_lord(&self) -> Result<&'static str, &'static str> {
        if self.mercy && self.knowledge_of_god {
            Ok("Hosea 6:6 - Mercy and knowledge of God accepted")
        } else {
            Err("Hosea 6:6 - Sacrifice rejected without mercy and knowledge of God")
        }
    }
}

// --- Chapters 7–13: Unturned Cake, Sowing Wind vs. Righteousness, & Fatherly Love ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnturnedCake {
    pub charred_underside: bool,
    pub raw_topside: bool,
}

impl UnturnedCake {
    pub const fn is_compromised(&self) -> bool {
        self.charred_underside && self.raw_topside
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedSown {
    Wind,
    Righteousness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestReaped {
    Whirlwind,
    Mercy,
}

/// Hosea 8:7 & 10:12 — Sowing wind reaps the whirlwind; sowing righteousness reaps mercy.
pub const fn reap_harvest(seed: SeedSown) -> HarvestReaped {
    match seed {
        SeedSown::Wind => HarvestReaped::Whirlwind,
        SeedSown::Righteousness => HarvestReaped::Mercy,
    }
}

/// Hosea 11:1–9 & 13:14 — Called out of Egypt, drawn with bands of love, ransomed from grave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FatherlyCompassion {
    pub called_out_of_egypt: bool,
    pub drawn_with_bands_of_love: bool,
    pub ransoms_from_grave: bool,
}

impl FatherlyCompassion {
    pub const fn covenant_heart() -> Self {
        Self {
            called_out_of_egypt: true,
            drawn_with_bands_of_love: true,
            ransoms_from_grave: true,
        }
    }

    pub const fn gives_up_ephraim(&self) -> bool {
        false
    }
}

// --- Chapter 14: Healing of Backsliding & Dew Unto Israel ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackslidingIsrael {
    pub tripped_by_iniquity: bool,
    pub relies_on_assyria: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealedIsrael {
    pub loved_freely: bool,
    pub anger_turned_away: bool,
    pub dew_from_lord: bool,
    pub roots_like_lebanon: bool,
}

impl BackslidingIsrael {
    /// Hosea 14:1–5 — Return with confession of lips, forsake Assyria and idols, and be healed.
    pub fn return_to_lord(
        &self,
        forsakes_assyria_and_idols: bool,
    ) -> Result<HealedIsrael, &'static str> {
        if !forsakes_assyria_and_idols && self.relies_on_assyria {
            return Err("Hosea 14:3 - Assyria shall not save us; renounce the work of our hands");
        }
        Ok(HealedIsrael {
            loved_freely: true,
            anger_turned_away: true,
            dew_from_lord: true,
            roots_like_lebanon: true,
        })
    }
}

pub fn execute() -> BookWitness {
    let jezreel_sown = PropheticChild::<JezreelScattered>::born_in_judgment().sow_in_the_earth();
    let lo_ruhamah = PropheticChild::<LoRuhamah>::born_without_mercy();
    let had_no_mercy = !lo_ruhamah.has_mercy();
    let ruhamah = lo_ruhamah.show_mercy();
    let lo_ammi = PropheticChild::<LoAmmi>::born_estranged();
    let was_not_people = !lo_ammi.is_covenant_people();
    let ammi = lo_ammi.reclaim_as_people();
    let hope = ValleyOfAchor.open_as_door_of_hope();

    let children_ok = jezreel_sown.label().contains("Sown")
        && had_no_mercy
        && ruhamah.has_mercy()
        && was_not_people
        && ammi.is_covenant_people()
        && hope.address == CovenantAddress::Ishi
        && BETROTHAL_ATTRIBUTES.len() == 5;

    let insufficient = RedemptionPrice {
        silver_shekels: 10,
        barley_ephahs: 10,
    };
    let rejected = Gomer::in_bondage().redeem(insufficient).is_err();
    let redeemed = Gomer::in_bondage().redeem(RedemptionPrice::GOMER_RANSOM);
    let gomer_ok = rejected
        && RedemptionPrice::GOMER_RANSOM.barley_homers_tenths() == 15
        && redeemed.is_ok_and(|g| {
            g.is_restored() && g.unfaithful_past && g.seal_betrothal().reference == "Hosea 2:19-20"
        });

    let lawsuit = CovenantControversy {
        truth: false,
        mercy: false,
        knowledge_of_god: false,
    };
    let empty_ritual = WorshipPosture {
        mercy: false,
        knowledge_of_god: false,
        burnt_offerings: 1_000,
    };
    let true_worship = WorshipPosture {
        mercy: true,
        knowledge_of_god: true,
        burnt_offerings: 0,
    };
    let ch04_06_ok = lawsuit.faces_destruction()
        && empty_ritual.delights_the_lord().is_err()
        && true_worship.delights_the_lord().is_ok()
        && MERCY_NOT_SACRIFICE.contains("mercy");

    let cake = UnturnedCake {
        charred_underside: true,
        raw_topside: true,
    };
    let father = FatherlyCompassion::covenant_heart();
    let ch07_13_ok = cake.is_compromised()
        && reap_harvest(SeedSown::Wind) == HarvestReaped::Whirlwind
        && reap_harvest(SeedSown::Righteousness) == HarvestReaped::Mercy
        && father.called_out_of_egypt
        && father.drawn_with_bands_of_love
        && father.ransoms_from_grave
        && !father.gives_up_ephraim();

    let backslider = BackslidingIsrael {
        tripped_by_iniquity: true,
        relies_on_assyria: true,
    };
    let ch14_ok = backslider.tripped_by_iniquity
        && backslider.return_to_lord(false).is_err()
        && backslider.return_to_lord(true).is_ok_and(|h| {
            h.loved_freely && h.anger_turned_away && h.dew_from_lord && h.roots_like_lebanon
        });

    let passed = children_ok && gomer_ok && ch04_06_ok && ch07_13_ok && ch14_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn gomer_redemption_and_name_reversals() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let child_mercy = PropheticChild::<LoRuhamah>::born_without_mercy();
        amen!(!child_mercy.has_mercy());
        amen!(child_mercy.show_mercy().has_mercy());

        let child_people = PropheticChild::<LoAmmi>::born_estranged();
        amen!(!child_people.is_covenant_people());
        amen!(child_people.reclaim_as_people().is_covenant_people());

        let low_bid = RedemptionPrice {
            silver_shekels: 15,
            barley_ephahs: 10,
        };
        amen!(Gomer::in_bondage().redeem(low_bid).is_err());

        let gomer = Gomer::in_bondage()
            .redeem(RedemptionPrice::GOMER_RANSOM)
            .expect("exact ransom redeems Gomer");
        amen!(gomer.is_restored());
        amen!(RedemptionPrice::GOMER_RANSOM.silver_shekels, 15);
        amen!(RedemptionPrice::GOMER_RANSOM.barley_homers_tenths(), 15);
    }

    #[test]
    fn mercy_not_sacrifice_and_backsliding_healed() {
        let ritual_only = WorshipPosture {
            mercy: false,
            knowledge_of_god: true,
            burnt_offerings: 500,
        };
        amen!(ritual_only.delights_the_lord().is_err());
        let merciful = WorshipPosture {
            mercy: true,
            knowledge_of_god: true,
            burnt_offerings: 0,
        };
        amen!(merciful.delights_the_lord().is_ok());

        let unrepentant = BackslidingIsrael {
            tripped_by_iniquity: true,
            relies_on_assyria: true,
        };
        amen!(unrepentant.return_to_lord(false).is_err());
        let restored = unrepentant
            .return_to_lord(true)
            .expect("repentant Israel healed");
        amen!(restored.loved_freely);
        amen!(restored.dew_from_lord);
        amen!(restored.roots_like_lebanon);
    }
}
