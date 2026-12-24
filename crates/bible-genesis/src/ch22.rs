//! Genesis Chapter 22: The Binding of Isaac on Mount Moriah.
//!
//! Compile-time typestate makes sacrificing Isaac literally **unrepresentable**:
//! `MoriahAltar<IsaacBound>` has NO `offer_burnt_sacrifice()` method — only after
//! `jehovah_jireh_substitute` replaces Isaac with the thicket ram does
//! `MoriahAltar<RamProvided>` unlock the burnt offering.

use bible_core::{AbrahamicPromise, Covenant, Faith, WithWorks};
use core::marker::PhantomData;

pub const CHAPTER: u8 = 22;
pub const TITLE: &str = "The Binding of Isaac and Jehovah-Jireh";
pub const PATTERN: &str =
    "Compile-time substitution typestate (MoriahAltar<IsaacBound> -> MoriahAltar<RamProvided>)";

pub struct IsaacBound;
pub struct RamProvided;

/// Non-`Copy` proof that Isaac walked down Mount Moriah alive and unharmed.
#[derive(Debug, PartialEq, Eq)]
pub struct SparedIsaac {
    pub name: &'static str,
    pub alive: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AcceptedBurntOffering {
    pub place_named: &'static str,
    pub substituted_ram: bool,
    pub covenant_oath: Covenant<AbrahamicPromise>,
}

/// Altar on Mount Moriah parameterized by compile-time offering state.
///
/// Attempting to sacrifice Isaac directly without Jehovah-Jireh's substitution fails to compile:
/// ```compile_fail
/// use bible_genesis::ch22::MoriahAltar;
///
/// let altar = MoriahAltar::bind_isaac_on_wood();
/// let _forbidden = altar.offer_burnt_sacrifice(); // Compile error: Lay not thine hand upon the lad!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct MoriahAltar<State> {
    pub mountain: &'static str,
    wood_arranged: bool,
    _state: PhantomData<State>,
}

impl MoriahAltar<IsaacBound> {
    pub const fn bind_isaac_on_wood() -> Self {
        Self {
            mountain: "Mount Moriah",
            wood_arranged: true,
            _state: PhantomData,
        }
    }

    /// Genesis 22:12–14: The Angel of the LORD halts the knife and provides a ram caught in a
    /// thicket — releasing [`SparedIsaac`] alive and transitioning the altar to `RamProvided`.
    pub const fn jehovah_jireh_substitute(self) -> (SparedIsaac, MoriahAltar<RamProvided>) {
        (
            SparedIsaac {
                name: "Isaac",
                alive: true,
            },
            MoriahAltar {
                mountain: self.mountain,
                wood_arranged: self.wood_arranged,
                _state: PhantomData,
            },
        )
    }
}

impl MoriahAltar<RamProvided> {
    /// Only exists on `MoriahAltar<RamProvided>` — statically preventing harm to Isaac.
    pub const fn offer_burnt_sacrifice(self) -> AcceptedBurntOffering {
        assert!(self.wood_arranged);
        AcceptedBurntOffering {
            place_named: "Jehovah-jireh",
            substituted_ram: true,
            covenant_oath: Covenant::establish(
                "Genesis 22:16-18",
                "By myself have I sworn: in thy seed shall all nations be blessed",
            ),
        }
    }
}

/// Completes Abraham's tested faith into active obedience (Genesis 22:12; James 2:21–22).
pub const fn test_abrahams_faith() -> Faith<WithWorks> {
    Faith::confess("My son, God will provide himself a lamb for a burnt offering")
        .act_in_love("Ascended Mount Moriah in full obedience")
}

pub fn execute() -> bool {
    let faith = test_abrahams_faith();
    let altar = MoriahAltar::bind_isaac_on_wood();
    let on_moriah = altar.mountain == "Mount Moriah";
    let (spared, ram_altar) = altar.jehovah_jireh_substitute();
    let accepted = ram_altar.offer_burnt_sacrifice();

    faith.is_alive()
        && on_moriah
        && spared.name == "Isaac"
        && spared.alive
        && accepted.place_named == "Jehovah-jireh"
        && accepted.substituted_ram
        && accepted.covenant_oath.reference == "Genesis 22:16-18"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jehovah_jireh_replaces_isaac_with_ram() {
        assert!(execute());
        let (isaac, altar) = MoriahAltar::bind_isaac_on_wood().jehovah_jireh_substitute();
        assert!(isaac.alive);
        let accepted = altar.offer_burnt_sacrifice();
        assert_eq!(accepted.place_named, "Jehovah-jireh");
    }
}
