//! # Book 3: Leviticus (`Vayikra`, 27 Chapters)
//!
//! Five Levitical offerings, priestly consecration & Nadab/Abihu's `StrangeFireError`,
//! Clean/Unclean purity typestate, Day of Atonement borrowing `&[Sin]` for a temporary
//! [`AnnualCovering`] alongside the Azazel scapegoat ownership move, the Holiness Code,
//! all seven Feasts of the LORD, and the 50-year Jubilee debt & land reset.

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Sin};

pub const BOOK_ID: u8 = 3;
pub const NAME: &str = "Leviticus";
pub const CHAPTERS: u16 = 27;
pub const PATTERN: &str = "Purity typestate / Borrowed &[Sin] annual covering / Azazel scapegoat move / 50-year Jubilee reset";

pub const LIFE_IN_THE_BLOOD: &str = "For the life of the flesh is in the blood";
pub const HOLINESS_MANDATE: &str = "Ye shall be holy: for I the LORD your God am holy";
pub const LOVE_THY_NEIGHBOUR: &str = "Thou shalt love thy neighbour as thyself";

pub const SABBATICAL_CYCLE: u16 = 7;
pub const JUBILEE_YEAR: u16 = SABBATICAL_CYCLE * SABBATICAL_CYCLE + 1;

// --- Ch 1-7: All Five Levitical Offerings ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeviticalOffering {
    Burnt,
    Grain,
    Peace,
    SinOffering,
    GuiltOffering,
}

impl LeviticalOffering {
    pub const ALL: [Self; 5] = [
        Self::Burnt,
        Self::Grain,
        Self::Peace,
        Self::SinOffering,
        Self::GuiltOffering,
    ];

    pub const fn requires_blood(self) -> bool {
        !matches!(self, Self::Grain)
    }

    pub const fn is_mandatory_expiation(self) -> bool {
        matches!(self, Self::SinOffering | Self::GuiltOffering)
    }

    pub const fn reference(self) -> &'static str {
        match self {
            Self::Burnt => "Leviticus 1",
            Self::Grain => "Leviticus 2",
            Self::Peace => "Leviticus 3",
            Self::SinOffering => "Leviticus 4",
            Self::GuiltOffering => "Leviticus 5-6",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfferingReceipt {
    pub offering: LeviticalOffering,
    pub sweet_savour: bool,
    pub reference: &'static str,
}

/// Leviticus 1:3, 22:20 - Rejects any blemished offering.
pub const fn present_offering(
    offering: LeviticalOffering,
    without_blemish: bool,
) -> Result<OfferingReceipt, &'static str> {
    if !without_blemish {
        return Err("Leviticus 22:20 - Blemished offering is not acceptable");
    }
    Ok(OfferingReceipt {
        offering,
        sweet_savour: !offering.is_mandatory_expiation(),
        reference: offering.reference(),
    })
}

// --- Ch 8-10: Priestly Consecration & Nadab/Abihu Strange Fire Error ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireSource {
    BrazenAltarOfLord,
    UnauthorizedStrangeFire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptedIncense {
    pub priest: &'static str,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrangeFireError {
    pub offender: &'static str,
    pub reference: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsecratedPriest {
    pub name: &'static str,
    pub consecration_days: u8,
}

impl ConsecratedPriest {
    /// Leviticus 8:33-35 - Seven days of consecration required at the tabernacle door.
    pub const fn consecrate(name: &'static str, days_completed: u8) -> Result<Self, &'static str> {
        if days_completed < 7 {
            return Err("Leviticus 8:33 - Seven days required for consecration");
        }
        Ok(Self {
            name,
            consecration_days: days_completed,
        })
    }

    /// Leviticus 10:1-2 - Unauthorized fire yields `Err(StrangeFireError)`.
    pub fn offer_incense(&self, source: FireSource) -> Result<AcceptedIncense, StrangeFireError> {
        match source {
            FireSource::BrazenAltarOfLord => Ok(AcceptedIncense {
                priest: self.name,
                reference: "Leviticus 16:12",
            }),
            FireSource::UnauthorizedStrangeFire => Err(StrangeFireError {
                offender: self.name,
                reference: "Leviticus 10:1-2",
            }),
        }
    }
}

// --- Ch 11-15: Clean vs. Unclean Purity Typestate ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandAnimal {
    pub split_hoof: bool,
    pub chews_cud: bool,
}

impl LandAnimal {
    pub const fn is_clean(&self) -> bool {
        self.split_hoof && self.chews_cud
    }
}

#[derive(Debug)]
pub struct Unclean;
#[derive(Debug)]
pub struct Clean;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabernacleAccess {
    pub worshipper: &'static str,
    pub reference: &'static str,
}

/// Leviticus 11-15 - Purity typestate guarding access to the Tabernacle.
///
/// An [`Unclean`] worshipper cannot call `enter_tabernacle()` without first
/// transitioning to `Worshipper<Clean>` via [`Worshipper::wash_and_offer`]:
///
/// ```compile_fail
/// use bible_torah::leviticus::{Unclean, Worshipper};
///
/// let unclean: Worshipper<Unclean> = Worshipper::defiled("Israelite");
/// let _access = unclean.enter_tabernacle();
/// ```
#[derive(Debug)]
pub struct Worshipper<State> {
    pub name: &'static str,
    _state: PhantomData<State>,
}

impl Worshipper<Unclean> {
    pub const fn defiled(name: &'static str) -> Self {
        Self {
            name,
            _state: PhantomData,
        }
    }

    pub fn wash_and_offer(self) -> Worshipper<Clean> {
        Worshipper {
            name: self.name,
            _state: PhantomData,
        }
    }
}

impl Worshipper<Clean> {
    pub fn enter_tabernacle(self) -> TabernacleAccess {
        TabernacleAccess {
            worshipper: self.name,
            reference: "Leviticus 15:31",
        }
    }
}

// --- Ch 16: Day of Atonement — Borrowed `&[Sin]` Covering & Azazel Move ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoatLot {
    LordsGoat,
    AzazelScapegoat,
}

/// Cross-Bible contract proving Mosaic sacrifices only borrow `&[Sin]` for a yearly cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnualCovering {
    pub sins_covered_for_one_year: usize,
    pub permanently_removed: bool,
    pub reference: &'static str,
}

/// Leviticus 16:30, 34 (Hebrews 10:4) - Borrows `&[Sin]` and cannot move `Vec<Sin>`
/// into `bible_core::Salvation`; sets `permanently_removed: false`.
pub fn day_of_atonement_cover(sins: &[Sin]) -> AnnualCovering {
    AnnualCovering {
        sins_covered_for_one_year: sins.len(),
        permanently_removed: false,
        reference: "Leviticus 16:30, 34",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LordsGoatOffering {
    pub lot: GoatLot,
    pub sprinkled_on_mercy_seat: bool,
    pub covering: AnnualCovering,
}

pub fn sacrifice_lords_goat(sins: &[Sin]) -> LordsGoatOffering {
    LordsGoatOffering {
        lot: GoatLot::LordsGoat,
        sprinkled_on_mercy_seat: true,
        covering: day_of_atonement_cover(sins),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildernessExile {
    pub lot: GoatLot,
    pub sins_carried_out_of_camp: usize,
    pub reference: &'static str,
}

/// Leviticus 16:21-22 - Ownership move transferring confessed sins onto the Azazel scapegoat.
pub fn send_scapegoat(sins: Vec<Sin>) -> WildernessExile {
    let count = sins.len();
    drop(sins);
    WildernessExile {
        lot: GoatLot::AzazelScapegoat,
        sins_carried_out_of_camp: count,
        reference: "Leviticus 16:21-22",
    }
}

// --- Ch 17-25: Holiness Code, All 7 Feasts of the LORD, & 50-Year Jubilee ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarvestField {
    pub total_sheaves: u32,
    pub corners_left_for_poor: u32,
}

impl HarvestField {
    /// Leviticus 19:9-10 - Leave the corners of the harvest for the poor and stranger.
    pub const fn honors_gleaning_command(&self) -> bool {
        self.corners_left_for_poor > 0 && self.corners_left_for_poor < self.total_sheaves
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeastOfTheLord {
    Passover,
    UnleavenedBread,
    Firstfruits,
    Pentecost,
    Trumpets,
    Atonement,
    Tabernacles,
}

impl FeastOfTheLord {
    pub const ALL: [Self; 7] = [
        Self::Passover,
        Self::UnleavenedBread,
        Self::Firstfruits,
        Self::Pentecost,
        Self::Trumpets,
        Self::Atonement,
        Self::Tabernacles,
    ];

    pub const fn hebrew_month(self) -> u8 {
        match self {
            Self::Passover | Self::UnleavenedBread | Self::Firstfruits => 1,
            Self::Pentecost => 3,
            Self::Trumpets | Self::Atonement | Self::Tabernacles => 7,
        }
    }

    pub const fn is_spring_feast(self) -> bool {
        self.hebrew_month() <= 3
    }
}

pub fn is_sabbatical_year(year: u16) -> bool {
    year > 0 && year.is_multiple_of(SABBATICAL_CYCLE)
}

pub fn is_jubilee_year(year: u16) -> bool {
    year > 0 && year.is_multiple_of(JUBILEE_YEAR)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AncestralHolding {
    pub ancestral_clan: &'static str,
    pub current_holder: &'static str,
    pub debt_shekels: u32,
    pub indentured_servants: u16,
}

impl AncestralHolding {
    /// Leviticus 25:10-13 - On the 50th year (7*7+1), debts reset to 0 and land returns home.
    pub fn proclaim_jubilee(&mut self, year: u16) -> bool {
        if !is_jubilee_year(year) {
            return false;
        }
        self.debt_shekels = 0;
        self.current_holder = self.ancestral_clan;
        self.indentured_servants = 0;
        true
    }
}

pub fn execute() -> BookWitness {
    let offerings_ok = LeviticalOffering::ALL
        .iter()
        .all(|&o| present_offering(o, true).is_ok())
        && present_offering(LeviticalOffering::Burnt, false).is_err()
        && !LeviticalOffering::Grain.requires_blood()
        && LeviticalOffering::SinOffering.is_mandatory_expiation();

    let incense_ok = ConsecratedPriest::consecrate("Aaron", 7)
        .is_ok_and(|p| p.offer_incense(FireSource::BrazenAltarOfLord).is_ok())
        && ConsecratedPriest::consecrate("Nadab", 7).is_ok_and(|p| {
            p.offer_incense(FireSource::UnauthorizedStrangeFire)
                == Err(StrangeFireError {
                    offender: "Nadab",
                    reference: "Leviticus 10:1-2",
                })
        });

    let ox = LandAnimal {
        split_hoof: true,
        chews_cud: true,
    };
    let swine = LandAnimal {
        split_hoof: true,
        chews_cud: false,
    };
    let access = Worshipper::defiled("Cleansed Leper")
        .wash_and_offer()
        .enter_tabernacle();
    let purity_ok = ox.is_clean() && !swine.is_clean() && access.reference == "Leviticus 15:31";

    let sins = vec![
        Sin::new("Leviticus 16:16", "Uncleanness of Israel"),
        Sin::new("Leviticus 16:21", "All transgressions in all their sins"),
    ];
    let lords_goat = sacrifice_lords_goat(&sins);
    let covering_ok = lords_goat.sprinkled_on_mercy_seat
        && lords_goat.covering.sins_covered_for_one_year == 2
        && !lords_goat.covering.permanently_removed;
    let exile = send_scapegoat(sins);

    let field = HarvestField {
        total_sheaves: 100,
        corners_left_for_poor: 12,
    };
    let holiness_ok = field.honors_gleaning_command()
        && LIFE_IN_THE_BLOOD.contains("blood")
        && LOVE_THY_NEIGHBOUR.contains("neighbour")
        && HOLINESS_MANDATE.contains("holy");

    let spring = FeastOfTheLord::ALL
        .iter()
        .filter(|f| f.is_spring_feast())
        .count();
    let autumn = FeastOfTheLord::ALL
        .iter()
        .filter(|f| !f.is_spring_feast())
        .count();

    let mut holding = AncestralHolding {
        ancestral_clan: "Ephraim",
        current_holder: "Creditor",
        debt_shekels: 500,
        indentured_servants: 4,
    };
    let jubilee_ok = is_sabbatical_year(7)
        && !holding.proclaim_jubilee(49)
        && holding.proclaim_jubilee(JUBILEE_YEAR)
        && holding.debt_shekels == 0
        && holding.current_holder == "Ephraim"
        && holding.indentured_servants == 0;

    let passed = offerings_ok
        && incense_ok
        && purity_ok
        && covering_ok
        && exile.sins_carried_out_of_camp == 2
        && holiness_ok
        && spring == 4
        && autumn == 3
        && jubilee_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn leviticus_witness_and_day_of_atonement_borrow_semantics() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let sins = vec![
            Sin::new("Leviticus 4:2", "Sin through ignorance"),
            Sin::new("Leviticus 5:1", "Withheld testimony"),
        ];
        let covering = day_of_atonement_cover(&sins);
        amen!(covering.sins_covered_for_one_year, 2);
        amen!(!covering.permanently_removed);
        amen!(sins.len(), 2);

        let exile = send_scapegoat(sins);
        amen!(exile.lot, GoatLot::AzazelScapegoat);
        amen!(exile.sins_carried_out_of_camp, 2);
    }

    #[test]
    fn strange_fire_and_jubilee_edge_cases() {
        amen!(ConsecratedPriest::consecrate("Novice", 6).is_err());
        let abihu = ConsecratedPriest::consecrate("Abihu", 7).expect("consecrated priest");
        let err = abihu
            .offer_incense(FireSource::UnauthorizedStrangeFire)
            .expect_err("rejected");
        amen!(err.offender, "Abihu");

        amen!(JUBILEE_YEAR, 50);
        amen!(!is_sabbatical_year(0));
        amen!(is_sabbatical_year(49));
        amen!(!is_jubilee_year(0));
        amen!(!is_jubilee_year(49));
        amen!(is_jubilee_year(50));

        let mut land = AncestralHolding {
            ancestral_clan: "Judah",
            current_holder: "Buyer",
            debt_shekels: 1_200,
            indentured_servants: 2,
        };
        amen!(!land.proclaim_jubilee(49));
        amen!(land.debt_shekels, 1_200);
        amen!(land.proclaim_jubilee(50));
        amen!(land.debt_shekels, 0);
        amen!(land.current_holder, "Judah");
    }
}
