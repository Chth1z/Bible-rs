//! Genesis 38 — Judah and Tamar: Threefold Pledge and the Scarlet Thread.
//!
//! Models three-token pledge verification `(Signet, Bracelets, Staff)` and the twin
//! delivery of Zerah and Perez where the breach swaps birthright precedence.

pub const CHAPTER: u8 = 38;
pub const TITLE: &str = "Judah and Tamar: Threefold Pledge and the Scarlet Thread";
pub const PATTERN: &str = "Three-Token Verification Tuple, Identity Proof, and Twin Precedence";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signet(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bracelets(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Staff(pub u64);

/// All three personal tokens required to prove ownership beyond dispute (Genesis 38:18).
pub type PledgeTokens = (Signet, Bracelets, Staff);

/// Verdict declared when the pledged tokens are presented before Judah (Genesis 38:26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    MoreRighteousThanI,
    Unrecognized,
}

/// Judah holding his identifying tokens and tracking pledge issuance.
#[derive(Debug)]
pub struct Judah {
    signet: Signet,
    bracelets: Bracelets,
    staff: Staff,
    pledged: bool,
}

impl Judah {
    pub const fn new(signet: u64, bracelets: u64, staff: u64) -> Self {
        Self {
            signet: Signet(signet),
            bracelets: Bracelets(bracelets),
            staff: Staff(staff),
            pledged: false,
        }
    }

    /// Issue the threefold pledge to Tamar once until redeemed.
    pub fn give_pledge(&mut self) -> Option<PledgeTokens> {
        if self.pledged {
            return None;
        }
        self.pledged = true;
        Some((self.signet, self.bracelets, self.staff))
    }

    /// Verify all three tokens: "Discern, I pray thee, whose are these" (Genesis 38:25).
    pub fn discern_pledge(&self, presented: &PledgeTokens) -> Verdict {
        let expected = (self.signet, self.bracelets, self.staff);
        if self.pledged && *presented == expected {
            Verdict::MoreRighteousThanI
        } else {
            Verdict::Unrecognized
        }
    }
}

/// Twin sons born to Tamar (Genesis 38:27-30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Twin {
    Zerah,
    Perez,
}

/// Tracks the scarlet thread bound on Zerah's hand and Perez breaking forth first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwinDelivery {
    pub birth_order: [Twin; 2],
    pub scarlet_thread_on: Twin,
}

impl TwinDelivery {
    pub const fn begin_labor() -> Self {
        Self {
            birth_order: [Twin::Zerah, Twin::Perez],
            scarlet_thread_on: Twin::Zerah,
        }
    }

    /// Zerah withdraws his hand and Perez ("Breach") breaks forth first (Genesis 38:29).
    pub fn breach_forth(&mut self) {
        self.birth_order.swap(0, 1);
    }

    pub const fn firstborn(&self) -> Twin {
        self.birth_order[0]
    }
}

pub fn execute() -> bool {
    let mut judah = Judah::new(0x5167_E701, 0xB4AC_E702, 0x57AF_F003);
    let Some(tamar_pledge) = judah.give_pledge() else {
        return false;
    };
    let mut delivery = TwinDelivery::begin_labor();
    delivery.breach_forth();

    judah.discern_pledge(&tamar_pledge) == Verdict::MoreRighteousThanI
        && delivery.scarlet_thread_on == Twin::Zerah
        && delivery.firstborn() == Twin::Perez
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn pledge_verification_and_twin_breach() {
        amen!(CHAPTER, 38);
        amen!(execute());
        let mut judah = Judah::new(11, 22, 33);
        let (signet, bracelets, _) = judah.give_pledge().expect("pledge issued");
        amen!(
            judah.discern_pledge(&(signet, bracelets, Staff(99))),
            Verdict::Unrecognized
        );
    }
}
