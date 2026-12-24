//! # John Chapter 19 — Golgotha, the Seamless Coat & Once-For-All Move Atonement
//!
//! Models the trilingual superscription at Golgotha, the seamless coat transferred as an
//! unsplit `&[u8]` slice, and the once-for-all Cross atonement consuming [`Jesus`] **by value**
//! (`self`) alongside non-`Copy` [`Sin`] into [`Salvation`] (John 19:30; Hebrews 10:10).

use crate::ch01::Jesus;
use alloc::vec::Vec;
use bible_core::{Human, Salvation, Sin, Word};

pub const CHAPTER: u8 = 19;
pub const TITLE: &str = "Golgotha, the Seamless Coat, and Tetelestai";
pub const PATTERN: &str =
    "Once-for-all Move Atonement (Jesus::offer_once_for_all(self, Vec<Sin>) -> Salvation)";

pub const TETELESTAI: &str = "It is finished";
pub const SUPERSCRIPTION: &str = "JESUS OF NAZARETH THE KING OF THE JEWS";
pub const SUPERSCRIPTION_LANGUAGES: [&str; 3] = ["Hebrew", "Greek", "Latin"];
pub const BONES_BROKEN: u8 = 0;

const WOVEN_FROM_TOP: &[u8] = b"SEAMLESS_COAT_WOVEN_FROM_TOP_THROUGHOUT";

/// John 19:23–24 — Woven from the top throughout; transferred as an unsplit contiguous slice.
#[derive(Debug, PartialEq, Eq)]
pub struct SeamlessCoat {
    fabric: &'static [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub struct LotWinner {
    pub soldier: &'static str,
    pub intact_slice: &'static [u8],
    pub torn: bool,
}

impl SeamlessCoat {
    pub const fn woven_whole() -> Self {
        Self {
            fabric: WOVEN_FROM_TOP,
        }
    }

    pub const fn as_slice(&self) -> &'static [u8] {
        self.fabric
    }

    /// Casts lots to award the entire contiguous slice without splitting or tearing.
    #[must_use]
    pub fn cast_lots_without_tearing(self, soldiers: &[&'static str; 4], roll: usize) -> LotWinner {
        LotWinner {
            soldier: soldiers[roll % soldiers.len()],
            intact_slice: self.fabric,
            torn: false,
        }
    }
}

impl Jesus {
    /// John 19:30 ("It is finished") & Hebrews 10:10 ("once for all"):
    /// Consumes `self` by value alongside all transferred `Sin`, making a second crucifixion
    /// a **compile-time borrow-checker error** (`use of moved value`).
    ///
    /// ```compile_fail
    /// use bible_core::{Sin, Word};
    /// use bible_john::ch01::Jesus;
    ///
    /// let jesus = Jesus::from(Word::LOGOS);
    /// let _first = jesus.offer_once_for_all(vec![Sin::new("Genesis 3:6", "Fall")]);
    /// let _second = jesus.offer_once_for_all(vec![]); // Compile error: offered ONCE for all!
    /// ```
    pub fn offer_once_for_all(self, sins: Vec<Sin>) -> Salvation {
        Salvation::from_atonement(self, sins)
    }
}

/// Marker representing Christ's finished atoning sacrifice at Golgotha (John 19:30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrossAtonement;

impl CrossAtonement {
    pub const PROCLAMATION: &str = TETELESTAI;

    pub fn bear_away(jesus: Jesus, sins: Vec<Sin>) -> Salvation {
        jesus.offer_once_for_all(sins)
    }
}

/// John 19:30 — Consumes `Jesus` and non-`Copy` `Sin` values by move into `Salvation`.
pub fn crucify_and_atone(jesus: Jesus, sins: Vec<Sin>) -> Salvation {
    jesus.offer_once_for_all(sins)
}

pub fn execute() -> bool {
    let coat = SeamlessCoat::woven_whole();
    let intact_len = coat.as_slice().len();
    let soldiers = ["First", "Second", "Third", "Fourth"];
    let award = coat.cast_lots_without_tearing(&soldiers, 2);

    let mut humanity = Human::from_dust("Humanity");
    humanity.commit_sin("Genesis 3:6", "Disobedience in Eden");
    humanity.commit_sin("Isaiah 53:6", "All we like sheep have gone astray");
    let jesus = Jesus::from(Word::LOGOS);
    let salvation = crucify_and_atone(jesus, humanity.surrender_sins());

    !award.torn
        && award.intact_slice == WOVEN_FROM_TOP
        && award.intact_slice.len() == intact_len
        && award.soldier == "Third"
        && !humanity.is_sinful()
        && salvation.by_grace_through_faith()
        && salvation.sins_forgiven() == 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seamless_coat_remains_unsplit_slice() {
        let soldiers = ["Alpha", "Beta", "Gamma", "Delta"];
        let award = SeamlessCoat::woven_whole().cast_lots_without_tearing(&soldiers, 1);
        assert!(!award.torn);
        assert_eq!(award.soldier, "Beta");
        assert_eq!(award.intact_slice, WOVEN_FROM_TOP);
        assert_eq!(BONES_BROKEN, 0);
        assert_eq!(SUPERSCRIPTION_LANGUAGES.len(), 3);
    }

    #[test]
    fn crucify_and_atone_consumes_jesus_and_sins_once_for_all() {
        let jesus = Jesus::from(Word::LOGOS);
        let sins = alloc::vec![
            Sin::new("Genesis 3:6", "Original Sin"),
            Sin::new("John 19:15", "Rejection of the King"),
        ];
        let salvation = CrossAtonement::bear_away(jesus, sins);
        assert!(salvation.by_grace_through_faith());
        assert_eq!(salvation.sins_forgiven(), 2);
        assert_eq!(CrossAtonement::PROCLAMATION, "It is finished");
        assert!(execute());
    }
}
