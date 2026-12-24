//! # John Chapter 11 — Sign #7: Raising Lazarus, I AM #5 & "Jesus Wept"
//!
//! Models the seventh sign through the `DeadFourDays -> BoundInGraveclothes -> AliveAndUnbound`
//! typestate, I AM #5 ("I am the resurrection, and the life"), and the shortest verse ("Jesus wept").

use bible_core::Word;
use core::marker::PhantomData;

pub const CHAPTER: u8 = 11;
pub const TITLE: &str = "Raising Lazarus, The Resurrection and the Life & Jesus Wept";
pub const PATTERN: &str =
    "Sign #7 Typestate DeadFourDays -> AliveAndUnbound, I AM #5 & Shortest Verse";

pub const SHORTEST_VERSE_REF: &str = "John 11:35";
pub const SHORTEST_VERSE: &str = "Jesus wept.";
pub const I_AM_RESURRECTION_AND_LIFE: &str = "I am the resurrection, and the life: he that believeth in me, though he were dead, yet shall he live.";

/// John 11:25–26 — I AM #5: Promise both to the dead who believe and the living who believe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResurrectionPromise {
    ShallLiveThoughDead,
    ShallNeverDie,
    RemainsInDeath,
}

pub const fn apply_resurrection_promise(
    physically_dead: bool,
    believes: bool,
) -> ResurrectionPromise {
    match (believes, physically_dead) {
        (true, true) => ResurrectionPromise::ShallLiveThoughDead,
        (true, false) => ResurrectionPromise::ShallNeverDie,
        (false, _) => ResurrectionPromise::RemainsInDeath,
    }
}

/// John 11:35 — Shortest verse in the Bible reveals the incarnate Lord's compassion at the tomb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TearsAtBethany {
    pub reference: &'static str,
    pub text: &'static str,
    pub word_count: usize,
}

impl TearsAtBethany {
    pub fn record() -> Self {
        Self {
            reference: SHORTEST_VERSE_REF,
            text: SHORTEST_VERSE,
            word_count: SHORTEST_VERSE.split_whitespace().count(),
        }
    }
}

/// John 11:17, 39–44 — Sign #7 typestate: four days dead in the tomb -> alive and unbound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadFourDays;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundInGraveclothes;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AliveAndUnbound;

#[derive(Debug, PartialEq, Eq)]
pub struct Lazarus<State> {
    pub days_in_tomb: u8,
    pub graveclothes_bound: bool,
    _state: PhantomData<State>,
}

impl Lazarus<DeadFourDays> {
    pub const fn in_bethany_tomb() -> Self {
        Self {
            days_in_tomb: 4,
            graveclothes_bound: true,
            _state: PhantomData,
        }
    }

    pub const fn is_alive(&self) -> bool {
        false
    }

    pub fn hear_loud_voice(
        self,
        stone_rolled_away: bool,
        command: Word,
    ) -> Result<Lazarus<BoundInGraveclothes>, Self> {
        if stone_rolled_away && command.0 == "Lazarus, come forth." {
            Ok(Lazarus {
                days_in_tomb: self.days_in_tomb,
                graveclothes_bound: true,
                _state: PhantomData,
            })
        } else {
            Err(self)
        }
    }
}

impl Lazarus<BoundInGraveclothes> {
    /// John 11:44 — "Loose him, and let him go."
    pub const fn loose_and_let_go(self) -> Lazarus<AliveAndUnbound> {
        Lazarus {
            days_in_tomb: self.days_in_tomb,
            graveclothes_bound: false,
            _state: PhantomData,
        }
    }
}

impl Lazarus<AliveAndUnbound> {
    pub const fn is_alive(&self) -> bool {
        true
    }
}

pub fn execute() -> bool {
    let tears = TearsAtBethany::record();
    let promise_ok = apply_resurrection_promise(true, true)
        == ResurrectionPromise::ShallLiveThoughDead
        && apply_resurrection_promise(false, true) == ResurrectionPromise::ShallNeverDie;

    let dead = Lazarus::in_bethany_tomb();
    let dead_four_days = dead.days_in_tomb == 4 && !dead.is_alive();
    let risen = dead
        .hear_loud_voice(true, Word("Lazarus, come forth."))
        .map(Lazarus::loose_and_let_go);

    tears.text == "Jesus wept."
        && tears.word_count == 2
        && promise_ok
        && dead_four_days
        && risen.is_ok_and(|l| l.is_alive() && !l.graveclothes_bound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazarus_is_raised_and_shortest_verse_recorded() {
        assert!(execute());
        assert_eq!(
            apply_resurrection_promise(true, false),
            ResurrectionPromise::RemainsInDeath
        );
        assert!(I_AM_RESURRECTION_AND_LIFE.contains("resurrection"));
        assert!(
            Lazarus::in_bethany_tomb()
                .hear_loud_voice(false, Word("Lazarus, come forth."))
                .is_err()
        );
    }
}
