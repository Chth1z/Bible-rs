//! # Genesis Chapter 29 — Fourteen Years of Service and the Wedding-Night Swap
//!
//! Jacob serves Laban seven years for Rachel, which seem like a few days for his love.
//! Under cover of darkness Laban executes a literal `core::mem::swap`, placing Leah into
//! the bridal tent in Rachel's stead, compelling Jacob to serve seven additional years
//! (14 years in total).

use core::mem;

pub const CHAPTER: u8 = 29;
pub const TITLE: &str = "Fourteen Years for Rachel and the Wedding-Night Swap";
pub const PATTERN: &str =
    "core::mem::swap bridal substitution (Leah <-> Rachel) & 7 + 7 = 14-year labor contract";

pub const FIRST_FOUR_SONS: [&str; 4] = ["Reuben", "Simeon", "Levi", "Judah"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Daughter {
    Leah,
    Rachel,
}

/// A bridal identity slot in Laban's household.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrideSlot {
    pub daughter: Daughter,
    pub birth_order: &'static str,
}

/// Jacob's fourteen-year labor ledger under Laban in Haran.
#[derive(Debug, PartialEq, Eq)]
pub struct HaranContract {
    pub years_served: u8,
    pub first_wife: Option<Daughter>,
    pub second_wife: Option<Daughter>,
}

impl HaranContract {
    pub const fn enter_service() -> Self {
        Self {
            years_served: 0,
            first_wife: None,
            second_wife: None,
        }
    }

    /// Serve one seven-year term (Genesis 29:18, 27).
    pub fn serve_seven_years(&mut self) {
        self.years_served += 7;
    }

    /// Genesis 29:23-25 — Laban swaps elder Leah into the tent contracted for Rachel.
    pub fn wedding_night_swap(
        &mut self,
        contracted_tent: &mut BrideSlot,
        elder_chamber: &mut BrideSlot,
    ) -> Daughter {
        mem::swap(contracted_tent, elder_chamber);
        self.first_wife = Some(contracted_tent.daughter);
        contracted_tent.daughter
    }

    /// After completing Leah's bridal week, marry Rachel and fulfill the second 7-year term.
    pub fn fulfill_second_term_for_rachel(&mut self, remaining_sister: BrideSlot) -> bool {
        if remaining_sister.daughter != Daughter::Rachel {
            return false;
        }
        self.second_wife = Some(remaining_sister.daughter);
        self.serve_seven_years();
        true
    }
}

pub fn execute() -> bool {
    let mut contract = HaranContract::enter_service();
    let mut contracted_tent = BrideSlot {
        daughter: Daughter::Rachel,
        birth_order: "younger",
    };
    let mut elder_chamber = BrideSlot {
        daughter: Daughter::Leah,
        birth_order: "firstborn",
    };

    contract.serve_seven_years();
    let morning_reveal = contract.wedding_night_swap(&mut contracted_tent, &mut elder_chamber);
    let rachel_wed = contract.fulfill_second_term_for_rachel(elder_chamber);

    morning_reveal == Daughter::Leah
        && rachel_wed
        && contract.years_served == 14
        && contract.first_wife == Some(Daughter::Leah)
        && contract.second_wife == Some(Daughter::Rachel)
        && FIRST_FOUR_SONS.contains(&"Judah")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wedding_swap_and_fourteen_years() {
        assert_eq!(CHAPTER, 29);
        assert!(execute());

        let mut contract = HaranContract::enter_service();
        let mut expected = BrideSlot {
            daughter: Daughter::Rachel,
            birth_order: "younger",
        };
        let mut elder = BrideSlot {
            daughter: Daughter::Leah,
            birth_order: "firstborn",
        };

        contract.serve_seven_years();
        assert_eq!(contract.years_served, 7);
        assert_eq!(
            contract.wedding_night_swap(&mut expected, &mut elder),
            Daughter::Leah
        );
        assert_eq!(elder.daughter, Daughter::Rachel);
        assert!(contract.fulfill_second_term_for_rachel(elder));
        assert_eq!(contract.years_served, 14);
        assert_eq!(FIRST_FOUR_SONS, ["Reuben", "Simeon", "Levi", "Judah"]);
    }
}
