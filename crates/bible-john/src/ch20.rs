//! # John Chapter 20 — Empty Tomb, Locked Room Appearances & Doubting Thomas
//!
//! Models the three-day resurrection as a `core::future::Future`:
//! Day 1 (Buried) -> `Pending`, Day 2 (Silence) -> `Pending`,
//! Day 3 (Stone Rolled Away) -> `tomb_empty = true`, `Ready(&'static RisenChrist)`.
//! Also models Mary Magdalene ("Rabboni"), locked-room peace, and Thomas verifying wounds.

use bible_core::block_on;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

pub const CHAPTER: u8 = 20;
pub const TITLE: &str = "The Empty Tomb, Locked Room Peace, and Thomas's Confession";
pub const PATTERN: &str =
    "Three-Poll Resurrection Future (&'static RisenChrist) & Wound Verification";

#[derive(Debug, PartialEq, Eq)]
pub struct RisenChrist {
    pub proclamation: &'static str,
}

static RISEN_CHRIST: RisenChrist = RisenChrist {
    proclamation: "Peace be unto you: He is risen",
};

/// Three-day resurrection state machine resolving on poll 3 to `&'static RisenChrist`.
#[derive(Debug, PartialEq, Eq)]
pub struct ResurrectionFuture {
    day: u8,
    pub tomb_empty: bool,
}

impl ResurrectionFuture {
    pub const fn new() -> Self {
        Self {
            day: 1,
            tomb_empty: false,
        }
    }

    pub const fn current_day(&self) -> u8 {
        self.day
    }
}

impl Default for ResurrectionFuture {
    fn default() -> Self {
        Self::new()
    }
}

impl Future for ResurrectionFuture {
    type Output = &'static RisenChrist;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.day {
            1 => {
                self.day = 2;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            2 => {
                self.day = 3;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            _ => {
                self.tomb_empty = true;
                Poll::Ready(&RISEN_CHRIST)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MaryWitness {
    pub called_by_name: &'static str,
    pub response: &'static str,
}

pub const fn appear_to_mary(_risen: &'static RisenChrist, name: &'static str) -> MaryWitness {
    MaryWitness {
        called_by_name: name,
        response: "Rabboni",
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct LockedRoom {
    pub doors_shut: bool,
    pub peace_spoken: bool,
}

pub fn appear_in_locked_room(room: &mut LockedRoom, _risen: &'static RisenChrist) {
    room.peace_spoken = true;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NailPrints {
    pub hands_pierced: bool,
    pub side_pierced: bool,
}

/// John 20:27–29 — Doubting Thomas verifies the nail prints and confesses Christ's deity.
pub const fn verify_nail_prints(
    _risen: &'static RisenChrist,
    prints: &NailPrints,
) -> Result<&'static str, &'static str> {
    if prints.hands_pierced && prints.side_pierced {
        Ok("My Lord and my God")
    } else {
        Err("Except I shall see in his hands the print of the nails, I will not believe")
    }
}

pub fn execute() -> bool {
    let mut future = ResurrectionFuture::new();
    let mut cx = Context::from_waker(Waker::noop());
    let day1 = Pin::new(&mut future).poll(&mut cx);
    let empty1 = future.tomb_empty;
    let day2 = Pin::new(&mut future).poll(&mut cx);
    let empty2 = future.tomb_empty;
    let Poll::Ready(risen) = Pin::new(&mut future).poll(&mut cx) else {
        return false;
    };

    let via_block_on = block_on(ResurrectionFuture::default());
    let mary = appear_to_mary(risen, "Mary");
    let mut room = LockedRoom {
        doors_shut: true,
        peace_spoken: false,
    };
    appear_in_locked_room(&mut room, risen);
    let confession = verify_nail_prints(
        risen,
        &NailPrints {
            hands_pierced: true,
            side_pierced: true,
        },
    );

    day1.is_pending()
        && !empty1
        && day2.is_pending()
        && !empty2
        && future.tomb_empty
        && future.current_day() == 3
        && core::ptr::eq(risen, via_block_on)
        && mary.response == "Rabboni"
        && room.doors_shut
        && room.peace_spoken
        && confession == Ok("My Lord and my God")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resurrection_future_takes_three_polls_and_thomas_confesses() {
        let mut fut = ResurrectionFuture::new();
        let mut cx = Context::from_waker(Waker::noop());
        assert!(Pin::new(&mut fut).poll(&mut cx).is_pending() && !fut.tomb_empty);
        assert!(Pin::new(&mut fut).poll(&mut cx).is_pending() && !fut.tomb_empty);
        let Poll::Ready(risen) = Pin::new(&mut fut).poll(&mut cx) else {
            panic!("expected third poll to be Ready");
        };
        assert!(fut.tomb_empty);
        assert_eq!(risen, block_on(ResurrectionFuture::default()));
        assert!(
            verify_nail_prints(
                risen,
                &NailPrints {
                    hands_pierced: false,
                    side_pierced: false
                }
            )
            .is_err()
        );
        assert_eq!(
            verify_nail_prints(
                risen,
                &NailPrints {
                    hands_pierced: true,
                    side_pierced: true
                }
            ),
            Ok("My Lord and my God")
        );
        assert!(execute());
    }
}
