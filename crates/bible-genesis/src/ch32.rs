//! # Genesis Chapter 32 — Wrestling at the Jabbok Ford: Jacob Becomes Israel
//!
//! Left alone beside the brook Jabbok before meeting Esau, Jacob wrestles through the
//! night until dawn. The hollow of his thigh is touched and mutated to
//! [`HipSocket::Dislocated`], and his identity undergoes a consuming typestate transition
//! from [`Jacob`] to [`Israel`] — *"one who has striven with God and with men, and has
//! prevailed."*

pub const CHAPTER: u8 = 32;
pub const TITLE: &str = "Wrestling at Peniel: Jacob Becomes Israel";
pub const PATTERN: &str =
    "Mutable HipSocket::Dislocated wound & consuming Jacob -> Israel type transition";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HipSocket {
    Whole,
    Dislocated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightWatch {
    Dusk,
    Midnight,
    PreDawn,
    Dawn,
}

/// Genesis 32:7-8 — Jacob divides his company into two camps (`Mahanaim`) for survival.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoBands {
    pub first_band: usize,
    pub second_band: usize,
}

impl TwoBands {
    pub const fn divide(total: usize) -> Self {
        let first_band = total / 2;
        Self {
            first_band,
            second_band: total - first_band,
        }
    }
}

/// Jacob before the dawn blessing at the Jabbok ford.
#[derive(Debug, PartialEq, Eq)]
pub struct Jacob {
    pub hip: HipSocket,
    pub refuses_to_let_go: bool,
    pub ford: &'static str,
}

/// Israel after prevailing with God and men at Peniel (Genesis 32:28-31).
#[derive(Debug, PartialEq, Eq)]
pub struct Israel {
    pub hip: HipSocket,
    pub new_name: &'static str,
    pub memorial_site: &'static str,
    pub meaning: &'static str,
    pub blessed: bool,
}

impl Jacob {
    pub const fn alone_at_jabbok() -> Self {
        Self {
            hip: HipSocket::Whole,
            refuses_to_let_go: true,
            ford: "Jabbok",
        }
    }

    /// Genesis 32:25 — Touch the hollow of Jacob's thigh, putting the socket out of joint.
    pub fn dislocate_hip(&mut self) {
        self.hip = HipSocket::Dislocated;
    }

    /// Wrestle until the breaking of day; consumes `Jacob` and produces `Israel` at Dawn.
    pub fn wrestle_until(mut self, watch: NightWatch) -> Result<Israel, Self> {
        if !matches!(watch, NightWatch::Dawn) || !self.refuses_to_let_go {
            return Err(self);
        }
        self.dislocate_hip();
        Ok(Israel {
            hip: self.hip,
            new_name: "Israel",
            memorial_site: "Peniel",
            meaning: "Prevails with God and with men",
            blessed: true,
        })
    }
}

impl Israel {
    pub const fn walks_with_limp(&self) -> bool {
        matches!(self.hip, HipSocket::Dislocated)
    }
}

pub fn execute() -> bool {
    let camps = TwoBands::divide(400);
    let Err(still_wrestling) = Jacob::alone_at_jabbok().wrestle_until(NightWatch::Midnight) else {
        return false;
    };
    let Ok(israel) = still_wrestling.wrestle_until(NightWatch::Dawn) else {
        return false;
    };

    camps.first_band == 200
        && camps.second_band == 200
        && israel.new_name == "Israel"
        && israel.memorial_site == "Peniel"
        && israel.blessed
        && israel.walks_with_limp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jabbok_wrestling_transitions_jacob_to_israel() {
        assert_eq!(CHAPTER, 32);
        assert!(execute());
        let pre_dawn = Jacob::alone_at_jabbok()
            .wrestle_until(NightWatch::PreDawn)
            .unwrap_err();
        assert_eq!(pre_dawn.hip, HipSocket::Whole);
        let israel = pre_dawn.wrestle_until(NightWatch::Dawn).unwrap();
        assert_eq!(israel.hip, HipSocket::Dislocated);
        assert_eq!(israel.new_name, "Israel");
    }
}
