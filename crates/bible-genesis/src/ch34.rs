//! # Genesis Chapter 34 — Dinah and Shechem: Deceitful Covenant Abuse
//!
//! After Shechem violates Dinah, Jacob's sons answer deceitfully, weaponizing the sacred
//! covenant rite of circumcision to incapacitate the city. On the third day Simeon and
//! Levi commit a disproportionate slaughter, drawing Jacob's solemn rebuke for bringing
//! reproach upon the covenant household.

pub const CHAPTER: u8 = 34;
pub const TITLE: &str = "Dinah and Shechem: Deceitful Covenant Abuse";
pub const PATTERN: &str =
    "Result-validated CovenantTerms rejecting deceit & Jacob's proportionality rebuke";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantMotive {
    GoodFaith,
    DeceitfulTrap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantAbuseError {
    SacredSignWeaponized,
}

/// Terms proposed to Hamor and Shechem invoking the covenant sign (Genesis 34:13-17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantTerms {
    pub rite: &'static str,
    pub motive: CovenantMotive,
}

impl CovenantTerms {
    /// A covenant rite offered as a trap violates covenant integrity.
    pub const fn verify_integrity(&self) -> Result<&'static str, CovenantAbuseError> {
        match self.motive {
            CovenantMotive::GoodFaith => Ok(self.rite),
            CovenantMotive::DeceitfulTrap => Err(CovenantAbuseError::SacredSignWeaponized),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseToOffense {
    LawfulRedress,
    CitywideSlaughter {
        perpetrators: [&'static str; 2],
        day_of_incapacity: u8,
    },
}

/// Genesis 34:30 — Jacob rebukes Simeon and Levi for violent overreaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JacobRebuke {
    pub rebuked_sons: [&'static str; 2],
    pub indictment: &'static str,
    pub deceit_involved: bool,
}

/// Audit both the covenant proposal and the brothers' retaliation.
pub fn judge_shechem_tragedy(
    terms: &CovenantTerms,
    response: &ResponseToOffense,
) -> Option<JacobRebuke> {
    let deceit_involved = terms.verify_integrity().is_err();
    match response {
        ResponseToOffense::LawfulRedress => None,
        ResponseToOffense::CitywideSlaughter {
            perpetrators,
            day_of_incapacity,
        } if *day_of_incapacity == 3 => Some(JacobRebuke {
            rebuked_sons: *perpetrators,
            indictment: "Ye have troubled me to make me to stink among the inhabitants of the land",
            deceit_involved,
        }),
        ResponseToOffense::CitywideSlaughter { perpetrators, .. } => Some(JacobRebuke {
            rebuked_sons: *perpetrators,
            indictment: "Disproportionate violence against an entire city",
            deceit_involved,
        }),
    }
}

pub fn execute() -> bool {
    let deceitful_terms = CovenantTerms {
        rite: "Circumcision",
        motive: CovenantMotive::DeceitfulTrap,
    };
    let attack = ResponseToOffense::CitywideSlaughter {
        perpetrators: ["Simeon", "Levi"],
        day_of_incapacity: 3,
    };

    let integrity_check = deceitful_terms.verify_integrity();
    let rebuke = judge_shechem_tragedy(&deceitful_terms, &attack);

    integrity_check == Err(CovenantAbuseError::SacredSignWeaponized)
        && matches!(
            rebuke,
            Some(JacobRebuke {
                rebuked_sons: ["Simeon", "Levi"],
                deceit_involved: true,
                ..
            })
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deceitful_covenant_and_violent_overreaction_are_rebuked() {
        assert_eq!(CHAPTER, 34);
        assert!(execute());
        let honest = CovenantTerms {
            rite: "Circumcision",
            motive: CovenantMotive::GoodFaith,
        };
        assert_eq!(honest.verify_integrity(), Ok("Circumcision"));
        assert!(judge_shechem_tragedy(&honest, &ResponseToOffense::LawfulRedress).is_none());
    }
}
