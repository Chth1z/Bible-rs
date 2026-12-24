//! Genesis 48 — Jacob's Crossed Hands over Ephraim and Manasseh.
//!
//! Models Joseph's natural birth-order alignment contrasted with Israel guiding his hands
//! wittingly via `core::mem::swap` so the younger Ephraim receives firstborn precedence.

use core::mem;

pub const CHAPTER: u8 = 48;
pub const TITLE: &str = "The Crossed Hands: Ephraim Set Before Manasseh";
pub const PATTERN: &str = "Explicit Hand-Crossing Swap (core::mem::swap) and Precedence";

/// Joseph's two sons born in Egypt and adopted directly into Israel (Genesis 48:5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SonOfJoseph {
    Manasseh,
    Ephraim,
}

/// Precedence conferred by Israel's right hand versus left hand (Genesis 48:13-19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandRank {
    FirstbornRightHand,
    SecondaryLeftHand,
}

/// Orientation of Israel's hands above Ephraim and Manasseh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlessingHands {
    pub right_hand_on: SonOfJoseph,
    pub left_hand_on: SonOfJoseph,
    pub guided_wittingly: bool,
}

impl BlessingHands {
    /// Joseph positions Manasseh (firstborn) toward Israel's right hand and Ephraim toward his left (Gen 48:13).
    pub const fn aligned_by_joseph() -> Self {
        Self {
            right_hand_on: SonOfJoseph::Manasseh,
            left_hand_on: SonOfJoseph::Ephraim,
            guided_wittingly: false,
        }
    }

    /// "Israel stretched out his right hand, and laid it upon Ephraim's head, who was the younger...
    /// guiding his hands wittingly; for Manasseh was the firstborn" (Genesis 48:14).
    pub fn cross_hands_wittingly(&mut self) {
        mem::swap(&mut self.right_hand_on, &mut self.left_hand_on);
        self.guided_wittingly = true;
    }

    /// Joseph attempts to lift his father's right hand back to Manasseh, but Jacob refuses (Gen 48:18-19).
    pub const fn refuse_uncrossing(&self) -> &'static str {
        "I know it, my son, I know it: his younger brother shall be greater than he"
    }

    /// Query the conferred blessing rank for either son without integer casts.
    pub const fn rank_of(&self, son: SonOfJoseph) -> HandRank {
        match (self.right_hand_on, son) {
            (SonOfJoseph::Manasseh, SonOfJoseph::Manasseh)
            | (SonOfJoseph::Ephraim, SonOfJoseph::Ephraim) => HandRank::FirstbornRightHand,
            _ => HandRank::SecondaryLeftHand,
        }
    }

    /// Returns the prophetic tribal precedence order: `[Ephraim, Manasseh]` (Genesis 48:20).
    pub const fn precedence_order(&self) -> [SonOfJoseph; 2] {
        [self.right_hand_on, self.left_hand_on]
    }
}

pub fn execute() -> bool {
    let mut hands = BlessingHands::aligned_by_joseph();
    let initially_manasseh = hands.rank_of(SonOfJoseph::Manasseh) == HandRank::FirstbornRightHand;

    hands.cross_hands_wittingly();
    let reply = hands.refuse_uncrossing();

    initially_manasseh
        && hands.guided_wittingly
        && hands.rank_of(SonOfJoseph::Ephraim) == HandRank::FirstbornRightHand
        && hands.rank_of(SonOfJoseph::Manasseh) == HandRank::SecondaryLeftHand
        && hands.precedence_order() == [SonOfJoseph::Ephraim, SonOfJoseph::Manasseh]
        && reply.starts_with("I know it")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn crossing_hands_swaps_precedence_to_ephraim() {
        amen!(CHAPTER, 48);
        amen!(execute());

        let mut hands = BlessingHands::aligned_by_joseph();
        amen!(
            hands.precedence_order(),
            [SonOfJoseph::Manasseh, SonOfJoseph::Ephraim]
        );
        hands.cross_hands_wittingly();
        amen!(
            hands.precedence_order(),
            [SonOfJoseph::Ephraim, SonOfJoseph::Manasseh]
        );
        amen!(
            hands.rank_of(SonOfJoseph::Ephraim),
            HandRank::FirstbornRightHand
        );
    }
}
