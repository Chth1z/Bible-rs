//! Revelation 16: The Seven Bowls of Wrath and Armageddon.
//!
//! - Uses a linear compile-time typestate chain (`Bowl1` -> ... -> `Bowl7` -> `ItIsDone`).
//! - Guarantees `"It is done."` cannot be declared until all seven bowls are poured in exact
//!   order, culminating in Euphrates drying up, Armageddon, and the voice from the throne.

use core::marker::PhantomData;

pub const CHAPTER: u8 = 16;
pub const TITLE: &str = "The Seven Bowls of Wrath and the Battle of Armageddon";
pub const PATTERN: &str =
    "Linear typestate chain (Bowl1 -> ... -> Bowl7 -> ItIsDone) enforcing exact wrath sequence";

pub const ARMAGEDDON: &str = "Armageddon";
pub const FINAL_DECLARATION: &str = "It is done.";

pub struct Bowl1;
pub struct Bowl2;
pub struct Bowl3;
pub struct Bowl4;
pub struct Bowl5;
pub struct Bowl6;
pub struct Bowl7;
pub struct ItIsDone;

/// Compile-time state transition for pouring the seven bowls of wrath (Rev 16:1–17).
pub trait WrathBowl {
    type Next;
    const NUMBER: u8;
    fn target() -> &'static str;
    fn judgment() -> &'static str;
}

macro_rules! impl_wrath_bowl {
    ($curr:ty => $next:ty, $num:expr, $target:expr, $judgment:expr) => {
        impl WrathBowl for $curr {
            type Next = $next;
            const NUMBER: u8 = $num;
            fn target() -> &'static str {
                $target
            }
            fn judgment() -> &'static str {
                $judgment
            }
        }
    };
}

impl_wrath_bowl!(Bowl1 => Bowl2, 1, "Earth", "Grievous sore upon those with the mark of the beast");
impl_wrath_bowl!(Bowl2 => Bowl3, 2, "Sea", "Turned as the blood of a dead man");
impl_wrath_bowl!(Bowl3 => Bowl4, 3, "Rivers and fountains", "Turned to blood; righteous art Thou");
impl_wrath_bowl!(Bowl4 => Bowl5, 4, "Sun", "Scorched men with great heat");
impl_wrath_bowl!(Bowl5 => Bowl6, 5, "Seat of the beast", "Kingdom filled with darkness");
impl_wrath_bowl!(Bowl6 => Bowl7, 6, "Euphrates", "River dried up; kings gathered to Armageddon");
impl_wrath_bowl!(Bowl7 => ItIsDone, 7, "Air", "Great earthquake and hail; voice from the throne");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BowlRecord {
    pub number: u8,
    pub target: &'static str,
    pub judgment: &'static str,
}

/// Typestate sequence enforcing all 7 bowls before `declare_from_throne()` exists at compile time.
///
/// Attempting to declare `"It is done."` prematurely fails to compile:
/// ```compile_fail
/// use bible_revelation::ch16::SevenBowls;
///
/// let _too_early = SevenBowls::begin().declare_from_throne();
/// ```
#[derive(Debug)]
pub struct SevenBowls<Stage> {
    poured: u8,
    _stage: PhantomData<Stage>,
}

impl SevenBowls<Bowl1> {
    pub const fn begin() -> Self {
        Self {
            poured: 0,
            _stage: PhantomData,
        }
    }
}

impl<S: WrathBowl> SevenBowls<S> {
    pub fn pour(self) -> (SevenBowls<S::Next>, BowlRecord) {
        let record = BowlRecord {
            number: S::NUMBER,
            target: S::target(),
            judgment: S::judgment(),
        };
        (
            SevenBowls {
                poured: self.poured + 1,
                _stage: PhantomData,
            },
            record,
        )
    }
}

impl SevenBowls<ItIsDone> {
    pub const fn total_poured(&self) -> u8 {
        self.poured
    }

    pub const fn declare_from_throne(self) -> &'static str {
        FINAL_DECLARATION
    }
}

pub fn execute() -> bool {
    let (s, b1) = SevenBowls::begin().pour();
    let (s, b2) = s.pour();
    let (s, b3) = s.pour();
    let (s, b4) = s.pour();
    let (s, b5) = s.pour();
    let (s, b6) = s.pour();
    let (done, b7) = s.pour();
    let total = done.total_poured();

    [
        b1.number, b2.number, b3.number, b4.number, b5.number, b6.number, b7.number,
    ] == [1, 2, 3, 4, 5, 6, 7]
        && b6.judgment.contains(ARMAGEDDON)
        && b7.target == "Air"
        && total == 7
        && done.declare_from_throne() == FINAL_DECLARATION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_bowls_pour_sequentially_to_it_is_done() {
        let (s, _) = SevenBowls::begin().pour();
        let (s, _) = s.pour();
        let (s, _) = s.pour();
        let (s, _) = s.pour();
        let (s, _) = s.pour();
        let (s, sixth) = s.pour();
        let (done, seventh) = s.pour();

        assert!(sixth.judgment.contains("Armageddon"));
        assert_eq!(seventh.number, 7);
        assert_eq!(done.total_poured(), 7);
        assert_eq!(done.declare_from_throne(), "It is done.");
        assert!(execute());
    }
}
