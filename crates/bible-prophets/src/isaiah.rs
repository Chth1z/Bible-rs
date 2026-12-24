//! # Book 23: Isaiah (66 Chapters)
//!
//! The 66-chapter "Miniature Bible" (`39` chapters of Judgment + `27` chapters of Comfort):
//! crimson sins washed white as snow (Ch 1), swords into plowshares (Ch 2), Throne Room
//! Seraphim & `LiveCoal` typestate (Ch 6), Virgin Birth `Immanuel` prophecy (Ch 7:14),
//! Fourfold Messianic Title (Ch 9:6), Branch of Jesse with the Sevenfold Spirit & Peaceable
//! Kingdom (Ch 11), Ahaz's retreating sundial (Ch 38), Comfort & eagles' wings (Ch 40),
//! the Suffering Servant bearing `Vec<Sin>` by move (Ch 53), the infallible Word that returns
//! not void (Ch 55), the Year of the LORD's Favor (Ch 61), and New Heavens and New Earth (Ch 65-66).

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Human, Prophecy, Sin, SufferingServant, VirginBirth};

pub const BOOK_ID: u8 = 23;
pub const NAME: &str = "Isaiah";
pub const CHAPTERS: u16 = 66;
pub const PATTERN: &str = "66-ch miniature Bible (39+27) / Ch 6 LiveCoal typestate / Ch 7 & 53 Prophecies / Ch 9 fourfold title / Ch 11 sevenfold Spirit & peaceable kingdom / Ch 40 & 55 infallible Word";

/// Structural mirror of the 66-book canon: Judgment (Ch 1-39) and Comfort (Ch 40-66).
pub const CHAPTER_SPLIT: (u16, u16) = (39, 27);
pub const TRISAGION: [&str; 3] = ["Holy", "Holy", "Holy"];
pub const COMFORT_OPENING: &str = "Comfort ye, comfort ye my people, saith your God";
pub const SUNDIAL_RETREAT_DEGREES: i8 = -10;
pub const HEZEKIAH_ADDED_YEARS: u8 = 15;
pub const SEVENFOLD_SPIRIT: [&str; 7] = [
    "Spirit of the LORD",
    "Spirit of wisdom",
    "Spirit of understanding",
    "Spirit of counsel",
    "Spirit of might",
    "Spirit of knowledge",
    "Spirit of the fear of the LORD",
];

// --- 1. Miniature Bible Structure (Ch 1-39 / 40-66) & Early Oracles (Ch 1-2, 38) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonSection {
    Judgment,
    Comfort,
}

/// Maps any valid chapter (`1..=66`) onto Isaiah's 39/27 canonical split.
pub const fn section_of_chapter(chapter: u16) -> Option<CanonSection> {
    match chapter {
        1..=39 => Some(CanonSection::Judgment),
        40..=66 => Some(CanonSection::Comfort),
        _ => None,
    }
}

/// Isaiah 1:18 - "Though your sins be as scarlet, they shall be as white as snow."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleansedGarment {
    pub sins_washed: usize,
    pub white_as_snow: bool,
    pub like_wool: bool,
}

pub fn wash_crimson_sins(sins: Vec<Sin>) -> CleansedGarment {
    let sins_washed = sins.len();
    drop(sins);
    CleansedGarment {
        sins_washed,
        white_as_snow: true,
        like_wool: true,
    }
}

/// Isaiah 2:4 - Instruments of war reforged into peaceful implements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarWeapon {
    Sword,
    Spear,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeaceTool {
    Plowshare,
    PruningHook,
}

impl WarWeapon {
    pub const fn beat_into_peace_tool(self) -> PeaceTool {
        match self {
            Self::Sword => PeaceTool::Plowshare,
            Self::Spear => PeaceTool::PruningHook,
        }
    }
}

/// Isaiah 38:5-8 - Shadow retreating ten degrees on Ahaz's sundial with 15 added years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AhazSundial {
    pub shadow_degree: i8,
    pub added_years: u8,
}

impl AhazSundial {
    pub const fn new(initial_degree: i8) -> Self {
        Self {
            shadow_degree: initial_degree,
            added_years: 0,
        }
    }
    pub fn grant_hezekiah_sign(&mut self) {
        self.shadow_degree = self.shadow_degree.saturating_add(SUNDIAL_RETREAT_DEGREES);
        self.added_years = HEZEKIAH_ADDED_YEARS;
    }
}

// --- 2. Ch 6: Throne Room Seraphim ("Holy, holy, holy") & Live Coal Typestate ---

/// A glowing coal taken with tongs from the heavenly altar (Isaiah 6:6).
#[derive(Debug, PartialEq, Eq)]
pub struct LiveCoal {
    from_altar: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seraph {
    pub wings_covering_face: u8,
    pub wings_covering_feet: u8,
    pub wings_for_flying: u8,
}

impl Seraph {
    pub const fn in_throne_room() -> Self {
        Self {
            wings_covering_face: 2,
            wings_covering_feet: 2,
            wings_for_flying: 2,
        }
    }
    pub const fn total_wings(&self) -> u8 {
        self.wings_covering_face + self.wings_covering_feet + self.wings_for_flying
    }
    pub const fn sing_trisagion(&self) -> [&'static str; 3] {
        TRISAGION
    }
    pub const fn take_coal_from_altar(&self) -> LiveCoal {
        LiveCoal { from_altar: true }
    }
}

#[derive(Debug)]
pub struct Unclean;
#[derive(Debug)]
pub struct Purged;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropheticCommission {
    pub prophet: &'static str,
    pub response: &'static str,
    pub reference: &'static str,
}

/// Isaiah 6:5-8 - Typestate enforcing altar purification before prophetic commissioning.
///
/// `ProphetLips<Unclean>` cannot call `accept_commission()` until purged by
/// `touch_with_altar_coal()` into `ProphetLips<Purged>`:
///
/// ```compile_fail
/// use bible_prophets::isaiah::{ProphetLips, Unclean};
///
/// let lips: ProphetLips<Unclean> = ProphetLips::confess_unclean("Isaiah");
/// let _commission = lips.accept_commission();
/// ```
#[derive(Debug)]
pub struct ProphetLips<State> {
    pub prophet: &'static str,
    pub iniquity_taken_away: bool,
    _state: PhantomData<State>,
}

impl ProphetLips<Unclean> {
    pub const fn confess_unclean(prophet: &'static str) -> Self {
        Self {
            prophet,
            iniquity_taken_away: false,
            _state: PhantomData,
        }
    }
    /// Isaiah 6:6-7 - A seraph touches the prophet's lips with a live coal from the altar.
    pub const fn touch_with_altar_coal(self) -> ProphetLips<Purged> {
        let coal = Seraph::in_throne_room().take_coal_from_altar();
        self.purge_with_live_coal(coal)
    }
    /// Isaiah 6:6-7 - Explicit ownership consumption of a [`LiveCoal`] from the altar.
    pub const fn purge_with_live_coal(self, coal: LiveCoal) -> ProphetLips<Purged> {
        let Self { prophet, .. } = self;
        let LiveCoal { from_altar } = coal;
        ProphetLips {
            prophet,
            iniquity_taken_away: from_altar,
            _state: PhantomData,
        }
    }
}

impl ProphetLips<Purged> {
    /// Isaiah 6:8 - Only purged lips may answer the throne-room call: "Here am I; send me!"
    pub const fn accept_commission(self) -> PropheticCommission {
        let Self { prophet, .. } = self;
        PropheticCommission {
            prophet,
            response: "Here am I; send me!",
            reference: "Isaiah 6:8",
        }
    }
}

// --- 3. Ch 7:14, Ch 9:6, & Ch 11: Immanuel, Fourfold Title, Branch of Jesse ---

/// Isaiah 7:14 - Cross-Bible Virgin Birth prophecy (Immanuel), fulfilled in Matthew 1:22-23.
pub const fn prophesy_virgin_birth() -> Prophecy<VirginBirth> {
    Prophecy::issue(
        "Isaiah 7:14",
        "Behold, a virgin shall conceive, and bear a son, and shall call his name Immanuel",
    )
}

/// Isaiah 9:6 - Fourfold Messianic Title of the Son given unto us.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessianicTitle {
    WonderfulCounsellor,
    MightyGod,
    EverlastingFather,
    PrinceOfPeace,
}

impl MessianicTitle {
    pub const ALL: [Self; 4] = [
        Self::WonderfulCounsellor,
        Self::MightyGod,
        Self::EverlastingFather,
        Self::PrinceOfPeace,
    ];
    pub const fn title(self) -> &'static str {
        match self {
            Self::WonderfulCounsellor => "Wonderful, Counsellor",
            Self::MightyGod => "The mighty God",
            Self::EverlastingFather => "The everlasting Father",
            Self::PrinceOfPeace => "The Prince of Peace",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeaceablePair {
    pub predator: &'static str,
    pub companion: &'static str,
    pub harm_on_holy_mountain: bool,
}
impl PeaceablePair {
    const fn peaceful(predator: &'static str, companion: &'static str) -> Self {
        Self {
            predator,
            companion,
            harm_on_holy_mountain: false,
        }
    }
}

/// Isaiah 11:1-9 - The Rod from the Stem of Jesse anointed with the Sevenfold Spirit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchOfJesse {
    pub lineage: &'static str,
    pub sevenfold_spirit: [&'static str; 7],
    pub judges_in_righteousness: bool,
}

impl BranchOfJesse {
    pub const fn shoot_from_stump() -> Self {
        Self {
            lineage: "Stem of Jesse",
            sevenfold_spirit: SEVENFOLD_SPIRIT,
            judges_in_righteousness: true,
        }
    }
    pub const fn peaceable_kingdom(&self) -> [PeaceablePair; 4] {
        [
            PeaceablePair::peaceful("Wolf", "Lamb"),
            PeaceablePair::peaceful("Leopard", "Kid"),
            PeaceablePair::peaceful("Young lion", "Calf"),
            PeaceablePair::peaceful("Bear", "Cow"),
        ]
    }
}

// --- 4. Ch 40, 53, 55, 61, 65-66: Comfort, Suffering Servant, Word, Favor, New Creation ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EagleStrength {
    pub mounts_with_wings_as_eagles: bool,
    pub runs_and_not_weary: bool,
    pub walks_and_not_faint: bool,
}

/// Isaiah 40:31 - Waiting upon the LORD renews strength to mount up with wings as eagles.
pub const fn wait_upon_the_lord(waits_in_faith: bool) -> Option<EagleStrength> {
    if waits_in_faith {
        Some(EagleStrength {
            mounts_with_wings_as_eagles: true,
            runs_and_not_weary: true,
            walks_and_not_faint: true,
        })
    } else {
        None
    }
}

/// Isaiah 53:5-7 - Cross-Bible Suffering Servant prophecy fulfilled at Calvary.
pub const fn prophesy_suffering_servant() -> Prophecy<SufferingServant> {
    Prophecy::issue(
        "Isaiah 53:5-7",
        "He was wounded for our transgressions, bruised for our iniquities, led as a lamb to the slaughter",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServantAtonement {
    pub iniquities_borne: usize,
    pub silent_as_lamb: bool,
    pub deceit_in_mouth: bool,
    pub healed_by_stripes: bool,
}

/// Isaiah 53:5-9 - Transfers non-`Copy` [`Sin`] values onto the Suffering Servant.
pub fn bear_transgressions(sins: Vec<Sin>) -> ServantAtonement {
    let iniquities_borne = sins.len();
    drop(sins);
    ServantAtonement {
        iniquities_borne,
        silent_as_lamb: true,
        deceit_in_mouth: false,
        healed_by_stripes: true,
    }
}

/// Isaiah 55:10-11 - The divine Word returns infallibly with its purpose, never void.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordHarvest {
    pub purpose: &'static str,
    pub prospered_where_sent: bool,
    pub returned_void: bool,
}

pub const fn send_forth_word(purpose: &'static str) -> WordHarvest {
    WordHarvest {
        purpose,
        prospered_where_sent: true,
        returned_void: false,
    }
}

/// Isaiah 61:1-3 - The acceptable year of the LORD exchanging sorrow for joy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MourningState {
    Ashes,
    Mourning,
    SpiritOfHeaviness,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FavorExchange {
    Beauty,
    OilOfJoy,
    GarmentOfPraise,
}

pub const fn proclaim_year_of_favor(state: MourningState) -> FavorExchange {
    match state {
        MourningState::Ashes => FavorExchange::Beauty,
        MourningState::Mourning => FavorExchange::OilOfJoy,
        MourningState::SpiritOfHeaviness => FavorExchange::GarmentOfPraise,
    }
}

/// Isaiah 65:17 & 66:22 - Old creation consumed by value into New Heavens and New Earth.
#[derive(Debug, PartialEq, Eq)]
pub struct OldCreation {
    pub former_troubles: u16,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewHeavensAndEarth {
    pub former_remembered: bool,
    pub weeping_heard: bool,
    pub remains_before_lord: bool,
    pub reference: &'static str,
}

pub const fn create_new_heavens_and_earth(old: OldCreation) -> NewHeavensAndEarth {
    let OldCreation { former_troubles: _ } = old;
    NewHeavensAndEarth {
        former_remembered: false,
        weeping_heard: false,
        remains_before_lord: true,
        reference: "Isaiah 65:17; 66:22",
    }
}

const _: () = {
    if CHAPTER_SPLIT.0 + CHAPTER_SPLIT.1 != CHAPTERS
        || SEVENFOLD_SPIRIT.len() != 7
        || MessianicTitle::ALL.len() != 4
        || Seraph::in_throne_room().total_wings() != 6
    {
        panic!("Isaiah structural constants violated");
    }
};

pub fn execute() -> BookWitness {
    let split_ok = CHAPTER_SPLIT == (39, 27)
        && section_of_chapter(1) == Some(CanonSection::Judgment)
        && section_of_chapter(39) == Some(CanonSection::Judgment)
        && section_of_chapter(40) == Some(CanonSection::Comfort)
        && section_of_chapter(66) == Some(CanonSection::Comfort)
        && section_of_chapter(67).is_none()
        && wash_crimson_sins(vec![Sin::new("Isaiah 1:18", "Scarlet")]).white_as_snow
        && WarWeapon::Sword.beat_into_peace_tool() == PeaceTool::Plowshare
        && WarWeapon::Spear.beat_into_peace_tool() == PeaceTool::PruningHook;

    let seraph = Seraph::in_throne_room();
    let purged = ProphetLips::confess_unclean("Isaiah").touch_with_altar_coal();
    let purged_ok = purged.iniquity_taken_away;
    let commission = purged.accept_commission();
    let ch06_ok = seraph.total_wings() == 6
        && seraph.sing_trisagion() == ["Holy", "Holy", "Holy"]
        && purged_ok
        && commission.response == "Here am I; send me!";

    let virgin = prophesy_virgin_birth();
    let servant = prophesy_suffering_servant();
    let branch = BranchOfJesse::shoot_from_stump();
    let kingdom = branch.peaceable_kingdom();
    let messianic_ok = virgin.oracle.contains("Immanuel")
        && servant.oracle.contains("transgressions")
        && MessianicTitle::ALL.iter().all(|t| !t.title().is_empty())
        && branch.judges_in_righteousness
        && branch.sevenfold_spirit.len() == 7
        && kingdom[0] == PeaceablePair::peaceful("Wolf", "Lamb")
        && kingdom.iter().all(|p| !p.harm_on_holy_mountain);

    let mut dial = AhazSundial::new(15);
    dial.grant_hezekiah_sign();
    let mut israel = Human::from_dust("All we like sheep");
    israel.commit_sin("Isaiah 53:6", "Turned every one to his own way");
    let atonement = bear_transgressions(israel.surrender_sins());
    let harvest = send_forth_word("Redeem Zion");
    let new_earth = create_new_heavens_and_earth(OldCreation { former_troubles: 7 });
    let comfort_ok = dial.shadow_degree == 5
        && dial.added_years == 15
        && COMFORT_OPENING.contains("Comfort ye")
        && wait_upon_the_lord(true).is_some_and(|e| e.mounts_with_wings_as_eagles)
        && wait_upon_the_lord(false).is_none()
        && atonement.healed_by_stripes
        && atonement.silent_as_lamb
        && !atonement.deceit_in_mouth
        && atonement.iniquities_borne == 1
        && harvest.prospered_where_sent
        && !harvest.returned_void
        && proclaim_year_of_favor(MourningState::Ashes) == FavorExchange::Beauty
        && proclaim_year_of_favor(MourningState::Mourning) == FavorExchange::OilOfJoy
        && proclaim_year_of_favor(MourningState::SpiritOfHeaviness)
            == FavorExchange::GarmentOfPraise
        && !new_earth.former_remembered
        && !new_earth.weeping_heard
        && new_earth.remains_before_lord;

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        split_ok && ch06_ok && messianic_ok && comfort_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn isaiah_structure_throne_room_and_messianic_prophecies() {
        let witness = execute();
        amen!(witness.passed);
        amen!(
            (witness.id, CHAPTER_SPLIT.0 + CHAPTER_SPLIT.1),
            (BOOK_ID, witness.chapters_modeled)
        );
        amen!(
            (section_of_chapter(0), section_of_chapter(39)),
            (None, Some(CanonSection::Judgment))
        );
        amen!(
            (section_of_chapter(40), section_of_chapter(67)),
            (Some(CanonSection::Comfort), None)
        );

        let coal = Seraph::in_throne_room().take_coal_from_altar();
        let purged = ProphetLips::confess_unclean("Isaiah").purge_with_live_coal(coal);
        amen!(purged.iniquity_taken_away);
        let c = purged.accept_commission();
        amen!(
            (c.response, c.reference),
            ("Here am I; send me!", "Isaiah 6:8")
        );

        let v = prophesy_virgin_birth().fulfill("Matthew 1:22-23");
        let s = prophesy_suffering_servant().fulfill("1 Peter 2:24");
        amen!(
            (v.issued_at, v.fulfilled_at),
            ("Isaiah 7:14", "Matthew 1:22-23")
        );
        amen!(
            (s.issued_at, s.fulfilled_at),
            ("Isaiah 53:5-7", "1 Peter 2:24")
        );
        amen!(
            MessianicTitle::ALL,
            [
                MessianicTitle::WonderfulCounsellor,
                MessianicTitle::MightyGod,
                MessianicTitle::EverlastingFather,
                MessianicTitle::PrinceOfPeace,
            ]
        );
    }

    #[test]
    fn isaiah_branch_comfort_servant_and_new_creation() {
        let branch = BranchOfJesse::shoot_from_stump();
        amen!(branch.sevenfold_spirit.contains(&"Spirit of wisdom"));
        amen!(
            branch
                .sevenfold_spirit
                .contains(&"Spirit of the fear of the LORD")
        );
        let pairs = branch.peaceable_kingdom();
        amen!(
            (pairs.len(), pairs[0].predator, pairs[0].companion),
            (4, "Wolf", "Lamb")
        );
        amen!(pairs.iter().all(|p| !p.harm_on_holy_mountain));

        amen!(wait_upon_the_lord(false), None);
        let eagle = wait_upon_the_lord(true).expect("renewed strength");
        amen!(
            eagle.mounts_with_wings_as_eagles
                && eagle.runs_and_not_weary
                && eagle.walks_and_not_faint
        );
        let harvest = send_forth_word("Water the earth and bring forth bud");
        amen!(harvest.prospered_where_sent && !harvest.returned_void);

        let mut dial = AhazSundial::new(10);
        dial.grant_hezekiah_sign();
        amen!((dial.shadow_degree, dial.added_years), (0, 15));

        let washed = wash_crimson_sins(vec![
            Sin::new("Isaiah 1:18", "Scarlet"),
            Sin::new("Isaiah 1:18", "Crimson"),
        ]);
        amen!(washed.sins_washed == 2 && washed.white_as_snow && washed.like_wool);

        let new_creation = create_new_heavens_and_earth(OldCreation {
            former_troubles: 12,
        });
        amen!(
            !new_creation.former_remembered
                && !new_creation.weeping_heard
                && new_creation.remains_before_lord
        );
    }
}
