//! Revelation Chapter 10 — The Mighty Angel and the Little Book.
//!
//! A mighty angel standing upon sea and earth swears that there shall be time no longer;
//! the seven thunders are sealed unwritten; and consuming the little book transitions
//! through [`TasteTransition`]: sweet as honey in the mouth, bitter in the belly.

use core::marker::PhantomData;

pub const CHAPTER: u8 = 10;
pub const TITLE: &str = "The Mighty Angel and the Little Book";
pub const PATTERN: &str =
    "TasteTransition typestate (Unconsumed -> InMouth -> InBelly) / Sealed SevenThunders";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taste {
    SweetAsHoney,
    Bitter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unconsumed;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InMouth;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InBelly;

/// Typestate modeling John eating the little open book (Rev 10:9–10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TasteTransition<Stage> {
    taste: Option<Taste>,
    _stage: PhantomData<Stage>,
}

impl<Stage> TasteTransition<Stage> {
    pub const fn recorded_taste(&self) -> Option<Taste> {
        self.taste
    }
}

impl TasteTransition<Unconsumed> {
    pub const fn take_little_book() -> Self {
        Self {
            taste: None,
            _stage: PhantomData,
        }
    }

    pub const fn eat_in_mouth(self) -> TasteTransition<InMouth> {
        TasteTransition {
            taste: Some(Taste::SweetAsHoney),
            _stage: PhantomData,
        }
    }
}

impl TasteTransition<InMouth> {
    pub const fn current_taste(&self) -> Taste {
        Taste::SweetAsHoney
    }

    pub const fn digest_in_belly(self) -> TasteTransition<InBelly> {
        TasteTransition {
            taste: Some(Taste::Bitter),
            _stage: PhantomData,
        }
    }
}

impl TasteTransition<InBelly> {
    pub const fn current_taste(&self) -> Taste {
        Taste::Bitter
    }

    pub const fn commission(&self) -> &'static str {
        "Thou must prophesy again before many peoples, and nations, and tongues, and kings"
    }
}

/// The seven thunders whose voices John was commanded to seal and write not (Rev 10:4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SevenThunders {
    sealed: bool,
}

impl SevenThunders {
    pub const fn uttered_and_sealed() -> Self {
        Self { sealed: true }
    }

    pub const fn is_sealed(&self) -> bool {
        self.sealed
    }

    pub const fn written_record(&self) -> Option<&'static str> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MightyAngel {
    pub right_foot: &'static str,
    pub left_foot: &'static str,
    pub rainbow_upon_head: bool,
    pub sworn_oath: &'static str,
    pub mystery_finished_at_trumpet: u8,
}

impl MightyAngel {
    pub const fn descend_from_heaven() -> Self {
        Self {
            right_foot: "Sea",
            left_foot: "Earth",
            rainbow_upon_head: true,
            sworn_oath: "There should be time no longer",
            mystery_finished_at_trumpet: 7,
        }
    }
}

pub fn execute() -> bool {
    let angel = MightyAngel::descend_from_heaven();
    let thunders = SevenThunders::uttered_and_sealed();
    let book = TasteTransition::take_little_book();
    let untouched = book.recorded_taste().is_none();
    let in_mouth = book.eat_in_mouth();
    let mouth_taste = in_mouth.current_taste();
    let in_belly = in_mouth.digest_in_belly();

    angel.right_foot == "Sea"
        && angel.left_foot == "Earth"
        && angel.sworn_oath.contains("time no longer")
        && angel.mystery_finished_at_trumpet == 7
        && thunders.is_sealed()
        && thunders.written_record().is_none()
        && untouched
        && mouth_taste == Taste::SweetAsHoney
        && in_belly.current_taste() == Taste::Bitter
        && in_belly.recorded_taste() == Some(Taste::Bitter)
        && in_belly.commission().contains("prophesy again")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_book_transitions_from_sweet_to_bitter_and_oath_holds() {
        assert!(execute());
        let thunders = SevenThunders::uttered_and_sealed();
        assert_eq!(thunders.written_record(), None);
        let belly = TasteTransition::take_little_book()
            .eat_in_mouth()
            .digest_in_belly();
        assert_eq!(belly.current_taste(), Taste::Bitter);
    }
}
