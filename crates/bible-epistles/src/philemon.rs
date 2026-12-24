//! # Book 57: Philemon (1 Chapter, Complete 25 Verses)
//!
//! The 25-verse masterpiece of substitutionary imputation: Paul the prisoner entreating
//! Philemon for love's sake rather than by apostolic command (vv. 1-9), Onesimus
//! ("Profitable") transformed via ownership typestate from `RunawaySlave` to
//! `BegottenInBonds` to `BelovedBrother` (vv. 10-16), Paul's explicit accounting transfer
//! (`charge_to_pauls_account`: zeroes `onesimus_debt` and adds the exact amount to
//! `paul_account_debt`, "put that on mine account", vv. 17-19), voluntary obedience
//! without compulsion, lodging request, and greetings from five fellowlabourers (vv. 20-25).

use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 57;
pub const NAME: &str = "Philemon";
pub const CHAPTERS: u16 = 1;
pub const VERSES: u8 = 25;
pub const PATTERN: &str = "Onesimus RunawaySlave -> BelovedBrother typestate / ImputationLedger debt zeroing onto Paul's account";

pub const PUT_ON_MINE_ACCOUNT: &str =
    "If he hath wronged thee, or oweth thee ought, put that on mine account";
pub const HANDWRITTEN_REPAY_PLEDGE: &str =
    "I Paul have written it with mine own hand, I will repay it";
pub const BROTHER_BELOVED_VERSE: &str =
    "Not now as a servant, but above a servant, a brother beloved";

/// Phlm 1:23-24 - Five fellow-prisoners and fellowlabourers sending salutations.
pub const FELLOW_GREETERS: [&str; 5] = ["Epaphras", "Marcus", "Aristarchus", "Demas", "Lucas"];

// --- vv. 1-9: Household Church, Refreshed Hearts, & Appeal for Love's Sake ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdRecipients {
    pub master: &'static str,
    pub sister: &'static str,
    pub fellowsoldier: &'static str,
    pub church_in_house: bool,
    pub saints_hearts_refreshed: bool,
}

impl HouseholdRecipients {
    /// Phlm 1:1-7 - Greeting to Philemon, Apphia, Archippus, and the house church.
    pub const fn colossian_house_church() -> Self {
        Self {
            master: "Philemon",
            sister: "Apphia",
            fellowsoldier: "Archippus",
            church_in_house: true,
            saints_hearts_refreshed: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppealMode {
    CommandByApostolicBoldness,
    BeseechForLovesSake,
}

impl AppealMode {
    /// Phlm 1:8-9, 14 - Paul sets aside compulsion so Philemon's goodness is voluntary.
    pub const fn honors_voluntary_love(self) -> bool {
        matches!(self, Self::BeseechForLovesSake)
    }
}

// --- vv. 17-19: Explicit Substitutionary Accounting Transfer (`charge_to_pauls_account`) ---

/// Phlm 1:18-19 - Accounting ledger tracking Onesimus's debt and Paul's assumed liability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImputationLedger {
    pub onesimus_debt: u64,
    pub paul_account_debt: u64,
    pub handwritten_pledge: bool,
    pub philemon_owes_own_self_to_paul: bool,
}

impl ImputationLedger {
    pub const fn new(onesimus_debt: u64, paul_existing_debt: u64) -> Self {
        Self {
            onesimus_debt,
            paul_account_debt: paul_existing_debt,
            handwritten_pledge: false,
            philemon_owes_own_self_to_paul: true,
        }
    }

    pub const fn total_liability(&self) -> u64 {
        self.onesimus_debt + self.paul_account_debt
    }
}

/// Paul's autographed promissory note (Phlm 1:19). Private fields ensure a note can ONLY be
/// issued through [`charge_to_pauls_account`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaulPromissoryNote {
    amount_transferred: u64,
    handwritten_pledge: &'static str,
}

impl PaulPromissoryNote {
    pub const fn amount_transferred(&self) -> u64 {
        self.amount_transferred
    }

    pub const fn pledge(&self) -> &'static str {
        self.handwritten_pledge
    }
}

/// Phlm 1:18-19 - "If he hath wronged thee, or oweth thee ought, put that on mine account;
/// I Paul have written it with mine own hand, I will repay it."
///
/// Atomically zeroes `ledger.onesimus_debt` and adds that exact amount to
/// `ledger.paul_account_debt`, conserving total liability while completely freeing Onesimus.
pub fn charge_to_pauls_account(ledger: &mut ImputationLedger) -> PaulPromissoryNote {
    let owed = core::mem::take(&mut ledger.onesimus_debt);
    ledger.paul_account_debt = ledger.paul_account_debt.saturating_add(owed);
    ledger.handwritten_pledge = true;
    PaulPromissoryNote {
        amount_transferred: owed,
        handwritten_pledge: HANDWRITTEN_REPAY_PLEDGE,
    }
}

// --- vv. 10-17: Onesimus ("Profitable") RunawaySlave -> BegottenInBonds -> BelovedBrother ---

pub struct RunawaySlave;
pub struct BegottenInBonds;
pub struct BelovedBrother;

/// Phlm 1:10-17 - Onesimus (Greek: "Profitable" / "Useful") transformed by the gospel from
/// an unprofitable `RunawaySlave` into a permanently `BelovedBrother` received as Paul himself.
///
/// Once transformed out of `RunawaySlave`, the prior status is moved and cannot be reused:
/// ```compile_fail
/// use bible_epistles::philemon::{Onesimus, RunawaySlave};
///
/// let runaway = Onesimus::<RunawaySlave>::fled_unprofitable();
/// let _begotten = runaway.begotten_in_pauls_bonds();
/// let _still_slave = runaway.is_profitable();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Onesimus<State> {
    pub name: &'static str,
    pub name_meaning: &'static str,
    pub profitable_to_paul: bool,
    pub profitable_to_philemon: bool,
    pub received_as_paul_himself: bool,
    _state: PhantomData<State>,
}

impl Onesimus<RunawaySlave> {
    /// Phlm 1:11a - "Which in time past was to thee unprofitable."
    pub const fn fled_unprofitable() -> Self {
        Self {
            name: "Onesimus",
            name_meaning: "Profitable",
            profitable_to_paul: false,
            profitable_to_philemon: false,
            received_as_paul_himself: false,
            _state: PhantomData,
        }
    }

    pub const fn is_profitable(&self) -> bool {
        self.profitable_to_paul || self.profitable_to_philemon
    }

    /// Phlm 1:10-12 - "My son Onesimus, whom I have begotten in my bonds... mine own bowels."
    pub const fn begotten_in_pauls_bonds(self) -> Onesimus<BegottenInBonds> {
        Onesimus {
            name: self.name,
            name_meaning: self.name_meaning,
            profitable_to_paul: true,
            profitable_to_philemon: true,
            received_as_paul_himself: false,
            _state: PhantomData,
        }
    }
}

impl Onesimus<BegottenInBonds> {
    /// Phlm 1:15-17 - Sent back not as a servant, but above a servant, a brother beloved,
    /// received by Philemon as Paul himself on the strength of Paul's promissory note.
    pub const fn receive_as_beloved_brother(
        self,
        _note: &PaulPromissoryNote,
    ) -> Onesimus<BelovedBrother> {
        Onesimus {
            name: self.name,
            name_meaning: self.name_meaning,
            profitable_to_paul: self.profitable_to_paul,
            profitable_to_philemon: self.profitable_to_philemon,
            received_as_paul_himself: true,
            _state: PhantomData,
        }
    }
}

impl Onesimus<BelovedBrother> {
    pub const fn is_profitable_to_both(&self) -> bool {
        self.profitable_to_paul && self.profitable_to_philemon
    }

    pub const fn received_forever_as_brother(&self) -> bool {
        self.received_as_paul_himself && self.is_profitable_to_both()
    }
}

// --- vv. 20-25: Voluntary Overflow, Lodging Prepared, & Benediction ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhilemonResponse {
    pub appeal_mode: AppealMode,
    pub voluntary_without_compulsion: bool,
    pub did_more_than_asked: bool,
    pub lodging_prepared_for_paul: bool,
}

impl PhilemonResponse {
    pub const fn honors_epistle(&self) -> bool {
        self.appeal_mode.honors_voluntary_love()
            && self.voluntary_without_compulsion
            && self.did_more_than_asked
            && self.lodging_prepared_for_paul
    }
}

pub fn execute() -> BookWitness {
    let house = HouseholdRecipients::colossian_house_church();
    let vv1_9_ok = house.master == "Philemon"
        && house.sister == "Apphia"
        && house.fellowsoldier == "Archippus"
        && house.church_in_house
        && house.saints_hearts_refreshed
        && AppealMode::BeseechForLovesSake.honors_voluntary_love()
        && !AppealMode::CommandByApostolicBoldness.honors_voluntary_love();

    let mut ledger = ImputationLedger::new(500, 100);
    let before_total = ledger.total_liability();
    let note = charge_to_pauls_account(&mut ledger);
    let imputation_ok = ledger.onesimus_debt == 0
        && ledger.paul_account_debt == 600
        && ledger.total_liability() == before_total
        && ledger.handwritten_pledge
        && ledger.philemon_owes_own_self_to_paul
        && note.amount_transferred() == 500
        && note.pledge() == HANDWRITTEN_REPAY_PLEDGE
        && PUT_ON_MINE_ACCOUNT.contains("mine account");

    let runaway = Onesimus::<RunawaySlave>::fled_unprofitable();
    let was_unprofitable = !runaway.is_profitable();
    let begotten = runaway.begotten_in_pauls_bonds();
    let brother = begotten.receive_as_beloved_brother(&note);
    let onesimus_ok = was_unprofitable
        && brother.name == "Onesimus"
        && brother.name_meaning == "Profitable"
        && brother.received_forever_as_brother()
        && BROTHER_BELOVED_VERSE.contains("brother beloved");

    let response = PhilemonResponse {
        appeal_mode: AppealMode::BeseechForLovesSake,
        voluntary_without_compulsion: true,
        did_more_than_asked: true,
        lodging_prepared_for_paul: true,
    };
    const {
        assert!(VERSES == 25);
    }
    let vv20_25_ok = response.honors_epistle()
        && FELLOW_GREETERS.contains(&"Epaphras")
        && FELLOW_GREETERS.contains(&"Lucas");

    let passed = vv1_9_ok && imputation_ok && onesimus_ok && vv20_25_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn philemon_witness_and_accounting_imputation() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut ledger = ImputationLedger::new(2_500, 350);
        let note = charge_to_pauls_account(&mut ledger);
        amen!(ledger.onesimus_debt, 0);
        amen!(ledger.paul_account_debt, 2_850);
        amen!(note.amount_transferred(), 2_500);
        amen!(ledger.handwritten_pledge);

        // Calling charge_to_pauls_account a second time transfers zero remaining debt.
        let second_note = charge_to_pauls_account(&mut ledger);
        amen!(second_note.amount_transferred(), 0);
        amen!(ledger.onesimus_debt, 0);
        amen!(ledger.paul_account_debt, 2_850);
    }

    #[test]
    fn onesimus_zero_debt_and_voluntary_appeal_edge_cases() {
        let mut zero_ledger = ImputationLedger::new(0, 0);
        let note = charge_to_pauls_account(&mut zero_ledger);
        amen!(note.amount_transferred(), 0);
        amen!(zero_ledger.onesimus_debt, 0);
        amen!(zero_ledger.paul_account_debt, 0);

        let brother = Onesimus::<RunawaySlave>::fled_unprofitable()
            .begotten_in_pauls_bonds()
            .receive_as_beloved_brother(&note);
        amen!(brother.received_forever_as_brother());
        amen!(brother.is_profitable_to_both());

        let compelled = PhilemonResponse {
            appeal_mode: AppealMode::CommandByApostolicBoldness,
            voluntary_without_compulsion: false,
            did_more_than_asked: true,
            lodging_prepared_for_paul: true,
        };
        amen!(!compelled.honors_epistle());
    }
}
