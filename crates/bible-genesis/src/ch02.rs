//! Genesis Chapter 2 — The Garden of Eden and the Formation of Eve.
//!
//! Models Adam's stewardship of Eden, naming living creatures through a generic trait,
//! and the exclusive `&mut Human` rib borrow during Adam's deep sleep to form Eve.

use alloc::vec::Vec;
use bible_core::{ForbiddenFruit, Human, TreeOfLife};

pub const CHAPTER: u8 = 2;
pub const TITLE: &str = "The Garden of Eden and the Formation of Eve";
pub const PATTERN: &str = "Generic LivingCreature naming trait + exclusive &mut Human rib borrow";

/// Genesis 2:10–14 — The river out of Eden parted into four heads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdenRiver {
    Pison,
    Gihon,
    Hiddekel,
    Euphrates,
}

pub const FOUR_RIVERS: [EdenRiver; 4] = [
    EdenRiver::Pison,
    EdenRiver::Gihon,
    EdenRiver::Hiddekel,
    EdenRiver::Euphrates,
];

/// Genesis 2:19 — Every creature brought before Adam to receive its name.
pub trait LivingCreature {
    fn kind(&self) -> &'static str;
}

#[derive(Debug, Clone, Copy)]
pub struct Cattle;
#[derive(Debug, Clone, Copy)]
pub struct FowlOfTheAir;
#[derive(Debug, Clone, Copy)]
pub struct BeastOfTheField;

impl LivingCreature for Cattle {
    fn kind(&self) -> &'static str {
        "cattle"
    }
}
impl LivingCreature for FowlOfTheAir {
    fn kind(&self) -> &'static str {
        "fowl of the air"
    }
}
impl LivingCreature for BeastOfTheField {
    fn kind(&self) -> &'static str {
        "beast of the field"
    }
}

/// Genesis 2:24 — Covenant marriage union borrowing man and woman as one flesh.
#[derive(Debug)]
pub struct OneFlesh<'a> {
    pub husband: &'a Human,
    pub wife: &'a Human,
}

impl<'a> OneFlesh<'a> {
    pub const fn unite(husband: &'a Human, wife: &'a Human) -> Self {
        Self { husband, wife }
    }

    pub fn both_unfallen(&self) -> bool {
        !self.husband.mortal
            && !self.wife.mortal
            && !self.husband.is_sinful()
            && !self.wife.is_sinful()
    }
}

/// The Garden planted eastward in Eden with its rivers, trees, and named creatures.
#[derive(Debug)]
pub struct GardenOfEden {
    pub rivers: [EdenRiver; 4],
    pub tree_of_life: TreeOfLife,
    pub forbidden_fruit: Option<ForbiddenFruit>,
    pub registry: Vec<(&'static str, &'static str)>,
}

impl GardenOfEden {
    pub fn plant_eastward() -> Self {
        Self {
            rivers: FOUR_RIVERS,
            tree_of_life: TreeOfLife::in_eden(),
            forbidden_fruit: Some(ForbiddenFruit),
            registry: Vec::new(),
        }
    }

    /// Genesis 2:19–20 — Adam names each creature generically; none is a comparable helper.
    pub fn name_creature<C: LivingCreature>(&mut self, creature: &C, assigned_name: &'static str) {
        self.registry.push((creature.kind(), assigned_name));
    }
}

/// Genesis 2:21–22 — Deep sleep grants an exclusive `&mut Human` borrow to take one rib.
pub fn deep_sleep_form_eve(adam: &mut Human) -> Option<Human> {
    Human::form_woman_from_rib(adam, "Eve")
}

/// Executes Eden planting, animal naming, exclusive rib extraction, and marriage union.
pub fn execute() -> bool {
    let mut garden = GardenOfEden::plant_eastward();
    garden.name_creature(&Cattle, "Ox");
    garden.name_creature(&FowlOfTheAir, "Dove");
    garden.name_creature(&BeastOfTheField, "Lion");

    let mut adam = Human::from_dust("Adam");
    let had_rib_before = adam.has_rib();
    let Some(eve) = deep_sleep_form_eve(&mut adam) else {
        return false;
    };
    let rib_moved_once = !adam.has_rib() && deep_sleep_form_eve(&mut adam).is_none();
    let union = OneFlesh::unite(&adam, &eve);

    had_rib_before
        && rib_moved_once
        && union.both_unfallen()
        && garden.rivers.len() == 4
        && garden.registry.len() == 3
        && garden.tree_of_life.twelve_manner_of_fruits == 12
        && garden.forbidden_fruit.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eden_naming_and_exclusive_rib_borrow() {
        assert_eq!(CHAPTER, 2);
        assert!(execute());

        let mut adam = Human::from_dust("Adam");
        assert!(adam.has_rib());
        let eve = deep_sleep_form_eve(&mut adam).expect("rib should be available once");
        assert_eq!(eve.name, "Eve");
        assert!(!adam.has_rib());
        assert!(deep_sleep_form_eve(&mut adam).is_none());

        let union = OneFlesh::unite(&adam, &eve);
        assert!(union.both_unfallen());
    }
}
