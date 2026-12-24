//! # Book 8: Ruth (4 Chapters)
//!
//! Covenant loyalty (`hesed`) and the Kinsman-Redeemer (`Goel`) during the days of the Judges:
//! - Ch 1: Famine in Bethlehem, Naomi's bitterness (`Mara`), and Ruth's unbreakable vow
//!   ("Whither thou goest, I will go").
//! - Ch 2: Levitical field-edge gleaning via immutable slice partitioning ([`glean_field_edges`]).
//! - Ch 3: Threshing floor petition ("spread thy skirt over thine handmaid") and six measures of barley.
//! - Ch 4: Boaz as [`BoazGoel`] redeeming [`ForfeitedEstate`] by ownership move after the nearer
//!   kinsman's [`SandalReceipt`] transfer, restoring Naomi and establishing `Boaz -> Obed -> Jesse -> David`.

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 8;
pub const NAME: &str = "Ruth";
pub const CHAPTERS: u16 = 4;
pub const PATTERN: &str = "Irrevocable covenant vow / Levitical slice gleaning / Non-Copy ForfeitedEstate move redemption / Sandal transfer / Davidic lineage";

/// Ruth 1:16 — Ruth's unbreakable covenant vow to Naomi and the God of Israel.
pub const RUTH_COVENANT_VOW: &str = "Whither thou goest, I will go; and where thou lodgest, I will lodge: thy people shall be my people, and thy God my God";

/// Ruth 4:18-22 — The ten generations from Pharez to King David.
pub const PEREZ_TO_DAVID: [&str; 10] = [
    "Pharez",
    "Hezron",
    "Ram",
    "Amminadab",
    "Nahshon",
    "Salmon",
    "Boaz",
    "Obed",
    "Jesse",
    "David",
];

// --- Ch 1: Naomi/Mara Bitterness & Ruth's Unbreakable Covenant Vow ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NaomiName {
    Naomi,
    Mara,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Naomi {
    pub called: NaomiName,
    pub went_out_full: bool,
    pub returned_empty: bool,
    pub nurse_to_grandson: Option<&'static str>,
}

impl Naomi {
    /// Ruth 1:20-21 — "Call me not Naomi, call me Mara: for the Almighty hath dealt very bitterly with me."
    pub const fn return_from_moab() -> Self {
        Self {
            called: NaomiName::Mara,
            went_out_full: true,
            returned_empty: true,
            nurse_to_grandson: None,
        }
    }

    /// Ruth 4:14-17 — Naomi nurses Obed in her bosom; bitterness gives way to restoration.
    pub fn restore_with_grandson(&mut self, child: &'static str) {
        self.called = NaomiName::Naomi;
        self.returned_empty = false;
        self.nurse_to_grandson = Some(child);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoabRoadDecision {
    ReturnToMoab,
    CleaveToNaomi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantVow {
    pub speaker: &'static str,
    pub oath: &'static str,
    pub adopted_people: &'static str,
    pub confessed_god: &'static str,
    pub irrevocable_until_death: bool,
}

/// Ruth 1:14-17 — Orpah returns to Moab; Ruth cleaves to Naomi under an unbreakable vow.
pub const fn decide_on_moab_road(
    daughter_in_law: &'static str,
    decision: MoabRoadDecision,
) -> Option<CovenantVow> {
    match decision {
        MoabRoadDecision::ReturnToMoab => None,
        MoabRoadDecision::CleaveToNaomi => Some(CovenantVow {
            speaker: daughter_in_law,
            oath: RUTH_COVENANT_VOW,
            adopted_people: "Israel",
            confessed_god: "The LORD",
            irrevocable_until_death: true,
        }),
    }
}

// --- Ch 2: Levitical Field-Edge Gleaning Slice (`glean_field_edges`) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestSheaf {
    Barley,
    Wheat,
    HandfulDroppedOnPurpose,
}

/// Immutable partition of Boaz's field enforcing Leviticus 19:9-10 and Ruth 2:2-17.
#[derive(Debug, PartialEq, Eq)]
pub struct GleanedField<'a, T> {
    pub left_edge: &'a [T],
    pub reaped_center: &'a [T],
    pub right_edge: &'a [T],
}

impl<T> GleanedField<'_, T> {
    pub const fn gleanable_sheaves(&self) -> usize {
        self.left_edge.len() + self.right_edge.len()
    }
    pub const fn total_sheaves(&self) -> usize {
        self.left_edge.len() + self.reaped_center.len() + self.right_edge.len()
    }
}

/// Ruth 2:2-17 — Splits a harvest field into protected gleaning edges and a reaped center.
pub fn glean_field_edges<T>(field: &[T], edge_width: usize) -> GleanedField<'_, T> {
    let total = field.len();
    if edge_width.saturating_mul(2) >= total {
        let (left_edge, right_edge) = field.split_at(total / 2);
        return GleanedField {
            left_edge,
            reaped_center: &[],
            right_edge,
        };
    }
    let (left_edge, rest) = field.split_at(edge_width);
    let (reaped_center, right_edge) = rest.split_at(rest.len() - edge_width);
    GleanedField {
        left_edge,
        reaped_center,
        right_edge,
    }
}

// --- Ch 3: Threshing Floor Petition & Six Measures of Barley ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreshingFloorPledge {
    pub petitioner: &'static str,
    pub asked_for_redeemer_wing: bool,
    pub six_measures_of_barley: u8,
    pub nearer_kinsman_acknowledged: bool,
}

impl ThreshingFloorPledge {
    /// Ruth 3:9-18 — Ruth appeals to Boaz as Goel; Boaz sends her home with six measures of barley.
    pub const fn spread_thy_skirt() -> Self {
        Self {
            petitioner: "Ruth",
            asked_for_redeemer_wing: true,
            six_measures_of_barley: 6,
            nearer_kinsman_acknowledged: true,
        }
    }
}

// --- Ch 4: Boaz as Goel (Kinsman-Redeemer), Sandal Transfer, & Davidic Lineage ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedemptionError {
    InsufficientElders { seated: u8, required: u8 },
    NotAKinsman,
}

/// Forfeited inheritance of Elimelech and Mahlon awaiting a Kinsman-Redeemer (`Goel`).
///
/// Intentionally neither `Copy` nor `Clone`: once ownership of `ForfeitedEstate` moves into
/// [`BoazGoel::redeem_at_gate`] with the nearer kinsman's [`SandalReceipt`] (Ruth 4:7-10),
/// the forfeited estate is permanently consumed and cannot be reclaimed or reused.
///
/// ```compile_fail
/// use bible_history::ruth::{BoazGoel, ForfeitedEstate, NearerKinsman};
///
/// let estate = ForfeitedEstate::of_elimelech();
/// let sandal = NearerKinsman::at_bethlehem_gate().decline_and_draw_off_sandal();
/// let _redeemed = BoazGoel::new().redeem_at_gate(estate, sandal);
/// let _reclaimed = estate.parcel; // Compile error: use of moved value `estate`!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ForfeitedEstate {
    pub parcel: &'static str,
    pub deceased_lineage: &'static str,
    pub widow_to_raise_name: &'static str,
}

impl ForfeitedEstate {
    pub const fn of_elimelech() -> Self {
        Self {
            parcel: "Parcel of land of our brother Elimelech in Bethlehem",
            deceased_lineage: "Elimelech and Mahlon",
            widow_to_raise_name: "Ruth the Moabitess",
        }
    }
}

/// Legal attestation in Israel for redeeming and exchanging (Ruth 4:7-8).
/// Non-`Copy` and sealed so the nearer kinsman's sandal transfer cannot be forged.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SandalReceipt {
    pub relinquished_by: &'static str,
    pub elders_witnessing: u8,
    pub reference: &'static str,
}

/// Unnamed nearer kinsman who declines lest he mar his own inheritance (Ruth 4:1-8).
#[derive(Debug, PartialEq, Eq)]
pub struct NearerKinsman {
    pub elders_witnessing: u8,
}

impl NearerKinsman {
    pub const fn at_bethlehem_gate() -> Self {
        Self {
            elders_witnessing: 10,
        }
    }

    pub const fn before_elders(elders: u8) -> Result<Self, RedemptionError> {
        if elders < 10 {
            Err(RedemptionError::InsufficientElders {
                seated: elders,
                required: 10,
            })
        } else {
            Ok(Self {
                elders_witnessing: elders,
            })
        }
    }

    /// Ruth 4:6-8 — Draws off his shoe to transfer the right of redemption by value.
    pub const fn decline_and_draw_off_sandal(self) -> SandalReceipt {
        SandalReceipt {
            relinquished_by: "Nearer kinsman",
            elders_witnessing: self.elders_witnessing,
            reference: "Ruth 4:7-8",
        }
    }
}

/// Boaz acting as Goel (Kinsman-Redeemer): near of kin, able, and willing to redeem.
#[derive(Debug, PartialEq, Eq)]
pub struct BoazGoel {
    pub name: &'static str,
    pub near_kinsman: bool,
    pub able_and_willing: bool,
}

impl Default for BoazGoel {
    fn default() -> Self {
        Self::new()
    }
}

impl BoazGoel {
    pub const fn new() -> Self {
        Self {
            name: "Boaz",
            near_kinsman: true,
            able_and_willing: true,
        }
    }

    pub const fn verify_eligibility(near_kinsman: bool, elders: u8) -> Result<(), RedemptionError> {
        if !near_kinsman {
            Err(RedemptionError::NotAKinsman)
        } else if elders < 10 {
            Err(RedemptionError::InsufficientElders {
                seated: elders,
                required: 10,
            })
        } else {
            Ok(())
        }
    }

    /// Ruth 4:9-13 — Consumes [`ForfeitedEstate`] and [`SandalReceipt`] by ownership move,
    /// permanently redeeming Elimelech's estate and marrying Ruth.
    pub fn redeem_at_gate(self, estate: ForfeitedEstate, sandal: SandalReceipt) -> RedeemedEstate {
        assert!(self.near_kinsman && self.able_and_willing);
        assert!(sandal.elders_witnessing >= 10);
        RedeemedEstate {
            parcel: estate.parcel,
            redeemer: self.name,
            bride: estate.widow_to_raise_name,
            elders_witnessing: sandal.elders_witnessing,
            attestation: sandal.reference,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RedeemedEstate {
    pub parcel: &'static str,
    pub redeemer: &'static str,
    pub bride: &'static str,
    pub elders_witnessing: u8,
    pub attestation: &'static str,
}

impl RedeemedEstate {
    /// Ruth 4:13-22 — Establishes the royal line `Boaz -> Obed -> Jesse -> David`.
    pub const fn establish_davidic_lineage(&self) -> DavidicLineage {
        DavidicLineage {
            boaz: self.redeemer,
            obed: "Obed",
            jesse: "Jesse",
            david: "David",
            ten_generations: &PEREZ_TO_DAVID,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DavidicLineage {
    pub boaz: &'static str,
    pub obed: &'static str,
    pub jesse: &'static str,
    pub david: &'static str,
    pub ten_generations: &'static [&'static str; 10],
}

impl DavidicLineage {
    pub const fn closing_chain(&self) -> [&'static str; 4] {
        [self.boaz, self.obed, self.jesse, self.david]
    }
}

/// Executes and verifies the complete 4-chapter Ruth witness.
pub fn execute() -> BookWitness {
    let mut naomi = Naomi::return_from_moab();
    let ch1_ok = naomi.called == NaomiName::Mara
        && naomi.returned_empty
        && decide_on_moab_road("Orpah", MoabRoadDecision::ReturnToMoab).is_none()
        && decide_on_moab_road("Ruth", MoabRoadDecision::CleaveToNaomi)
            .is_some_and(|v| v.oath == RUTH_COVENANT_VOW && v.irrevocable_until_death);

    let field = [
        HarvestSheaf::Barley,
        HarvestSheaf::HandfulDroppedOnPurpose,
        HarvestSheaf::Barley,
        HarvestSheaf::Wheat,
        HarvestSheaf::Barley,
        HarvestSheaf::Wheat,
        HarvestSheaf::HandfulDroppedOnPurpose,
        HarvestSheaf::Barley,
    ];
    let gleaned = glean_field_edges(&field, 2);
    let ch2_ok = gleaned.left_edge.len() == 2
        && gleaned.reaped_center.len() == 4
        && gleaned.right_edge.len() == 2
        && gleaned.gleanable_sheaves() == 4
        && gleaned.total_sheaves() == field.len();

    let pledge = ThreshingFloorPledge::spread_thy_skirt();
    let ch3_ok = pledge.asked_for_redeemer_wing
        && pledge.six_measures_of_barley == 6
        && pledge.nearer_kinsman_acknowledged;

    let estate = ForfeitedEstate::of_elimelech();
    let sandal = NearerKinsman::at_bethlehem_gate().decline_and_draw_off_sandal();
    let redeemed = BoazGoel::new().redeem_at_gate(estate, sandal);
    let lineage = redeemed.establish_davidic_lineage();
    naomi.restore_with_grandson(lineage.obed);

    let ch4_ok = redeemed.redeemer == "Boaz"
        && redeemed.elders_witnessing == 10
        && redeemed.attestation == "Ruth 4:7-8"
        && naomi.called == NaomiName::Naomi
        && !naomi.returned_empty
        && naomi.nurse_to_grandson == Some("Obed")
        && lineage.closing_chain() == ["Boaz", "Obed", "Jesse", "David"]
        && lineage.ten_generations[0] == "Pharez"
        && lineage.ten_generations[9] == "David";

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
    fn ruth_witness_vow_and_davidic_lineage() {
        let w = execute();
        amen!(w.passed);
        amen!(w.id, BOOK_ID);
        amen!(w.name, NAME);
        amen!(w.chapters_modeled, CHAPTERS);

        let vow =
            decide_on_moab_road("Ruth", MoabRoadDecision::CleaveToNaomi).expect("Ruth cleaves");
        amen!(vow.oath, RUTH_COVENANT_VOW);
        amen!(vow.irrevocable_until_death);
        amen!(decide_on_moab_road("Orpah", MoabRoadDecision::ReturnToMoab).is_none());

        let estate = ForfeitedEstate::of_elimelech();
        let sandal = NearerKinsman::before_elders(10)
            .expect("10 elders")
            .decline_and_draw_off_sandal();
        let redeemed = BoazGoel::default().redeem_at_gate(estate, sandal);
        amen!(
            redeemed.establish_davidic_lineage().closing_chain(),
            ["Boaz", "Obed", "Jesse", "David"]
        );
    }

    #[test]
    fn gleaning_edge_cases_and_redemption_guards() {
        let empty: [HarvestSheaf; 0] = [];
        let g_empty = glean_field_edges(&empty, 2);
        amen!(g_empty.gleanable_sheaves(), 0);
        amen!(g_empty.total_sheaves(), 0);

        let tiny = [
            HarvestSheaf::Barley,
            HarvestSheaf::Wheat,
            HarvestSheaf::Barley,
        ];
        let g_tiny = glean_field_edges(&tiny, 2);
        amen!(g_tiny.reaped_center.is_empty());
        amen!(g_tiny.gleanable_sheaves(), 3);
        amen!(glean_field_edges(&tiny, usize::MAX).gleanable_sheaves(), 3);

        amen!(
            NearerKinsman::before_elders(9),
            Err(RedemptionError::InsufficientElders {
                seated: 9,
                required: 10
            })
        );
        amen!(
            BoazGoel::verify_eligibility(false, 10),
            Err(RedemptionError::NotAKinsman)
        );
        amen!(
            BoazGoel::verify_eligibility(true, 5),
            Err(RedemptionError::InsufficientElders {
                seated: 5,
                required: 10
            })
        );
        amen!(BoazGoel::verify_eligibility(true, 10), Ok(()));
    }
}
