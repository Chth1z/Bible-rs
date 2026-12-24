//! # Book 74: 1 Esdras (9 Chapters)
//!
//! Greek Esdras from Josiah's great Passover through exile to the Second Temple
//! and Ezra's public reading of the Law:
//! - **Ch 1–2**: Josiah's unprecedented Passover (41,600 sacrifices), 70-year sabbath exile,
//!   and Cyrus's decree restoring all 5,469 Temple vessels.
//! - **Ch 3–4**: **Contest of the Three Guardsmen** before King Darius (`Wine` < `King`
//!   < `Women` < `Truth`), where Zerubbabel proves *"Great is Truth, and mighty above all
//!   things"* via custom [`Ord`] scoring and wins permission to rebuild Jerusalem.
//! - **Ch 5–9**: Return of 49,942 exiles, Ecbatana scroll discovery, Second Temple completion
//!   (23 Adar, Darius year 6), covenant reform, and Ezra's public Torah reading at the Water Gate.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;

use bible_core::{BookWitness, Word};

pub const BOOK_ID: u8 = 74;
pub const NAME: &str = "1 Esdras";
pub const CHAPTERS: u16 = 9;
pub const PATTERN: &str = "Three Guardsmen custom Ord debate / Sealed-to-Decree typestate / 5,469-vessel inventory & Torah reading";

pub const GREAT_IS_TRUTH: &str = "Great is Truth, and mighty above all things";
pub const SABBATH_EXILE_YEARS: u16 = 70;
pub const CYRUS_VESSEL_TOTAL: u32 = 5_469;

// --- Ch 1-2: Josiah's Passover, 70-Year Sabbath Exile, & Cyrus's 5,469 Vessels ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassoverOffering {
    pub lambs_and_kids: u32,
    pub calves: u32,
}

impl PassoverOffering {
    /// 1 Esdras 1:7-9, 20 — Josiah + leaders: 37,600 lambs/kids and 4,000 calves; unmatched since Samuel.
    pub const fn josiah_grand_passover() -> Self {
        Self {
            lambs_and_kids: 30_000 + 7_600,
            calves: 3_000 + 1_000,
        }
    }

    pub const fn total_sacrifices(&self) -> u32 {
        self.lambs_and_kids + self.calves
    }

    pub const fn unprecedented_since_samuel(&self) -> bool {
        self.lambs_and_kids == 37_600 && self.calves == 4_000
    }
}

/// 1 Esdras 1:57-58 — The land enjoyed its sabbaths until 70 years were completed.
pub const fn sabbath_exile_fulfilled(years_desolate: u16) -> bool {
    years_desolate >= SABBATH_EXILE_YEARS
}

/// 1 Esdras 2:13-14 — Vessels delivered by Mithridates to Sheshbazzar (5,469 total).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempleVesselInventory {
    pub golden_cups: u32,
    pub silver_cups: u32,
    pub silver_censers: u32,
    pub golden_bowls: u32,
    pub silver_bowls: u32,
    pub other_vessels: u32,
}

impl TempleVesselInventory {
    pub const fn cyrus_restoration() -> Self {
        Self {
            golden_cups: 1_000,
            silver_cups: 1_000,
            silver_censers: 29,
            golden_bowls: 30,
            silver_bowls: 2_410,
            other_vessels: 1_000,
        }
    }

    pub const fn total_vessels(&self) -> u32 {
        self.golden_cups
            + self.silver_cups
            + self.silver_censers
            + self.golden_bowls
            + self.silver_bowls
            + self.other_vessels
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkStatus {
    AuthorizedByCyrus,
    HaltedByOppositionLetter,
    ResumedUnderDarius,
}

// --- Ch 3-4: Contest of the Three Guardsmen before King Darius ---

/// Competing power claims debated before King Darius (1 Esdras 3-4):
/// ordered via custom [`Ord`] as `Wine < King < Women < Truth`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerClaim {
    Wine,
    King,
    Women,
    Truth,
}

impl PowerClaim {
    pub const ALL: [Self; 4] = [Self::Wine, Self::King, Self::Women, Self::Truth];

    pub const fn speaker(self) -> &'static str {
        match self {
            Self::Wine => "First Guardsman",
            Self::King => "Second Guardsman",
            Self::Women => "Zerubbabel (opening thesis)",
            Self::Truth => "Zerubbabel (climactic thesis)",
        }
    }

    pub const fn strength_rank(self) -> u8 {
        match self {
            Self::Wine => 1,
            Self::King => 2,
            Self::Women => 3,
            Self::Truth => 4,
        }
    }

    /// 1 Esdras 4:38 — Truth alone abides and conquers forevermore.
    pub const fn endures_forever(self) -> bool {
        matches!(self, Self::Truth)
    }

    pub const fn royal_acclamation(self) -> &'static str {
        match self {
            Self::Wine => "Wine overpowers the mind of every drinker",
            Self::King => "The king commands all men on land and sea",
            Self::Women => "Women bear kings and take the crown from his head",
            Self::Truth => GREAT_IS_TRUTH,
        }
    }
}

impl Ord for PowerClaim {
    fn cmp(&self, other: &Self) -> Ordering {
        self.strength_rank().cmp(&other.strength_rank())
    }
}

impl PartialOrd for PowerClaim {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Cross-Bible contract (1 Esdras 4:34-41): Truth strictly outranks Wine, King,
/// and Women, and alone endures eternally without unrighteousness.
pub const fn truth_triumphs_above_all() -> bool {
    let truth = PowerClaim::Truth.strength_rank();
    truth > PowerClaim::Wine.strength_rank()
        && truth > PowerClaim::King.strength_rank()
        && truth > PowerClaim::Women.strength_rank()
        && PowerClaim::Truth.endures_forever()
}

#[derive(Debug)]
pub struct SealedUnderPillow;
#[derive(Debug)]
pub struct SpokenBeforeCourt;
#[derive(Debug)]
pub struct VerdictProclaimed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildCommission {
    pub leader: &'static str,
    pub royal_sponsor: &'static str,
    pub acclamation: &'static str,
    pub jerusalem_authorized: bool,
    pub vessels_returned: bool,
    pub builders_tax_exempt: bool,
}

/// Typestate progression of the Three Guardsmen debate (1 Esdras 3:4-4:63):
/// `SealedUnderPillow` -> `SpokenBeforeCourt` -> `VerdictProclaimed`.
#[derive(Debug)]
pub struct GuardsmenContest<State> {
    pub king: &'static str,
    claims: Vec<PowerClaim>,
    winner: Option<PowerClaim>,
    _state: PhantomData<State>,
}

impl GuardsmenContest<SealedUnderPillow> {
    pub fn seal_sentences(king: &'static str) -> Self {
        Self {
            king,
            claims: vec![
                PowerClaim::Wine,
                PowerClaim::King,
                PowerClaim::Women,
                PowerClaim::Truth,
            ],
            winner: None,
            _state: PhantomData,
        }
    }

    pub fn claim_count(&self) -> usize {
        self.claims.len()
    }

    pub fn convene_royal_council(self) -> GuardsmenContest<SpokenBeforeCourt> {
        GuardsmenContest {
            king: self.king,
            claims: self.claims,
            winner: None,
            _state: PhantomData,
        }
    }
}

impl GuardsmenContest<SpokenBeforeCourt> {
    /// 1 Esdras 4:41-42 — All shout "Great is Truth!" as [`Ord::max`] crowns Truth.
    pub fn render_verdict(self) -> Result<GuardsmenContest<VerdictProclaimed>, &'static str> {
        let supreme = self
            .claims
            .iter()
            .copied()
            .max()
            .ok_or("No guardsman sentences submitted")?;
        if !supreme.endures_forever() || !truth_triumphs_above_all() {
            return Err("Only eternal Truth can triumph above all things");
        }
        Ok(GuardsmenContest {
            king: self.king,
            claims: self.claims,
            winner: Some(supreme),
            _state: PhantomData,
        })
    }
}

impl GuardsmenContest<VerdictProclaimed> {
    pub const fn winning_claim(&self) -> Option<PowerClaim> {
        self.winner
    }

    /// 1 Esdras 4:43-57 — Zerubbabel reminds Darius of his vow to rebuild Jerusalem.
    pub fn claim_jerusalem_vow(self) -> RebuildCommission {
        let winner = self.winner.unwrap_or(PowerClaim::Truth);
        RebuildCommission {
            leader: "Zerubbabel",
            royal_sponsor: self.king,
            acclamation: winner.royal_acclamation(),
            jerusalem_authorized: true,
            vessels_returned: true,
            builders_tax_exempt: true,
        }
    }
}

// --- Ch 5-9: Return of Exiles, Second Temple, & Ezra's Water-Gate Torah Reading ---

/// 1 Esdras 5:41-42, 6:23, 7:5-15 — Return census (49,942) and Second Temple completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestorationRecord {
    pub congregation: u32,
    pub servants: u32,
    pub singers: u32,
    pub archive_found_at: &'static str,
    pub darius_regnal_year: u8,
    pub day_of_adar: u8,
    pub work_status: WorkStatus,
    pub passover_celebrated: bool,
}

impl RestorationRecord {
    pub const fn completed_second_temple() -> Self {
        Self {
            congregation: 42_360,
            servants: 7_337,
            singers: 245,
            archive_found_at: "Ecbatana",
            darius_regnal_year: 6,
            day_of_adar: 23,
            work_status: WorkStatus::ResumedUnderDarius,
            passover_celebrated: true,
        }
    }

    pub const fn total_returnees(&self) -> u32 {
        self.congregation + self.servants + self.singers
    }
}

/// 1 Esdras 9:37-55 — Ezra reads the Law of Moses from a wooden pulpit while Levites explain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterGateReading {
    pub scribe: &'static str,
    pub law_scroll: Word,
    pub wooden_pulpit: bool,
    pub levites_teaching: u8,
    pub covenant_separated: bool,
    pub people_understood: bool,
}

impl WaterGateReading {
    pub const fn proclaim_torah() -> Self {
        Self {
            scribe: "Ezra",
            law_scroll: Word("The Law of Moses given by the Lord God of Israel"),
            wooden_pulpit: true,
            levites_teaching: 13,
            covenant_separated: true,
            people_understood: true,
        }
    }

    pub const fn is_faithful_renewal(&self) -> bool {
        self.wooden_pulpit
            && self.levites_teaching > 0
            && self.covenant_separated
            && self.people_understood
    }
}

pub fn execute() -> BookWitness {
    let passover = PassoverOffering::josiah_grand_passover();
    let ch1_2_ok = passover.unprecedented_since_samuel()
        && passover.total_sacrifices() == 41_600
        && sabbath_exile_fulfilled(SABBATH_EXILE_YEARS)
        && TempleVesselInventory::cyrus_restoration().total_vessels() == CYRUS_VESSEL_TOTAL
        && WorkStatus::AuthorizedByCyrus != WorkStatus::HaltedByOppositionLetter;

    let ch3_4_ok = GuardsmenContest::seal_sentences("Darius")
        .convene_royal_council()
        .render_verdict()
        .is_ok_and(|verdict| {
            let winner_is_truth = verdict.winning_claim() == Some(PowerClaim::Truth);
            let decree = verdict.claim_jerusalem_vow();
            winner_is_truth
                && truth_triumphs_above_all()
                && PowerClaim::Truth > PowerClaim::Women
                && PowerClaim::Women > PowerClaim::King
                && PowerClaim::King > PowerClaim::Wine
                && decree.jerusalem_authorized
                && decree.vessels_returned
                && decree.builders_tax_exempt
                && decree.acclamation == GREAT_IS_TRUTH
        });

    let temple = RestorationRecord::completed_second_temple();
    let reading = WaterGateReading::proclaim_torah();
    let ch5_9_ok = temple.total_returnees() == 49_942
        && temple.archive_found_at == "Ecbatana"
        && temple.darius_regnal_year == 6
        && temple.day_of_adar == 23
        && temple.work_status == WorkStatus::ResumedUnderDarius
        && temple.passover_celebrated
        && reading.is_faithful_renewal()
        && reading.scribe == "Ezra"
        && reading.law_scroll.0.contains("Law of Moses");

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        ch1_2_ok && ch3_4_ok && ch5_9_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_esdras_witness_and_guardsmen_ord_verdict() {
        const {
            assert!(truth_triumphs_above_all());
            assert!(
                TempleVesselInventory::cyrus_restoration().total_vessels() == CYRUS_VESSEL_TOTAL
            );
        }
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut claims = [
            PowerClaim::King,
            PowerClaim::Truth,
            PowerClaim::Wine,
            PowerClaim::Women,
        ];
        claims.sort();
        amen!(claims, PowerClaim::ALL);

        let sealed = GuardsmenContest::seal_sentences("Darius");
        amen!(sealed.claim_count(), 4);
        let verdict = sealed
            .convene_royal_council()
            .render_verdict()
            .expect("Truth wins");
        amen!(verdict.winning_claim(), Some(PowerClaim::Truth));
        let decree = verdict.claim_jerusalem_vow();
        amen!(decree.leader, "Zerubbabel");
        amen!(decree.acclamation, GREAT_IS_TRUTH);
    }

    #[test]
    fn exile_threshold_and_fleeting_claims_edge_cases() {
        amen!(!sabbath_exile_fulfilled(69));
        amen!(sabbath_exile_fulfilled(70));
        for claim in PowerClaim::ALL {
            amen!(claim.endures_forever() == (claim == PowerClaim::Truth));
            amen!(!claim.speaker().is_empty());
        }
        let empty = GuardsmenContest::<SpokenBeforeCourt> {
            king: "Darius",
            claims: Vec::new(),
            winner: None,
            _state: PhantomData,
        };
        amen!(empty.render_verdict().is_err());
        let mortal_only = GuardsmenContest::<SpokenBeforeCourt> {
            king: "Darius",
            claims: vec![PowerClaim::Wine, PowerClaim::King, PowerClaim::Women],
            winner: None,
            _state: PhantomData,
        };
        amen!(mortal_only.render_verdict().is_err());
    }
}
