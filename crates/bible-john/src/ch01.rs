//! # John Chapter 1 — Prologue: The Word Made Flesh & The First Disciples
//!
//! Models the Incarnation (`Word::LOGOS -> Jesus` via `From<Word>`), Light unconquered by
//! darkness, John the Baptist's witness to the Lamb of God, and the "Come and see" disciple chain.

use bible_core::{DIVINE_ESSENCE, DivinePerson, Essence, SinlessLamb, Son, Word};

pub const CHAPTER: u8 = 1;
pub const TITLE: &str = "The Word Made Flesh & The First Disciples";
pub const PATTERN: &str =
    "Incarnation From<Word> -> Jesus (SinlessLamb), Unconquered Light & Come-and-See Chain";

/// John 1:14 — "And the Word was made flesh, and dwelt among us."
/// Intentionally non-`Copy` and non-`Clone` so the Cross offering occurs once for all (Heb 10:10).
#[derive(Debug, PartialEq, Eq)]
pub struct Jesus {
    pub word: Word,
    pub sinless: bool,
}

impl SinlessLamb for Jesus {
    fn is_sinless(&self) -> bool {
        self.sinless
    }
}

impl From<Word> for Jesus {
    fn from(word: Word) -> Self {
        Self {
            word,
            sinless: true,
        }
    }
}

impl Jesus {
    /// John 1:1 — The incarnate Word shares the single eternal `'static` divine essence.
    pub const fn essence(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }

    /// John 1:29 — The Baptist's proclamation upon seeing Jesus approach.
    pub const fn lamb_proclamation(&self) -> &'static str {
        "Behold the Lamb of God, which taketh away the sin of the world."
    }
}

/// John 1:4–5 — The light shineth in darkness; and the darkness comprehended it not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightOfMen {
    pub shines: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Darkness {
    pub comprehended_light: bool,
}

impl Darkness {
    pub fn attempt_to_overcome(&mut self, light: &LightOfMen) -> bool {
        if light.shines {
            self.comprehended_light = false;
        }
        self.comprehended_light
    }
}

/// John 1:6–8, 23, 29 — John the Baptist confesses he is a voice pointing to the Lamb of God.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Testimony {
    VoiceInWilderness,
    LambOfGod,
    Unverified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JohnTheBaptist;

impl JohnTheBaptist {
    pub const fn self_confession(&self) -> Testimony {
        Testimony::VoiceInWilderness
    }

    pub const fn behold(&self, jesus: &Jesus) -> Testimony {
        if jesus.sinless {
            Testimony::LambOfGod
        } else {
            Testimony::Unverified
        }
    }
}

/// John 1:35–51 — "Come and see": first disciples called through personal witness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscipleCall {
    pub name: &'static str,
    pub invited_by: &'static str,
    pub confession: &'static str,
}

pub const FIRST_DISCIPLES: [DiscipleCall; 4] = [
    DiscipleCall {
        name: "Andrew",
        invited_by: "John the Baptist",
        confession: "We have found the Messias",
    },
    DiscipleCall {
        name: "Simon Peter",
        invited_by: "Andrew",
        confession: "Thou shalt be called Cephas",
    },
    DiscipleCall {
        name: "Philip",
        invited_by: "Jesus",
        confession: "Him of whom Moses and the prophets wrote",
    },
    DiscipleCall {
        name: "Nathanael",
        invited_by: "Philip",
        confession: "Rabbi, thou art the Son of God",
    },
];

pub fn come_and_see<'a>(calls: &'a [DiscipleCall], name: &str) -> Option<&'a DiscipleCall> {
    calls.iter().find(|call| call.name == name)
}

pub fn execute() -> bool {
    let jesus = Jesus::from(Word::LOGOS);
    let shares_essence = core::ptr::eq(jesus.essence(), Son.essence());

    let light = LightOfMen { shines: true };
    let mut darkness = Darkness {
        comprehended_light: true,
    };
    let overcame = darkness.attempt_to_overcome(&light);

    let baptist = JohnTheBaptist;
    let lamb_seen = baptist.self_confession() == Testimony::VoiceInWilderness
        && baptist.behold(&jesus) == Testimony::LambOfGod;
    let nathanael =
        come_and_see(&FIRST_DISCIPLES, "Nathanael").is_some_and(|d| d.invited_by == "Philip");

    jesus.sinless
        && jesus.word == Word::LOGOS
        && shares_essence
        && !overcame
        && lamb_seen
        && nathanael
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incarnation_and_prologue_hold() {
        assert!(execute());
        let jesus = Jesus::from(Word::LOGOS);
        assert!(jesus.lamb_proclamation().contains("Lamb of God"));
        assert!(core::ptr::eq(jesus.essence(), &DIVINE_ESSENCE));
        assert_eq!(
            come_and_see(&FIRST_DISCIPLES, "Simon Peter").map(|d| d.invited_by),
            Some("Andrew")
        );
    }
}
