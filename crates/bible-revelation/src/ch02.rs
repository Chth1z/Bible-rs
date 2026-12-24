//! Revelation Chapter 2 — Audits of Ephesus, Smyrna, Pergamos, and Thyatira.
//!
//! Each church of Asia receives a structured inspection recording its commendation,
//! any rebuke requiring repentance, and the promise sealed to the overcomer.

pub const CHAPTER: u8 = 2;
pub const TITLE: &str = "Letters to Ephesus, Smyrna, Pergamos, and Thyatira";
pub const PATTERN: &str =
    "Structured ChurchAudit trait / Option<Rebuke> diagnostics / Overcomer promises";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarlyChurch {
    Ephesus,
    Smyrna,
    Pergamos,
    Thyatira,
}

/// Structured spiritual audit of a church of Asia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChurchAudit {
    pub church: EarlyChurch,
    pub speaker_title: &'static str,
    pub commendation: &'static str,
    pub rebuke: Option<&'static str>,
    pub counsel: &'static str,
    pub overcomer_promise: &'static str,
}

impl ChurchAudit {
    pub const fn is_blameless(&self) -> bool {
        self.rebuke.is_none()
    }

    pub const fn requires_repentance(&self) -> bool {
        self.rebuke.is_some()
    }
}

pub trait AuditableChurch {
    fn audit(self) -> ChurchAudit;
}

impl AuditableChurch for EarlyChurch {
    fn audit(self) -> ChurchAudit {
        match self {
            Self::Ephesus => ChurchAudit {
                church: self,
                speaker_title: "He that holdeth the seven stars in his right hand",
                commendation: "Works, labour, patience, and testing false apostles",
                rebuke: Some("Thou hast left thy first love"),
                counsel: "Remember from whence thou art fallen, repent, and do the first works",
                overcomer_promise: "Eat of the tree of life in the midst of the paradise of God",
            },
            Self::Smyrna => ChurchAudit {
                church: self,
                speaker_title: "The first and the last, which was dead, and is alive",
                commendation: "Works, tribulation, and poverty—yet thou art rich",
                rebuke: None,
                counsel: "Be thou faithful unto death, and I will give thee a crown of life",
                overcomer_promise: "Shall not be hurt of the second death",
            },
            Self::Pergamos => ChurchAudit {
                church: self,
                speaker_title: "He which hath the sharp sword with two edges",
                commendation: "Holdest fast my name and hast not denied my faith",
                rebuke: Some("Some hold the doctrine of Balaam and the Nicolaitanes"),
                counsel: "Repent, or I will fight against them with the sword of my mouth",
                overcomer_promise: "Hidden manna and a white stone with a new name written",
            },
            Self::Thyatira => ChurchAudit {
                church: self,
                speaker_title: "The Son of God, who hath eyes like unto a flame of fire",
                commendation: "Charity, service, faith, patience, and last works more than the first",
                rebuke: Some("Sufferest that woman Jezebel to teach and seduce my servants"),
                counsel: "Hold fast that which ye have already till I come",
                overcomer_promise: "Power over the nations and the morning star",
            },
        }
    }
}

pub fn audit_first_four_churches() -> [ChurchAudit; 4] {
    [
        EarlyChurch::Ephesus.audit(),
        EarlyChurch::Smyrna.audit(),
        EarlyChurch::Pergamos.audit(),
        EarlyChurch::Thyatira.audit(),
    ]
}

pub fn execute() -> bool {
    let audits = audit_first_four_churches();
    let blameless_count = audits.iter().filter(|a| a.is_blameless()).count();
    let repent_count = audits.iter().filter(|a| a.requires_repentance()).count();

    let ephesus_ok = audits[0]
        .rebuke
        .is_some_and(|msg| msg.contains("first love"));
    let smyrna_ok = audits[1].is_blameless() && audits[1].counsel.contains("faithful unto death");
    let pergamos_ok = audits[2].rebuke.is_some_and(|msg| msg.contains("Balaam"));
    let thyatira_ok = audits[3].rebuke.is_some_and(|msg| msg.contains("Jezebel"));

    blameless_count == 1
        && repent_count == 3
        && ephesus_ok
        && smyrna_ok
        && pergamos_ok
        && thyatira_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_four_churches_audited_accurately() {
        assert!(execute());
        let smyrna = EarlyChurch::Smyrna.audit();
        assert!(smyrna.is_blameless());
        assert!(smyrna.overcomer_promise.contains("second death"));

        let ephesus = EarlyChurch::Ephesus.audit();
        assert!(ephesus.requires_repentance());
        assert!(ephesus.overcomer_promise.contains("tree of life"));
    }
}
