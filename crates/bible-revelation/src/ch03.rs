//! Revelation Chapter 3 — Audits of Sardis, Philadelphia, and Laodicea.
//!
//! Sardis holds a living reputation while spiritually dead; Philadelphia receives an open
//! door with no close method; Laodicea fails the temperature check by being lukewarm.

pub const CHAPTER: u8 = 3;
pub const TITLE: &str = "Letters to Sardis, Philadelphia, and Laodicea";
pub const PATTERN: &str =
    "Irrevocable OpenDoor type / Sardis diagnosis / Lukewarm Result rejection";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalChurch {
    Sardis,
    Philadelphia,
    Laodicea,
}

/// Diagnostic contrast in Sardis: outward reputation versus inner life (Rev 3:1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SardisVitality {
    pub reputation_alive: bool,
    pub spiritually_alive: bool,
}

impl SardisVitality {
    pub const fn has_name_but_dead(&self) -> bool {
        self.reputation_alive && !self.spiritually_alive
    }
}

/// An open door set before Philadelphia with no `close` operation in its API (Rev 3:8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDoor {
    opener: &'static str,
}

impl OpenDoor {
    pub const fn set_by_key_of_david() -> Self {
        Self {
            opener: "He that hath the key of David, that openeth, and no man shutteth",
        }
    }

    pub const fn is_open(&self) -> bool {
        true
    }

    pub const fn opener(&self) -> &'static str {
        self.opener
    }
}

/// Laodicean spiritual temperature check rejecting lukewarmness (Rev 3:15–16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritualTemperature {
    Cold,
    Lukewarm,
    Hot,
}

impl SpiritualTemperature {
    pub const fn inspect(self) -> Result<Self, &'static str> {
        match self {
            Self::Cold | Self::Hot => Ok(self),
            Self::Lukewarm => Err("Thou art lukewarm: I will spue thee out of my mouth"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChurchAudit {
    pub church: FinalChurch,
    pub commendation: Option<&'static str>,
    pub rebuke: Option<&'static str>,
    pub overcomer_promise: &'static str,
}

impl FinalChurch {
    pub const fn audit(self) -> ChurchAudit {
        match self {
            Self::Sardis => ChurchAudit {
                church: self,
                commendation: Some("A few names have not defiled their garments"),
                rebuke: Some("Thou hast a name that thou livest, and art dead"),
                overcomer_promise: "Clothed in white raiment; name never blotted out of the book of life",
            },
            Self::Philadelphia => ChurchAudit {
                church: self,
                commendation: Some("Hast a little strength, kept my word, and not denied my name"),
                rebuke: None,
                overcomer_promise: "Made a pillar in the temple of my God",
            },
            Self::Laodicea => ChurchAudit {
                church: self,
                commendation: None,
                rebuke: Some("Neither cold nor hot, wretched, miserable, poor, blind, and naked"),
                overcomer_promise: "Grant to sit with me in my throne",
            },
        }
    }
}

/// Revelation 3:20 — "Behold, I stand at the door, and knock."
pub const fn answer_knock(opened: bool) -> Option<&'static str> {
    if opened {
        Some("I will come in to him, and will sup with him, and he with me")
    } else {
        None
    }
}

pub fn execute() -> bool {
    let sardis = SardisVitality {
        reputation_alive: true,
        spiritually_alive: false,
    };
    let door = OpenDoor::set_by_key_of_david();
    let philadelphia = FinalChurch::Philadelphia.audit();
    let laodicea = FinalChurch::Laodicea.audit();

    sardis.has_name_but_dead()
        && door.is_open()
        && door.opener().contains("key of David")
        && philadelphia.rebuke.is_none()
        && laodicea.commendation.is_none()
        && SpiritualTemperature::Lukewarm.inspect().is_err()
        && SpiritualTemperature::Hot.inspect() == Ok(SpiritualTemperature::Hot)
        && SpiritualTemperature::Cold.inspect() == Ok(SpiritualTemperature::Cold)
        && answer_knock(true).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_three_churches_invariants_hold() {
        assert!(execute());
        assert!(FinalChurch::Sardis.audit().rebuke.is_some());
        assert!(SpiritualTemperature::Lukewarm.inspect().is_err());
        assert_eq!(answer_knock(false), None);
    }
}
