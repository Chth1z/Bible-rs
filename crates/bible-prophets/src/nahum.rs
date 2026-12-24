//! # Book 34: Nahum — Delayed Yet Certain Justice upon Nineveh
//!
//! Models the 3-chapter sequel to Jonah (~100 years later), uniting God's unwavering
//! justice with His tender refuge for those who trust in Him:
//! - Ch 1: Slow to anger yet never acquitting the wicked ([`DivinePatience`]),
//!   the LORD as a [`Stronghold`] in the day of trouble (Nahum 1:7), and good tidings
//!   upon the mountains announcing Assyria's broken yoke (Nahum 1:15).
//! - Ch 2: Ownership-consuming siege typestate of fortified [`Nineveh`] — Tigris river
//!   gates opened, palace dissolved, and the lions' den stripped bare.
//! - Ch 3: Comparison to [`NO_AMON`] (Thebes), firstripe-fig strongholds falling when
//!   shaken, fleeing locust officials, and the [`IncurableWound`].

use bible_core::BookWitness;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 34;
pub const NAME: &str = "Nahum";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Jonah sequel patience-to-judgment / Unacquitted guilt invariant / Stronghold typestate / Nineveh river-gate siege / No-Amon comparison";

pub const YEARS_AFTER_JONAH: u16 = 100;
pub const DIVINE_CHARACTER: &str =
    "The LORD is slow to anger, and great in power, and will not at all acquit the wicked";
pub const STRONGHOLD_PROMISE: &str =
    "The LORD is good, a strong hold in the day of trouble; and he knoweth them that trust in him";
pub const GOOD_TIDINGS_ON_MOUNTAINS: &str =
    "Behold upon the mountains the feet of him that bringeth good tidings, that publisheth peace";

// --- Ch 1: Sequel to Jonah, Divine Patience vs Unacquitted Guilt, and the Stronghold ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NinevehPosture {
    RepentantUnderJonah,
    RelapsedIntoBloodshed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MercifulReprieve {
    pub city: &'static str,
    pub years_spared: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnacquittedGuilt {
    pub offender: &'static str,
    pub years_of_forbearance: u16,
    pub decree: &'static str,
}

/// Nahum 1:2-6 — Forbearance spans a century yet never acquits unrepentant wickedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivinePatience {
    pub slow_to_anger: bool,
    pub great_in_power: bool,
    pub way_in_whirlwind_and_storm: bool,
}

impl DivinePatience {
    pub const fn revealed_to_nahum() -> Self {
        Self {
            slow_to_anger: true,
            great_in_power: true,
            way_in_whirlwind_and_storm: true,
        }
    }

    pub const fn judge_nineveh(
        &self,
        years_since_jonah: u16,
        posture: NinevehPosture,
    ) -> Result<MercifulReprieve, UnacquittedGuilt> {
        let _ = self.slow_to_anger;
        match posture {
            NinevehPosture::RepentantUnderJonah => Ok(MercifulReprieve {
                city: "Nineveh",
                years_spared: years_since_jonah,
            }),
            NinevehPosture::RelapsedIntoBloodshed => Err(UnacquittedGuilt {
                offender: "Nineveh",
                years_of_forbearance: years_since_jonah,
                decree: DIVINE_CHARACTER,
            }),
        }
    }

    /// Nahum 1:3 — Invariant: the LORD will not at all acquit the unrepentant wicked.
    pub const fn try_acquit_wicked(&self, offender: &'static str) -> Result<(), UnacquittedGuilt> {
        let _ = self.great_in_power;
        Err(UnacquittedGuilt {
            offender,
            years_of_forbearance: YEARS_AFTER_JONAH,
            decree: DIVINE_CHARACTER,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOfTrouble;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeaceRestored;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverflowingFlood {
    pub adversary: &'static str,
    pub utter_end: bool,
}

/// Nahum 1:7-15 — Shelter for those who trust while adversaries meet an overflowing flood.
#[derive(Debug, PartialEq, Eq)]
pub struct Stronghold<State> {
    pub sheltered: &'static str,
    pub promise: &'static str,
    pub yoke_broken: bool,
    _state: PhantomData<State>,
}

impl Stronghold<DayOfTrouble> {
    pub const fn enter(
        person: &'static str,
        trusts_in_lord: bool,
    ) -> Result<Self, OverflowingFlood> {
        if trusts_in_lord {
            Ok(Self {
                sheltered: person,
                promise: STRONGHOLD_PROMISE,
                yoke_broken: false,
                _state: PhantomData,
            })
        } else {
            Err(OverflowingFlood {
                adversary: person,
                utter_end: true,
            })
        }
    }

    pub const fn known_by_the_lord(&self) -> bool {
        true
    }

    pub const fn break_assyrian_yoke(self) -> Stronghold<PeaceRestored> {
        Stronghold {
            sheltered: self.sheltered,
            promise: GOOD_TIDINGS_ON_MOUNTAINS,
            yoke_broken: true,
            _state: PhantomData,
        }
    }
}

impl Stronghold<PeaceRestored> {
    pub const fn keep_solemn_feasts(&self) -> bool {
        self.yoke_broken
    }
}

// --- Ch 2: Fall of Fortified Nineveh (Linear Siege Typestate) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fortified;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiverGatesOpened;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PalaceDissolved;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesolateWaste;

/// Nahum 2:1-13 — Fortified Nineveh falls irreversibly through Tigris river-gate breach,
/// palace dissolution, and the emptying of Assyria's lion den.
#[derive(Debug, PartialEq, Eq)]
pub struct Nineveh<State> {
    pub walls_manned: bool,
    pub river_gates_intact: bool,
    pub palace_standing: bool,
    pub lions_prey: u32,
    pub chariots_remaining: u32,
    _state: PhantomData<State>,
}

impl Nineveh<Fortified> {
    pub const fn fortified_capital() -> Self {
        Self {
            walls_manned: true,
            river_gates_intact: true,
            palace_standing: true,
            lions_prey: 1000,
            chariots_remaining: 500,
            _state: PhantomData,
        }
    }

    /// Nahum 2:6 — "The gates of the rivers shall be opened."
    pub const fn open_river_gates(self) -> Nineveh<RiverGatesOpened> {
        Nineveh {
            walls_manned: self.walls_manned,
            river_gates_intact: false,
            palace_standing: self.palace_standing,
            lions_prey: self.lions_prey,
            chariots_remaining: self.chariots_remaining,
            _state: PhantomData,
        }
    }
}

impl Nineveh<RiverGatesOpened> {
    /// Nahum 2:6-10 — "And the palace shall be dissolved... She is empty, and void, and waste."
    pub const fn dissolve_palace(self) -> Nineveh<PalaceDissolved> {
        Nineveh {
            walls_manned: false,
            river_gates_intact: false,
            palace_standing: false,
            lions_prey: self.lions_prey,
            chariots_remaining: self.chariots_remaining,
            _state: PhantomData,
        }
    }
}

impl Nineveh<PalaceDissolved> {
    /// Nahum 2:11-13 — "Behold, I am against thee": chariots burned and lion's den emptied.
    pub const fn empty_lions_den(self) -> Nineveh<DesolateWaste> {
        Nineveh {
            walls_manned: false,
            river_gates_intact: false,
            palace_standing: false,
            lions_prey: 0,
            chariots_remaining: 0,
            _state: PhantomData,
        }
    }
}

impl Nineveh<DesolateWaste> {
    pub const fn is_empty_void_and_waste(&self) -> bool {
        !self.walls_manned
            && !self.river_gates_intact
            && !self.palace_standing
            && self.lions_prey == 0
            && self.chariots_remaining == 0
    }
}

// --- Ch 3: No-Amon Comparison, Fig-Tree Strongholds, Locust Officials & Incurable Wound ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiverFortress {
    pub name: &'static str,
    pub river_rampart: &'static str,
    pub allies: u8,
    pub went_into_captivity: bool,
}

/// Nahum 3:8-10 — Populous No-Amon (Thebes), fortified by Nile waters yet carried captive.
pub const NO_AMON: RiverFortress = RiverFortress {
    name: "No-Amon (Thebes)",
    river_rampart: "Nile canals",
    allies: 4,
    went_into_captivity: true,
};

/// Nahum 3:8 — "Art thou better than populous No?" Nineveh holds no immunity beyond Thebes.
pub const fn is_better_than_no_amon(candidate: &RiverFortress) -> bool {
    let _ = candidate.allies;
    !NO_AMON.went_into_captivity
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstripeFigFortress {
    pub name: &'static str,
    pub standing: bool,
}

impl FirstripeFigFortress {
    pub const fn build(name: &'static str) -> Self {
        Self {
            name,
            standing: true,
        }
    }

    /// Nahum 3:12 — Shaken once, the stronghold falls straight into the eater's mouth.
    pub const fn shake(&mut self) -> bool {
        self.standing = false;
        !self.standing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocustOfficial {
    pub rank: &'static str,
    pub flees_when_sun_arises: bool,
}

pub fn officials_remaining_at_sunrise(officials: &[LocustOfficial]) -> usize {
    officials
        .iter()
        .filter(|o| !o.flees_when_sun_arises)
        .count()
}

/// Nahum 3:19 — Final dirge: an incurable wound applauded by every wronged nation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncurableWound {
    pub city: &'static str,
    pub healing_possible: bool,
    pub nations_clap_hands: bool,
}

pub const fn pronounce_final_dirge() -> IncurableWound {
    IncurableWound {
        city: "Nineveh",
        healing_possible: false,
        nations_clap_hands: true,
    }
}

/// Executes and verifies the full 3-chapter Nahum witness.
pub fn execute() -> BookWitness {
    let patience = DivinePatience::revealed_to_nahum();
    let jonah_reprieve = patience.judge_nineveh(0, NinevehPosture::RepentantUnderJonah);
    let relapse_verdict =
        patience.judge_nineveh(YEARS_AFTER_JONAH, NinevehPosture::RelapsedIntoBloodshed);
    let refuge_ok = Stronghold::enter("Judah", true).is_ok_and(|hold| {
        hold.known_by_the_lord() && hold.break_assyrian_yoke().keep_solemn_feasts()
    });
    let flood_sweeps_foe = Stronghold::enter("Sennacherib", false)
        .is_err_and(|f| f.utter_end && f.adversary == "Sennacherib");

    let fallen_nineveh = Nineveh::fortified_capital()
        .open_river_gates()
        .dissolve_palace()
        .empty_lions_den();
    let nineveh_fort = RiverFortress {
        name: "Nineveh",
        river_rampart: "Tigris",
        allies: 3,
        went_into_captivity: true,
    };
    let mut fig_gate = FirstripeFigFortress::build("Outer Citadel");
    let fig_fell = fig_gate.shake();
    let captains = [
        LocustOfficial {
            rank: "Crowned Captain",
            flees_when_sun_arises: true,
        },
        LocustOfficial {
            rank: "Great Marshal",
            flees_when_sun_arises: true,
        },
    ];
    let dirge = pronounce_final_dirge();

    let passed = patience.slow_to_anger
        && patience.great_in_power
        && patience.way_in_whirlwind_and_storm
        && jonah_reprieve.is_ok()
        && relapse_verdict.is_err_and(|g| g.years_of_forbearance == YEARS_AFTER_JONAH)
        && patience.try_acquit_wicked("Assyria").is_err()
        && refuge_ok
        && flood_sweeps_foe
        && fallen_nineveh.is_empty_void_and_waste()
        && !is_better_than_no_amon(&nineveh_fort)
        && fig_fell
        && !fig_gate.standing
        && officials_remaining_at_sunrise(&captains) == 0
        && !dirge.healing_possible
        && dirge.nations_clap_hands;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn nahum_witness_and_delayed_justice() {
        let w = execute();
        amen!(w.id, 34);
        amen!(w.name, "Nahum");
        amen!(w.chapters_modeled, 3);
        amen!(w.passed);

        let patience = DivinePatience::revealed_to_nahum();
        let reprieve = patience
            .judge_nineveh(40, NinevehPosture::RepentantUnderJonah)
            .expect("repentant Nineveh under Jonah was spared");
        amen!(reprieve.city, "Nineveh");

        let guilt = patience
            .judge_nineveh(YEARS_AFTER_JONAH, NinevehPosture::RelapsedIntoBloodshed)
            .expect_err("relapsed Nineveh cannot be acquitted");
        amen!(guilt.years_of_forbearance, 100);
        amen!(guilt.decree, DIVINE_CHARACTER);
        amen!(patience.try_acquit_wicked("Bloody City").is_err());
    }

    #[test]
    fn stronghold_siege_and_no_amon_invariants() {
        let hold = Stronghold::enter("Faithful Remnant", true).expect("trusting enters stronghold");
        amen!(hold.promise, STRONGHOLD_PROMISE);
        let peace = hold.break_assyrian_yoke();
        amen!(peace.keep_solemn_feasts());
        amen!(peace.promise, GOOD_TIDINGS_ON_MOUNTAINS);
        amen!(
            Stronghold::enter("Wicked Counsellor", false)
                .expect_err("flood")
                .utter_end
        );

        let waste = Nineveh::fortified_capital()
            .open_river_gates()
            .dissolve_palace()
            .empty_lions_den();
        amen!(waste.is_empty_void_and_waste());

        let nineveh_profile = RiverFortress {
            name: "Nineveh",
            river_rampart: "Tigris",
            allies: 2,
            went_into_captivity: true,
        };
        amen!(!is_better_than_no_amon(&nineveh_profile));

        let mut stronghold = FirstripeFigFortress::build("Tigris Bastion");
        amen!(stronghold.standing);
        amen!(stronghold.shake());
        amen!(!stronghold.standing);

        let dirge = pronounce_final_dirge();
        amen!(!dirge.healing_possible);
        amen!(dirge.nations_clap_hands);
    }
}
