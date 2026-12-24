//! Genesis 45 — Joseph Reveals Himself and Sends Wagons for Jacob.
//!
//! Models weeping reconciliation, causal reframing via `From<HumanSelling> for DivineSending`
//! ("God did send me before you to preserve life"), and royal provision of wagons for Jacob.

pub const CHAPTER: u8 = 45;
pub const TITLE: &str = "I Am Joseph: Providential Reframing and Wagons for Jacob";
pub const PATTERN: &str = "Causal Reframing (From Conversion), Disclosure State, and Provision";

/// Historical betrayal committed by Joseph's brothers at Dothan (Genesis 37:28, 45:4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HumanSelling {
    pub actors: &'static str,
    pub silver_pieces: u8,
    pub famine_years_elapsed: u8,
}

/// Providential mission: "God did send me before you to preserve life" (Genesis 45:5-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineSending {
    pub sender: &'static str,
    pub original_actors: &'static str,
    pub purpose: &'static str,
    pub famine_years_remaining: u8,
}

impl From<HumanSelling> for DivineSending {
    fn from(selling: HumanSelling) -> Self {
        Self {
            sender: "God",
            original_actors: selling.actors,
            purpose: "To preserve life",
            famine_years_remaining: 7_u8.saturating_sub(selling.famine_years_elapsed),
        }
    }
}

/// Whether Joseph remains disguised as Egyptian ruler or stands revealed as brother.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisclosureState {
    ConcealedRuler,
    RevealedBrother,
}

/// Royal supplies dispatched from Pharaoh's court to bring Jacob down to Goshen (Gen 45:19-23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WagonsDispatch {
    pub wagons_for_jacob: u8,
    pub benjamin_silver: u16,
    pub benjamin_raiments: u8,
    pub promised_land: &'static str,
}

/// State of Joseph's disclosure and family reconciliation (Genesis 45:1-15).
#[derive(Debug, PartialEq, Eq)]
pub struct Reconciliation {
    pub state: DisclosureState,
    pub wept_aloud: bool,
    pub brothers_kissed: u8,
    pub mission: Option<DivineSending>,
}

impl Reconciliation {
    pub const fn before_disclosure() -> Self {
        Self {
            state: DisclosureState::ConcealedRuler,
            wept_aloud: false,
            brothers_kissed: 0,
            mission: None,
        }
    }

    /// Dismisses attendants, weeps aloud, reframes causality, and dispatches Pharaoh's wagons.
    pub fn reveal_self(&mut self, betrayal: HumanSelling) -> WagonsDispatch {
        self.state = DisclosureState::RevealedBrother;
        self.wept_aloud = true;
        self.brothers_kissed = 11;
        self.mission = Some(DivineSending::from(betrayal));
        WagonsDispatch {
            wagons_for_jacob: 10,
            benjamin_silver: 300,
            benjamin_raiments: 5,
            promised_land: "Goshen",
        }
    }
}

pub fn execute() -> bool {
    let betrayal = HumanSelling {
        actors: "Brothers",
        silver_pieces: 20,
        famine_years_elapsed: 2,
    };
    let mut reconciliation = Reconciliation::before_disclosure();
    let dispatch = reconciliation.reveal_self(betrayal);
    let Some(mission) = reconciliation.mission else {
        return false;
    };

    reconciliation.state == DisclosureState::RevealedBrother
        && reconciliation.wept_aloud
        && reconciliation.brothers_kissed == 11
        && betrayal.silver_pieces == 20
        && mission.sender == "God"
        && mission.purpose == "To preserve life"
        && mission.famine_years_remaining == 5
        && dispatch.wagons_for_jacob == 10
        && dispatch.benjamin_silver == 300
        && dispatch.benjamin_raiments == 5
        && dispatch.promised_land == "Goshen"
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn joseph_reveals_himself_and_reframes_selling_as_sending() {
        amen!(CHAPTER, 45);
        amen!(execute());
        let sending: DivineSending = HumanSelling {
            actors: "Brothers",
            silver_pieces: 20,
            famine_years_elapsed: 2,
        }
        .into();
        amen!(sending.sender, "God");
        amen!(sending.famine_years_remaining, 5);
    }
}
