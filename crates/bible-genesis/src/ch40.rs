//! Genesis 40 — The Prison Dream Interpreter: Chief Butler and Chief Baker.
//!
//! Uses a trait dream oracle yielding `Result<RestoredIn3Days, ExecutedIn3Days>`
//! and models the restored chief butler forgetting Joseph in prison.

pub const CHAPTER: u8 = 40;
pub const TITLE: &str = "The Prison Interpreter: Chief Butler and Chief Baker";
pub const PATTERN: &str = "Trait Dream Oracle, Typed Result Dichotomy, and Memory Lapse";

/// Three-day verdicts for Pharaoh's chief butler and chief baker (Genesis 40:12-22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoredIn3Days {
    pub officer: &'static str,
    pub days: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutedIn3Days {
    pub officer: &'static str,
    pub days: u8,
}

pub type DreamOutcome = Result<RestoredIn3Days, ExecutedIn3Days>;

/// Common interface for prison dreams interpreted in Genesis 40:8.
pub trait PrisonDream {
    fn symbol_count(&self) -> u8;
    fn interpret(&self) -> DreamOutcome;
}

/// Three vine branches blossoming and pressed into Pharaoh's cup (Genesis 40:9-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChiefButlerDream {
    pub vine_branches: u8,
    pub pressed_into_cup: bool,
}

impl PrisonDream for ChiefButlerDream {
    fn symbol_count(&self) -> u8 {
        self.vine_branches
    }

    fn interpret(&self) -> DreamOutcome {
        if self.vine_branches == 3 && self.pressed_into_cup {
            Ok(RestoredIn3Days {
                officer: "Chief Butler",
                days: self.vine_branches,
            })
        } else {
            Err(ExecutedIn3Days {
                officer: "Chief Butler",
                days: self.vine_branches,
            })
        }
    }
}

/// Three white baskets on the head whose baked meats birds devour (Genesis 40:16-17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChiefBakerDream {
    pub white_baskets: u8,
    pub birds_devoured_top_basket: bool,
}

impl PrisonDream for ChiefBakerDream {
    fn symbol_count(&self) -> u8 {
        self.white_baskets
    }

    fn interpret(&self) -> DreamOutcome {
        if self.birds_devoured_top_basket {
            Err(ExecutedIn3Days {
                officer: "Chief Baker",
                days: self.white_baskets,
            })
        } else {
            Ok(RestoredIn3Days {
                officer: "Chief Baker",
                days: self.white_baskets,
            })
        }
    }
}

/// "Do not interpretations belong to God?" (Genesis 40:8).
pub fn interpret_dream<D: PrisonDream>(dream: &D) -> (u8, DreamOutcome) {
    (dream.symbol_count(), dream.interpret())
}

/// "Yet did not the chief butler remember Joseph, but forgat him" (Genesis 40:23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButlerMemory {
    plea_from: Option<&'static str>,
}

impl ButlerMemory {
    pub const fn hear_joseph_plea() -> Self {
        Self {
            plea_from: Some("Joseph"),
        }
    }
    pub fn forget_after_restoration(&mut self) -> Option<&'static str> {
        self.plea_from.take()
    }
    pub const fn remembers_joseph(&self) -> bool {
        self.plea_from.is_some()
    }
}

pub fn execute() -> bool {
    let butler = ChiefButlerDream {
        vine_branches: 3,
        pressed_into_cup: true,
    };
    let baker = ChiefBakerDream {
        white_baskets: 3,
        birds_devoured_top_basket: true,
    };
    let (butler_days, butler_verdict) = interpret_dream(&butler);
    let (baker_days, baker_verdict) = interpret_dream(&baker);

    let mut memory = ButlerMemory::hear_joseph_plea();
    let forgotten = memory.forget_after_restoration();

    butler_days == 3
        && baker_days == 3
        && butler_verdict
            == Ok(RestoredIn3Days {
                officer: "Chief Butler",
                days: 3,
            })
        && baker_verdict
            == Err(ExecutedIn3Days {
                officer: "Chief Baker",
                days: 3,
            })
        && forgotten == Some("Joseph")
        && !memory.remembers_joseph()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn butler_restored_baker_executed_and_joseph_forgotten() {
        amen!(CHAPTER, 40);
        amen!(execute());
    }
}
