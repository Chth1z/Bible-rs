//! # John Chapter 15 — The True Vine & Compile-Time Lifetime-Bound Branches
//!
//! Models the seventh `I AM` statement ("I am the true vine") with zero runtime `Option`:
//! - [`AbidingBranch<'vine>`] directly borrows `&'vine Vine` — it cannot outlive the Vine,
//!   and its [`bear_fruit`](AbidingBranch::bear_fruit) method is **infallible** (returns [`Fruit`]
//!   directly, never `Result`).
//! - Calling [`sever`](AbidingBranch::sever) consumes the branch into [`WitheredBranch`], a type
//!   on which `bear_fruit()` **does not even exist at compile time**.

pub const CHAPTER: u8 = 15;
pub const TITLE: &str = "The True Vine, Abiding Branches, and Pruning for Fruit";
pub const PATTERN: &str =
    "Infallible Lifetime-Bound AbidingBranch<'vine> -> Severed WitheredBranch (compile_fail)";

/// I AM #7 — John 15:1, 5.
pub const I_AM_SEVENTH: &str = "I am the true vine";
pub const GREATER_LOVE: &str =
    "Greater love hath no man than this, that a man lay down his life for his friends";

#[derive(Debug, PartialEq, Eq)]
pub struct Vine {
    pub sap_abundance: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Fruit {
    pub clusters: u32,
    pub abiding_witness: &'static str,
}

/// John 15:6 — "If a man abide not in me, he is cast forth as a branch, and is withered."
///
/// A severed branch has NO `bear_fruit()` method at compile time:
/// ```compile_fail
/// use bible_john::ch15::Vine;
///
/// let vine = Vine::true_vine();
/// let withered = vine.abide("Unabiding").sever();
/// let _impossible = withered.bear_fruit(); // Compile error: without me ye can do nothing!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct WitheredBranch {
    pub label: &'static str,
    pub reason: &'static str,
}

/// A living branch whose vitality is strictly lifetime-bound to `&'vine Vine`.
///
/// Attempting to make a branch outlive the Vine fails the Rust borrow checker:
/// ```compile_fail
/// use bible_john::ch15::{AbidingBranch, Vine};
///
/// let orphan: AbidingBranch<'_> = {
///     let temporary_vine = Vine::true_vine();
///     temporary_vine.abide("Orphan") // Compile error: `temporary_vine` does not live long enough!
/// };
/// let _ = orphan.bear_fruit();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct AbidingBranch<'vine> {
    pub label: &'static str,
    vine: &'vine Vine,
    pruned_times: u32,
}

impl Vine {
    pub const fn true_vine() -> Self {
        Self { sap_abundance: 3 }
    }

    /// John 15:4 — "Abide in me, and I in you."
    pub const fn abide(&self, label: &'static str) -> AbidingBranch<'_> {
        AbidingBranch {
            label,
            vine: self,
            pruned_times: 0,
        }
    }
}

impl<'vine> AbidingBranch<'vine> {
    pub const fn pruned_count(&self) -> u32 {
        self.pruned_times
    }

    /// John 15:5 — Abiding in the Vine infallibly bears fruit scaled by pruning.
    pub const fn bear_fruit(&self) -> Fruit {
        Fruit {
            clusters: self
                .vine
                .sap_abundance
                .saturating_mul(self.pruned_times + 1),
            abiding_witness: self.label,
        }
    }

    /// John 15:6 — Severing communion consumes the abiding branch into a [`WitheredBranch`].
    pub const fn sever(self) -> WitheredBranch {
        WitheredBranch {
            label: self.label,
            reason: "Without me ye can do nothing (John 15:5)",
        }
    }
}

/// John 15:1–2 — "My Father is the husbandman": prunes abiding branches to bear more fruit.
pub struct Vinedresser;

impl Vinedresser {
    pub fn prune(branch: &mut AbidingBranch<'_>) -> u32 {
        branch.pruned_times = branch.pruned_times.saturating_add(1);
        branch.pruned_times
    }
}

pub fn execute() -> bool {
    let vine = Vine::true_vine();
    let mut faithful = vine.abide("Abiding Disciple");
    let severed = vine.abide("Unabiding Branch").sever();

    let initial_yield = faithful.bear_fruit().clusters;
    let first_prune = Vinedresser::prune(&mut faithful);
    let second_prune = Vinedresser::prune(&mut faithful);
    let pruned_yield = faithful.bear_fruit().clusters;

    first_prune == 1
        && second_prune == 2
        && faithful.pruned_count() == 2
        && initial_yield == 3
        && pruned_yield == 9
        && severed.reason.contains("Without me ye can do nothing")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abiding_branch_infallibly_bears_more_fruit_when_pruned() {
        let vine = Vine::true_vine();
        let mut abiding = vine.abide("John");
        let before = abiding.bear_fruit();
        assert_eq!(Vinedresser::prune(&mut abiding), 1);
        let after = abiding.bear_fruit();
        assert!(after.clusters > before.clusters);

        let withered = abiding.sever();
        assert_eq!(withered.label, "John");
        assert!(execute());
    }
}
