//! # `bible-core` — Unified `#![no_std]` Type Ontology of Scripture
//!
//! Every theological and narrative invariant across the Bible shares this single type system:
//! - [`Sin`] produced in `genesis::ch03` is intentionally non-`Copy` and non-`Clone`; it travels
//!   through the Law and is finally consumed by value in `john::ch19` (`Jesus::atone_on_cross`).
//! - [`LockedTreeOfLife`] revoked in `genesis::ch03` cannot be accessed until [`Salvation`]
//!   unlocks it in `revelation::ch22`.
//! - [`Prophecy<SeedOfWoman>`] issued in `genesis::ch03` is fulfilled into
//!   [`Fulfilled<SeedOfWoman>`] in `revelation::ch20`.

#![no_std]
extern crate alloc;

pub mod canon;

use alloc::vec::Vec;
use core::future::Future;
use core::marker::PhantomData;
use core::pin::pin;
use core::sync::atomic::{AtomicUsize, Ordering};
use core::task::{Context, Poll, Waker};

// ============================================================================
// 1. Eternal Essence & Trinity ('static, Send + Sync)
// ============================================================================

/// Eternal divine essence: immutable, `'static`, `Send + Sync`.
#[derive(Debug, PartialEq, Eq)]
pub struct Essence {
    pub name: &'static str,
}

/// Exodus 3:14 — "I AM THAT I AM."
pub static DIVINE_ESSENCE: Essence = Essence {
    name: "I AM THAT I AM",
};

/// Three distinct person types (`TypeId` never confounded) pointing to one `'static` address.
#[derive(Debug, Clone, Copy)]
pub struct Father;
#[derive(Debug, Clone, Copy)]
pub struct Son;
#[derive(Debug, Clone, Copy)]
pub struct HolySpirit;

pub trait DivinePerson: Send + Sync {
    fn person_name(&self) -> &'static str;

    fn essence(&self) -> &'static Essence {
        &DIVINE_ESSENCE
    }
}

impl DivinePerson for Father {
    fn person_name(&self) -> &'static str {
        "Father"
    }
}
impl DivinePerson for Son {
    fn person_name(&self) -> &'static str {
        "Son"
    }
}
impl DivinePerson for HolySpirit {
    fn person_name(&self) -> &'static str {
        "Holy Spirit"
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Trinity {
    pub father: Father,
    pub son: Son,
    pub holy_spirit: HolySpirit,
}

impl Trinity {
    pub const fn eternal() -> Self {
        Self {
            father: Father,
            son: Son,
            holy_spirit: HolySpirit,
        }
    }
}

/// The Eternal Word (Logos) — John 1:1 & Genesis 1:3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word(pub &'static str);

impl Word {
    pub const LOGOS: Self = Self("In the beginning was the Word");
}

// ============================================================================
// 2. Humanity, Dust, Sin (Linear / Non-Copy), and Mortality (Drop)
// ============================================================================

static DUST_RETURNED: AtomicUsize = AtomicUsize::new(0);

pub fn dust_returned_count() -> usize {
    DUST_RETURNED.load(Ordering::SeqCst)
}

#[derive(Debug)]
pub struct Dust;

#[derive(Debug)]
pub struct Rib;

#[derive(Debug)]
pub struct ForbiddenFruit;

/// Sin intentionally omits `Copy` and `Clone`: it cannot be duplicated or shrugged off,
/// only moved into a sacrifice or borne by a Redeemer.
///
/// ```compile_fail
/// use bible_core::Human;
///
/// let mut h = Human::from_dust("Adam");
/// h.commit_sin("Genesis 3:6", "Disobedience");
/// let sins = h.surrender_sins();
/// let _copied = sins[0]; // Compile error: Sin cannot be copied!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Sin {
    pub reference: &'static str,
    pub transgression: &'static str,
}

impl Sin {
    pub const fn new(reference: &'static str, transgression: &'static str) -> Self {
        Self {
            reference,
            transgression,
        }
    }
}

/// Human being formed from dust. Before the Fall (`mortal == false`), `Drop` returns no dust.
/// After breaking the `unsafe` Eden contract, `Drop` enforces Genesis 3:19 ("unto dust shalt thou return").
#[derive(Debug)]
pub struct Human {
    pub name: &'static str,
    body: Option<Dust>,
    rib: Option<Rib>,
    pub mortal: bool,
    sins: Vec<Sin>,
}

impl Human {
    pub fn from_dust(name: &'static str) -> Self {
        Self {
            name,
            body: Some(Dust),
            rib: Some(Rib),
            mortal: false,
            sins: Vec::new(),
        }
    }

    /// Genesis 2:21–22: Exclusive mutable borrow of Adam's rib to form Eve.
    pub fn form_woman_from_rib(man: &mut Human, name: &'static str) -> Option<Human> {
        let _rib = man.rib.take()?;
        Some(Human {
            name,
            body: Some(Dust),
            rib: None,
            mortal: false,
            sins: Vec::new(),
        })
    }

    pub fn has_rib(&self) -> bool {
        self.rib.is_some()
    }

    pub fn is_sinful(&self) -> bool {
        !self.sins.is_empty()
    }

    pub fn sin_count(&self) -> usize {
        self.sins.len()
    }

    /// Genesis 2:17 — The lone `unsafe` prohibition in Eden.
    ///
    /// # Safety
    /// Never call this function. Violating the prohibition introduces Original Sin
    /// and activates mortal `Drop`.
    pub unsafe fn eat_forbidden_fruit(
        &mut self,
        _fruit: ForbiddenFruit,
    ) -> Result<(), &'static str> {
        self.mortal = true;
        self.sins.push(Sin::new(
            "Genesis 3:6",
            "Ate of the tree of the knowledge of good and evil",
        ));
        Err("Undefined Behavior: Original Sin entered the world")
    }

    pub fn commit_sin(&mut self, reference: &'static str, transgression: &'static str) {
        self.mortal = true;
        self.sins.push(Sin::new(reference, transgression));
    }

    /// Repent and move ownership of all accumulated `Sin` out to a Redeemer.
    pub fn surrender_sins(&mut self) -> Vec<Sin> {
        core::mem::take(&mut self.sins)
    }
}

impl Drop for Human {
    fn drop(&mut self) {
        if self.mortal && self.body.take().is_some() {
            DUST_RETURNED.fetch_add(1, Ordering::SeqCst);
        }
    }
}

// ============================================================================
// 3. Cross-Testament Promises, Covenants, and the Tree of Life
// ============================================================================

/// Marker for the Protoevangelium (Genesis 3:15): the Seed of the Woman shall bruise the serpent's head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedOfWoman;

/// Marker for the Abrahamic Covenant (Genesis 12:1–3, 15, 17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbrahamicPromise;

/// Marker for the Noahic Rainbow Covenant (Genesis 9:13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RainbowPromise;

/// Marker for the Davidic Covenant (2 Samuel 7:16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DavidicThrone;

/// Marker for Joseph's bones oath (Genesis 50:25 -> Exodus 13:19 -> Joshua 24:32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JosephBonesPromise;

/// Marker for the Virgin Birth prophecy (Isaiah 7:14 -> Matthew 1:22–23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirginBirth;

/// Marker for the Bethlehem ruler prophecy (Micah 5:2 -> Matthew 2:5–6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BethlehemRuler;

/// Marker for the Suffering Servant prophecy (Isaiah 53 -> John 19 / 1 Peter 2:24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SufferingServant;

/// Marker for the New Covenant written on hearts (Jeremiah 31:31–33 -> Luke 22:20 / Hebrews 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewCovenantPromise;

/// Marker for the Elijah forerunner prophecy (Malachi 4:5 -> Matthew 11:14 / Luke 1:17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElijahForerunner;

/// Unified verification summary returned by every deep handcrafted book across all 11 canonical crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookWitness {
    pub id: u8,
    pub name: &'static str,
    pub chapters_modeled: u16,
    pub pattern: &'static str,
    pub passed: bool,
}

impl BookWitness {
    pub const fn verified(
        id: u8,
        name: &'static str,
        chapters_modeled: u16,
        pattern: &'static str,
        passed: bool,
    ) -> Self {
        Self {
            id,
            name,
            chapters_modeled,
            pattern,
            passed,
        }
    }
}

/// An unfulfilled divine prophecy carrying type-level promise `P`.
#[must_use = "A divine prophecy shall not return void (Isaiah 55:11)"]
#[derive(Debug, PartialEq, Eq)]
pub struct Prophecy<P> {
    pub issued_at: &'static str,
    pub oracle: &'static str,
    _promise: PhantomData<P>,
}

/// Proof token that prophecy `P` has been fulfilled.
#[derive(Debug, PartialEq, Eq)]
pub struct Fulfilled<P> {
    pub issued_at: &'static str,
    pub fulfilled_at: &'static str,
    _promise: PhantomData<P>,
}

impl<P> Prophecy<P> {
    pub const fn issue(issued_at: &'static str, oracle: &'static str) -> Self {
        Self {
            issued_at,
            oracle,
            _promise: PhantomData,
        }
    }

    pub const fn fulfill(self, fulfilled_at: &'static str) -> Fulfilled<P> {
        Fulfilled {
            issued_at: self.issued_at,
            fulfilled_at,
            _promise: PhantomData,
        }
    }
}

/// An eternal covenant sealed with a sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Covenant<P> {
    pub sign: &'static str,
    pub reference: &'static str,
    _promise: PhantomData<P>,
}

impl<P> Covenant<P> {
    pub const fn establish(reference: &'static str, sign: &'static str) -> Self {
        Self {
            sign,
            reference,
            _promise: PhantomData,
        }
    }
}

/// The Tree of Life — freely accessible in Eden (Gen 2:9), barred by Cherubim after the Fall
/// (Gen 3:24), and restored in the New Jerusalem (Rev 22:2, 14) ONLY through [`Salvation`].
#[derive(Debug, PartialEq, Eq)]
pub struct TreeOfLife {
    pub twelve_manner_of_fruits: u8,
}

impl TreeOfLife {
    pub const fn in_eden() -> Self {
        Self {
            twelve_manner_of_fruits: 12,
        }
    }

    pub const fn bar_with_flaming_sword(self) -> LockedTreeOfLife {
        LockedTreeOfLife { inner: self }
    }
}

/// Guarded by Cherubim and a flaming sword turning every way (Genesis 3:24).
/// Cannot be accessed by works or `unsafe` — only unlocked by [`Salvation`].
#[derive(Debug, PartialEq, Eq)]
pub struct LockedTreeOfLife {
    inner: TreeOfLife,
}

impl LockedTreeOfLife {
    /// Revelation 22:14: Right to the Tree of Life restored solely through [`Salvation`].
    pub fn unlock_in_new_jerusalem(self, salvation: &Salvation) -> TreeOfLife {
        assert!(salvation.by_grace_through_faith());
        self.inner
    }
}

/// Only a spotless, sinless Redeemer may bear away the sins of the world (1 Peter 1:19).
/// Crucially, [`Human`] does NOT implement `SinlessLamb` — no fallen human can self-atone!
pub trait SinlessLamb {
    fn is_sinless(&self) -> bool;
}

/// Salvation purchased by grace through faith (Ephesians 2:8, John 19:30).
/// Marked `#[must_use]` per Hebrews 2:3; its fields are private so salvation cannot be forged.
///
/// Attempting to forge `Salvation` via struct literal fails to compile:
/// ```compile_fail
/// use bible_core::Salvation;
///
/// let _forged = Salvation {
///     by_grace_through_faith: true,
///     sins_forgiven: 0,
/// };
/// ```
///
/// Attempting to self-atone with a fallen [`Human`] fails to compile (`Human: !SinlessLamb`):
/// ```compile_fail
/// use bible_core::{Human, Salvation};
///
/// let mut pharisee = Human::from_dust("Pharisee");
/// pharisee.commit_sin("Luke 18:11", "Self-righteousness");
/// let sins = pharisee.surrender_sins();
/// let _self_saved = Salvation::from_atonement(pharisee, sins);
/// ```
#[must_use = "How shall we escape, if we neglect so great salvation? (Hebrews 2:3)"]
#[derive(Debug, PartialEq, Eq)]
pub struct Salvation {
    by_grace_through_faith: bool,
    sins_forgiven: usize,
}

impl Salvation {
    /// Constructed exclusively by moving a [`SinlessLamb`] and all transferred [`Sin`].
    pub fn from_atonement<L: SinlessLamb>(lamb: L, all_sins: Vec<Sin>) -> Self {
        assert!(lamb.is_sinless(), "Offering must be a lamb without blemish");
        let count = all_sins.len();
        drop(all_sins);
        Self {
            by_grace_through_faith: true,
            sins_forgiven: count,
        }
    }

    pub const fn by_grace_through_faith(&self) -> bool {
        self.by_grace_through_faith
    }

    pub const fn sins_forgiven(&self) -> usize {
        self.sins_forgiven
    }
}

// ============================================================================
// 4. Shared Faith Typestate, Executor, and `amen!` Macro
// ============================================================================

pub struct WithoutWorks;
pub struct WithWorks;

#[derive(Debug)]
pub struct Faith<State> {
    pub confession: &'static str,
    _state: PhantomData<State>,
}

impl Faith<WithoutWorks> {
    pub const fn confess(confession: &'static str) -> Self {
        Self {
            confession,
            _state: PhantomData,
        }
    }

    pub const fn is_alive(&self) -> bool {
        false
    }

    pub const fn act_in_love(self, _deed: &'static str) -> Faith<WithWorks> {
        Faith {
            confession: self.confession,
            _state: PhantomData,
        }
    }
}

impl Faith<WithWorks> {
    pub const fn is_alive(&self) -> bool {
        true
    }
}

/// Zero-dependency `#![no_std]` future executor using `Waker::noop()`.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

/// Declarative covenant assertion macro ("so be it").
#[macro_export]
macro_rules! amen {
    ($cond:expr $(,)?) => {
        assert!(
            $cond,
            "Amen assertion failed: scriptural invariant violated"
        )
    };
    ($left:expr, $right:expr $(,)?) => {
        assert_eq!($left, $right, "Amen assertion failed: values not equal")
    };
}
