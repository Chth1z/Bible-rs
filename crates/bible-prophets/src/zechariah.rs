//! # Book 38: Zechariah — Eight Night Visions, Spirit Power, Humble King, and Living Waters
//!
//! Models the 14-chapter post-exilic apocalypse with the richest Messianic density
//! among the Twelve Minor Prophets:
//! - Ch 1–6: All [`EIGHT_NIGHT_VISIONS`] (red horse among myrtles, 4 horns & 4 craftsmen,
//!   measuring line & wall of fire, [`HighPriest`] Joshua's filthy garments replaced by a
//!   clean robe, Golden Lampstand with two olive trees powered solely by
//!   [`PowerSource::SpiritOfTheLord`], flying scroll, woman in ephah, and 4 chariots).
//! - Ch 6:12–13: Crowning of the Priest-King BRANCH.
//! - Ch 9:9: Humble King entering Zion exclusively on [`RoyalMount::ColtOfADonkey`].
//! - Ch 11–14: [`THIRTY_PIECES_OF_SILVER`], [`PIERCED_ORACLE`], [`MountOfOlives`] split
//!   in two, and perpetual [`LivingWatersOutflow`] streaming from Jerusalem.

use bible_core::{BookWitness, Sin};
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 38;
pub const NAME: &str = "Zechariah";
pub const CHAPTERS: u16 = 14;
pub const PATTERN: &str = "All 8 Night Visions / Joshua Filthy->Clean move / Spirit-only Lampstand / RoyalMount::ColtOfADonkey / 30 silver & Pierced / Mount of Olives split";

pub const NOT_BY_MIGHT: &str =
    "Not by might, nor by power, but by my spirit, saith the LORD of hosts";
pub const THIRTY_PIECES_OF_SILVER: u16 = 30;
pub const PIERCED_ORACLE: &str = "They shall look upon me whom they have pierced, and they shall mourn for him, as one mourneth for his only son";
pub const HOLINESS_ON_HORSE_BELLS: &str = "HOLINESS UNTO THE LORD";

// --- Ch 1-6: All Eight Night Visions ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightVisionKind {
    RedHorseAmongMyrtles,
    FourHornsAndFourCraftsmen,
    MeasuringLineAndWallOfFire,
    JoshuaCleanRobe,
    GoldenLampstandAndTwoOlives,
    FlyingScroll,
    WomanInEphah,
    FourChariotsBetweenBrassMountains,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NightVision {
    pub number: u8,
    pub reference: &'static str,
    pub kind: NightVisionKind,
    pub emblem: &'static str,
    pub meaning: &'static str,
}

impl NightVision {
    pub const fn new(
        number: u8,
        reference: &'static str,
        kind: NightVisionKind,
        emblem: &'static str,
        meaning: &'static str,
    ) -> Self {
        Self {
            number,
            reference,
            kind,
            emblem,
            meaning,
        }
    }
}

/// Zechariah 1:7-6:8 — Complete canonical sequence of all eight night visions.
pub const EIGHT_NIGHT_VISIONS: [NightVision; 8] = [
    NightVision::new(
        1,
        "Zechariah 1:7-17",
        NightVisionKind::RedHorseAmongMyrtles,
        "Red horse among myrtle trees with patrolling steeds",
        "The LORD is jealous for Jerusalem and returns to rebuild His house",
    ),
    NightVision::new(
        2,
        "Zechariah 1:18-21",
        NightVisionKind::FourHornsAndFourCraftsmen,
        "Four scattering horns countered by four craftsmen",
        "Every oppressive empire is cast down by appointed deliverance",
    ),
    NightVision::new(
        3,
        "Zechariah 2:1-13",
        NightVisionKind::MeasuringLineAndWallOfFire,
        "Measuring line halted before unwalled Jerusalem",
        "The LORD Himself is a wall of fire round about and the glory within",
    ),
    NightVision::new(
        4,
        "Zechariah 3:1-10",
        NightVisionKind::JoshuaCleanRobe,
        "Joshua's filthy garments replaced by clean robe and fair mitre",
        "Iniquity removed in one day by grace; the BRANCH promised",
    ),
    NightVision::new(
        5,
        "Zechariah 4:1-14",
        NightVisionKind::GoldenLampstandAndTwoOlives,
        "Seven-lamp golden lampstand fed directly by two olive trees",
        NOT_BY_MIGHT,
    ),
    NightVision::new(
        6,
        "Zechariah 5:1-4",
        NightVisionKind::FlyingScroll,
        "Flying scroll twenty cubits by ten cubits",
        "Covenant curse purges thieves and false swearers from the land",
    ),
    NightVision::new(
        7,
        "Zechariah 5:5-11",
        NightVisionKind::WomanInEphah,
        "Wickedness sealed under a talent of lead inside an ephah basket",
        "Idolatry and corruption banished to the land of Shinar",
    ),
    NightVision::new(
        8,
        "Zechariah 6:1-8",
        NightVisionKind::FourChariotsBetweenBrassMountains,
        "Four chariots issuing from between two mountains of brass",
        "Four spirits of heaven patrol the earth and quiet the north country",
    ),
];

pub const fn craftsmen_overthrow_horns(horns: u8, craftsmen: u8) -> bool {
    horns == 4 && craftsmen == 4
}

// --- Vision 4 (Ch 3): Joshua's Filthy Garments Replaced by a Clean Robe ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilthyGarments;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanRobe;

/// Zechariah 3:1-7 — Joshua cannot keep the LORD's courts while in [`FilthyGarments`];
/// iniquity must be removed and replaced by a [`CleanRobe`].
///
/// ```compile_fail
/// use bible_prophets::zechariah::HighPriest;
///
/// let joshua = HighPriest::standing_before_angel("Joshua");
/// let _ = joshua.keep_my_courts(); // Compile error: requires HighPriest<CleanRobe>!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct HighPriest<Garment> {
    pub name: &'static str,
    pub satan_rebuked: bool,
    pub brand_plucked_from_fire: bool,
    pub fair_mitre: bool,
    _garment: PhantomData<Garment>,
}

impl HighPriest<FilthyGarments> {
    pub const fn standing_before_angel(name: &'static str) -> Self {
        Self {
            name,
            satan_rebuked: false,
            brand_plucked_from_fire: true,
            fair_mitre: false,
            _garment: PhantomData,
        }
    }

    /// Zechariah 3:2-5 — Rebukes Satan, consumes `Sin` by value, and clothes with clean raiment.
    pub fn clothe_with_change_of_raiment(self, iniquity: Sin) -> HighPriest<CleanRobe> {
        let _ = iniquity;
        HighPriest {
            name: self.name,
            satan_rebuked: true,
            brand_plucked_from_fire: self.brand_plucked_from_fire,
            fair_mitre: true,
            _garment: PhantomData,
        }
    }
}

impl HighPriest<CleanRobe> {
    pub const fn keep_my_courts(&self) -> bool {
        self.satan_rebuked && self.fair_mitre
    }
}

// --- Vision 5 (Ch 4) & Ch 6: Golden Lampstand Powered by the Spirit & BRANCH Priest-King ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSource {
    HumanMight,
    HumanPower,
    SpiritOfTheLord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreatMountain {
    pub obstacle: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelPlain {
    pub lampstand_lamps: u8,
    pub olive_trees: u8,
    pub capstone_shout: &'static str,
}

impl GreatMountain {
    pub const fn before_zerubbabel() -> Self {
        Self {
            obstacle: "Imperial opposition and rubble",
        }
    }

    pub const fn level_into_plain(self, source: PowerSource) -> Result<LevelPlain, &'static str> {
        let _ = self.obstacle;
        match source {
            PowerSource::SpiritOfTheLord => Ok(LevelPlain {
                lampstand_lamps: 7,
                olive_trees: 2,
                capstone_shout: "Grace, grace unto it!",
            }),
            PowerSource::HumanMight | PowerSource::HumanPower => Err(NOT_BY_MIGHT),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchPriestKing {
    pub title: &'static str,
    pub builds_temple: bool,
    pub priest_upon_throne: bool,
    pub counsel_of_peace: bool,
}

pub const fn crown_branch_priest_king() -> BranchPriestKing {
    BranchPriestKing {
        title: "The BRANCH",
        builds_temple: true,
        priest_upon_throne: true,
        counsel_of_peace: true,
    }
}

// --- Ch 9:9: Humble King Riding on a Colt of a Donkey ---

/// Zechariah 9:9-10 — War chariots and battle horses are cut off; Zion's King rides a donkey colt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoyalMount {
    WarChariot,
    BattleHorse,
    ColtOfADonkey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZionKingEntry {
    pub mount: RoyalMount,
    pub just_and_having_salvation: bool,
    pub lowly: bool,
    pub speaks_peace_to_nations: bool,
}

pub const fn enter_zion_as_king(mount: RoyalMount) -> Result<ZionKingEntry, &'static str> {
    match mount {
        RoyalMount::ColtOfADonkey => Ok(ZionKingEntry {
            mount,
            just_and_having_salvation: true,
            lowly: true,
            speaks_peace_to_nations: true,
        }),
        RoyalMount::WarChariot | RoyalMount::BattleHorse => {
            Err("Chariot and battle horse are cut off from Ephraim and Jerusalem (Zechariah 9:10)")
        }
    }
}

// --- Ch 11-14: Thirty Pieces of Silver, Pierced Oracle, Mount of Olives Split, Living Waters ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShepherdValuation {
    pub broken_staves: [&'static str; 2],
    pub silver_pieces: u16,
    pub cast_to_potter_in_house_of_lord: bool,
}

pub const fn weigh_shepherd_wages() -> ShepherdValuation {
    ShepherdValuation {
        broken_staves: ["Beauty", "Bands"],
        silver_pieces: THIRTY_PIECES_OF_SILVER,
        cast_to_potter_in_house_of_lord: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PiercedMessiahOracle {
    pub spirit_of_grace_poured: bool,
    pub oracle: &'static str,
    pub fountain_opened_for_sin: bool,
    pub shepherd_smitten_sheep_scattered: bool,
}

pub const fn reveal_pierced_oracle() -> PiercedMessiahOracle {
    PiercedMessiahOracle {
        spirit_of_grace_poured: true,
        oracle: PIERCED_ORACLE,
        fountain_opened_for_sin: true,
        shepherd_smitten_sheep_scattered: true,
    }
}

/// Zechariah 14:4 — Ownership-consuming split of the Mount of Olives into north and south halves.
#[derive(Debug, PartialEq, Eq)]
pub struct MountOfOlives {
    pub east_of_jerusalem: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SplitMountOfOlives {
    pub half_removed_north: bool,
    pub half_removed_south: bool,
    pub valley_axis: &'static str,
}

impl MountOfOlives {
    pub const fn before_jerusalem() -> Self {
        Self {
            east_of_jerusalem: true,
        }
    }

    pub const fn split_in_two(self) -> SplitMountOfOlives {
        let _ = self.east_of_jerusalem;
        SplitMountOfOlives {
            half_removed_north: true,
            half_removed_south: true,
            valley_axis: "East to West",
        }
    }
}

/// Zechariah 14:8-9, 20 — Living waters flowing perpetually from Jerusalem to both seas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivingWatersOutflow {
    pub origin: &'static str,
    pub toward_former_eastern_sea: bool,
    pub toward_hinder_western_sea: bool,
    pub flows_in_summer: bool,
    pub flows_in_winter: bool,
    pub one_lord_over_all_earth: bool,
    pub horse_bells_inscription: &'static str,
}

impl LivingWatersOutflow {
    pub const fn from_jerusalem() -> Self {
        Self {
            origin: "Jerusalem",
            toward_former_eastern_sea: true,
            toward_hinder_western_sea: true,
            flows_in_summer: true,
            flows_in_winter: true,
            one_lord_over_all_earth: true,
            horse_bells_inscription: HOLINESS_ON_HORSE_BELLS,
        }
    }

    pub const fn flows_perpetually(&self) -> bool {
        self.toward_former_eastern_sea
            && self.toward_hinder_western_sea
            && self.flows_in_summer
            && self.flows_in_winter
    }
}

/// Executes and verifies the full 14-chapter Zechariah witness.
pub fn execute() -> BookWitness {
    let joshua_clean = HighPriest::standing_before_angel("Joshua")
        .clothe_with_change_of_raiment(Sin::new("Zechariah 3:4", "Filthy priestly iniquity"));
    let branch = crown_branch_priest_king();
    let wages = weigh_shepherd_wages();
    let pierced = reveal_pierced_oracle();
    let split = MountOfOlives::before_jerusalem().split_in_two();
    let waters = LivingWatersOutflow::from_jerusalem();

    let passed = EIGHT_NIGHT_VISIONS.len() == 8
        && EIGHT_NIGHT_VISIONS[0].kind == NightVisionKind::RedHorseAmongMyrtles
        && EIGHT_NIGHT_VISIONS[7].kind == NightVisionKind::FourChariotsBetweenBrassMountains
        && craftsmen_overthrow_horns(4, 4)
        && joshua_clean.keep_my_courts()
        && joshua_clean.brand_plucked_from_fire
        && GreatMountain::before_zerubbabel()
            .level_into_plain(PowerSource::HumanMight)
            .is_err()
        && GreatMountain::before_zerubbabel()
            .level_into_plain(PowerSource::SpiritOfTheLord)
            .is_ok_and(|p| p.lampstand_lamps == 7 && p.olive_trees == 2)
        && branch.builds_temple
        && branch.priest_upon_throne
        && branch.counsel_of_peace
        && enter_zion_as_king(RoyalMount::WarChariot).is_err()
        && enter_zion_as_king(RoyalMount::ColtOfADonkey).is_ok_and(|e| {
            e.mount == RoyalMount::ColtOfADonkey && e.lowly && e.just_and_having_salvation
        })
        && wages.silver_pieces == 30
        && wages.cast_to_potter_in_house_of_lord
        && pierced.spirit_of_grace_poured
        && pierced.oracle == PIERCED_ORACLE
        && pierced.fountain_opened_for_sin
        && pierced.shepherd_smitten_sheep_scattered
        && split.half_removed_north
        && split.half_removed_south
        && split.valley_axis == "East to West"
        && waters.flows_perpetually()
        && waters.one_lord_over_all_earth
        && waters.horse_bells_inscription == HOLINESS_ON_HORSE_BELLS;

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn zechariah_witness_and_all_eight_night_visions() {
        let w = execute();
        amen!(w.id, 38);
        amen!(w.name, "Zechariah");
        amen!(w.chapters_modeled, 14);
        amen!(w.passed);

        amen!(EIGHT_NIGHT_VISIONS.len(), 8);
        for (idx, vision) in EIGHT_NIGHT_VISIONS.iter().enumerate() {
            amen!(usize::from(vision.number), idx + 1);
        }
        amen!(craftsmen_overthrow_horns(4, 4));
        amen!(!craftsmen_overthrow_horns(4, 3));

        let joshua = HighPriest::standing_before_angel("Joshua")
            .clothe_with_change_of_raiment(Sin::new("Zechariah 3:4", "Removed iniquity"));
        amen!(joshua.keep_my_courts());

        amen!(
            GreatMountain::before_zerubbabel()
                .level_into_plain(PowerSource::HumanMight)
                .is_err()
        );
        amen!(
            GreatMountain::before_zerubbabel()
                .level_into_plain(PowerSource::HumanPower)
                .is_err()
        );
        let plain = GreatMountain::before_zerubbabel()
            .level_into_plain(PowerSource::SpiritOfTheLord)
            .expect("Spirit of the LORD levels the mountain");
        amen!(plain.lampstand_lamps, 7);
        amen!(plain.olive_trees, 2);
    }

    #[test]
    fn humble_king_passion_and_eschatological_climax() {
        amen!(enter_zion_as_king(RoyalMount::WarChariot).is_err());
        amen!(enter_zion_as_king(RoyalMount::BattleHorse).is_err());
        let entry =
            enter_zion_as_king(RoyalMount::ColtOfADonkey).expect("humble king rides donkey colt");
        amen!(entry.mount, RoyalMount::ColtOfADonkey);
        amen!(entry.lowly);
        amen!(entry.speaks_peace_to_nations);

        let wages = weigh_shepherd_wages();
        amen!(wages.silver_pieces, THIRTY_PIECES_OF_SILVER);
        amen!(wages.broken_staves, ["Beauty", "Bands"]);
        amen!(reveal_pierced_oracle().oracle, PIERCED_ORACLE);

        let split = MountOfOlives::before_jerusalem().split_in_two();
        amen!(split.half_removed_north);
        amen!(split.half_removed_south);

        let waters = LivingWatersOutflow::from_jerusalem();
        amen!(waters.flows_perpetually());
        amen!(waters.origin, "Jerusalem");
    }
}
