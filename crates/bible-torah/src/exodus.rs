//! # Book 2: Exodus (`Shemot`, 40 Chapters)
//!
//! Deliverance from Egypt: Hebrew midwives & ark of bulrushes, the Burning Bush
//! (`&'static DIVINE_ESSENCE`), Ten Plagues state machine, Passover blood typestate,
//! Joseph's bones oath, Red Sea `slice::split_at_mut`, `'day`-scoped Manna,
//! Mount Sinai's `const` Ten Commandments, renewed tablets, and the Tabernacle.

use core::marker::PhantomData;

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence, JosephBonesPromise, Prophecy};

pub const BOOK_ID: u8 = 2;
pub const NAME: &str = "Exodus";
pub const CHAPTERS: u16 = 40;
pub const PATTERN: &str = "slice::split_at_mut Red Sea / 'day Manna lifetime / Passover typestate / const Ten Commandments";

/// Exodus 20:3-17 - The Ten Commandments spoken from Mount Sinai.
pub const TEN_COMMANDMENTS: [&str; 10] = [
    "Thou shalt have no other gods before me",
    "Thou shalt not make unto thee any graven image",
    "Thou shalt not take the name of the LORD thy God in vain",
    "Remember the sabbath day, to keep it holy",
    "Honour thy father and thy mother",
    "Thou shalt not kill",
    "Thou shalt not commit adultery",
    "Thou shalt not steal",
    "Thou shalt not bear false witness against thy neighbour",
    "Thou shalt not covet",
];

// --- Ch 1-4: Midwives, Ark of Bulrushes, Burning Bush, & Signs of Staff/Hand ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HebrewMidwife {
    pub name: &'static str,
    pub fears_god: bool,
}

impl HebrewMidwife {
    pub const SHIPHRAH: Self = Self {
        name: "Shiphrah",
        fears_god: true,
    };
    pub const PUAH: Self = Self {
        name: "Puah",
        fears_god: true,
    };
    pub const fn defy_pharaoh_and_save(&self) -> bool {
        self.fears_god
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArkOfBulrushes {
    pub daubed_with_pitch: bool,
    pub occupant: &'static str,
}

impl ArkOfBulrushes {
    pub const fn launch_on_nile(occupant: &'static str) -> Self {
        Self {
            daubed_with_pitch: true,
            occupant,
        }
    }
    pub fn draw_from_water(self) -> Option<&'static str> {
        self.daubed_with_pitch.then_some(self.occupant)
    }
}

/// Exodus 3:2-14 - Bush aflame yet unconsumed, referencing `&'static DIVINE_ESSENCE`.
#[derive(Debug, Clone, Copy)]
pub struct BurningBush {
    pub aflame: bool,
    pub consumed: bool,
    essence: &'static Essence,
}

impl BurningBush {
    pub const fn on_horeb() -> Self {
        Self {
            aflame: true,
            consumed: false,
            essence: &DIVINE_ESSENCE,
        }
    }
    pub const fn reveal_essence(&self) -> &'static Essence {
        self.essence
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaffForm {
    ShepherdRod,
    Serpent,
}

impl StaffForm {
    pub const fn cast_on_ground(self) -> Self {
        Self::Serpent
    }
    pub const fn take_by_tail(self) -> Self {
        Self::ShepherdRod
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandSign {
    Healthy,
    LeprousAsSnow,
    RestoredLikeFlesh,
}

impl HandSign {
    pub const fn put_in_bosom(self) -> Self {
        match self {
            Self::Healthy => Self::LeprousAsSnow,
            Self::LeprousAsSnow | Self::RestoredLikeFlesh => Self::RestoredLikeFlesh,
        }
    }
}

// --- Ch 5-11: All Ten Plagues State Machine & Pharaoh's Hardened Heart ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plague {
    WaterToBlood = 1,
    Frogs = 2,
    Lice = 3,
    Flies = 4,
    LivestockPestilence = 5,
    Boils = 6,
    Hail = 7,
    Locusts = 8,
    Darkness = 9,
    DeathOfFirstborn = 10,
}

impl Plague {
    pub const ALL: [Self; 10] = [
        Self::WaterToBlood,
        Self::Frogs,
        Self::Lice,
        Self::Flies,
        Self::LivestockPestilence,
        Self::Boils,
        Self::Hail,
        Self::Locusts,
        Self::Darkness,
        Self::DeathOfFirstborn,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EgyptJudgment {
    plagues_sent: usize,
    pub pharaoh_hardened_heart_count: u8,
    pub israel_released: bool,
}

impl EgyptJudgment {
    pub const fn new() -> Self {
        Self {
            plagues_sent: 0,
            pharaoh_hardened_heart_count: 0,
            israel_released: false,
        }
    }

    pub fn strike_next(&mut self) -> Option<Plague> {
        let plague = *Plague::ALL.get(self.plagues_sent)?;
        self.plagues_sent += 1;
        if matches!(plague, Plague::DeathOfFirstborn) {
            self.israel_released = true;
        } else {
            self.pharaoh_hardened_heart_count += 1;
        }
        Some(plague)
    }

    pub const fn plagues_executed(&self) -> usize {
        self.plagues_sent
    }
}

// --- Ch 12 & 13:19: Passover Typestate & Joseph's Bones Cross-Bible Contract ---

#[derive(Debug, PartialEq, Eq)]
pub struct SpotlessLamb {
    pub male_of_first_year: bool,
    pub without_blemish: bool,
}

#[derive(Debug)]
pub struct PassoverBlood {
    _sealed: (),
}

impl SpotlessLamb {
    pub const fn select_unblemished() -> Self {
        Self {
            male_of_first_year: true,
            without_blemish: true,
        }
    }
    /// Exodus 12:6 - Linear move: a spotless lamb is slain once to yield blood.
    pub fn slaughter_at_twilight(self) -> PassoverBlood {
        assert!(self.male_of_first_year && self.without_blemish);
        PassoverBlood { _sealed: () }
    }
}

#[derive(Debug)]
pub struct Unmarked;
#[derive(Debug)]
pub struct BloodApplied;

#[derive(Debug, PartialEq, Eq)]
pub struct SparedFromDestroyer {
    pub household: &'static str,
    pub reference: &'static str,
}

/// Exodus 12:7-13 - Typestate doorpost enforcing blood on lintel and side posts.
///
/// An [`Unmarked`] doorpost cannot call `pass_over_in_safety`:
///
/// ```compile_fail
/// use bible_torah::exodus::{Doorpost, Unmarked};
///
/// let unmarked: Doorpost<Unmarked> = Doorpost::new("Pharaoh's House");
/// let _spared = unmarked.pass_over_in_safety();
/// ```
#[derive(Debug)]
pub struct Doorpost<State> {
    pub household: &'static str,
    _state: PhantomData<State>,
}

impl Doorpost<Unmarked> {
    pub const fn new(household: &'static str) -> Self {
        Self {
            household,
            _state: PhantomData,
        }
    }
    pub fn apply_blood(self, _blood: PassoverBlood) -> Doorpost<BloodApplied> {
        Doorpost {
            household: self.household,
            _state: PhantomData,
        }
    }
}

impl Doorpost<BloodApplied> {
    pub fn pass_over_in_safety(self) -> SparedFromDestroyer {
        SparedFromDestroyer {
            household: self.household,
            reference: "Exodus 12:13",
        }
    }
}

#[derive(Debug)]
pub struct CarriedBones {
    promise: Prophecy<JosephBonesPromise>,
    pub carried_by: &'static str,
    pub reference: &'static str,
}

impl CarriedBones {
    pub fn into_promise(self) -> Prophecy<JosephBonesPromise> {
        self.promise
    }
}

pub fn carry_josephs_bones(promise: Prophecy<JosephBonesPromise>) -> CarriedBones {
    CarriedBones {
        promise,
        carried_by: "Moses",
        reference: "Exodus 13:19",
    }
}

// --- Ch 14 & 16: Red Sea `slice::split_at_mut` & `'day`-Scoped Manna ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeaCell {
    DeepWater,
    WallOfWater,
    DryGround,
}

#[derive(Debug)]
pub struct PartedRedSea<'sea> {
    pub left_wall: &'sea mut [SeaCell],
    pub dry_path: &'sea mut [SeaCell],
    pub right_wall: &'sea mut [SeaCell],
}

impl PartedRedSea<'_> {
    pub fn is_safe_crossing(&self) -> bool {
        self.left_wall.iter().all(|&c| c == SeaCell::WallOfWater)
            && self.dry_path.iter().all(|&c| c == SeaCell::DryGround)
            && self.right_wall.iter().all(|&c| c == SeaCell::WallOfWater)
    }
}

/// Exodus 14:21-22 - Exclusive mutable split holding walls of water around dry ground.
pub fn part_red_sea(
    sea: &mut [SeaCell],
    path_start: usize,
    path_len: usize,
) -> Option<PartedRedSea<'_>> {
    let path_end = path_start.checked_add(path_len)?;
    if path_start == 0 || path_len == 0 || path_end >= sea.len() {
        return None;
    }
    let (left_wall, rest) = sea.split_at_mut(path_start);
    let (dry_path, right_wall) = rest.split_at_mut(path_len);
    left_wall.fill(SeaCell::WallOfWater);
    dry_path.fill(SeaCell::DryGround);
    right_wall.fill(SeaCell::WallOfWater);
    Some(PartedRedSea {
        left_wall,
        dry_path,
        right_wall,
    })
}

pub fn close_waters_over_chariots(sea: &mut [SeaCell]) {
    sea.fill(SeaCell::DeepWater);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MannaError {
    BredWormsAndStank,
    NoneOnSabbath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreservedSabbathPortion {
    pub omers: u8,
    pub reference: &'static str,
}

/// Exodus 16 - Governs the `'day` lifetime of gathered [`Manna`].
///
/// [`Manna`] cannot outlive its [`WildernessDay`] scope:
///
/// ```compile_fail
/// use bible_torah::exodus::WildernessDay;
///
/// let hoarded = {
///     let day_one = WildernessDay::new(1);
///     day_one.gather_manna(1)
/// };
/// let _ = hoarded;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildernessDay {
    pub day_of_week: u8,
}

impl WildernessDay {
    pub const fn new(day_of_week: u8) -> Self {
        Self { day_of_week }
    }
    pub fn gather_manna(&self, omers: u8) -> Result<Manna<'_>, MannaError> {
        if self.day_of_week == 7 {
            Err(MannaError::NoneOnSabbath)
        } else {
            Ok(Manna {
                omers,
                gathered_on: self,
            })
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Manna<'day> {
    pub omers: u8,
    gathered_on: &'day WildernessDay,
}

impl Manna<'_> {
    /// Exodus 16:20-24 - Overnight hoarding spoils except Day 6's double Sabbath portion.
    pub fn keep_overnight(self) -> Result<PreservedSabbathPortion, MannaError> {
        if self.gathered_on.day_of_week == 6 && self.omers == 2 {
            Ok(PreservedSabbathPortion {
                omers: self.omers,
                reference: "Exodus 16:23-24",
            })
        } else {
            Err(MannaError::BredWormsAndStank)
        }
    }
}

// --- Ch 19-40: Sinai Tablets, Golden Calf Renewal, & Tabernacle Glory ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabletEdition {
    First,
    RenewedSecond,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StoneTablets {
    pub edition: TabletEdition,
    pub commandments: &'static [&'static str; 10],
    pub written_by_finger_of_god: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BrokenTablets {
    pub cause: &'static str,
    pub reference: &'static str,
}

impl StoneTablets {
    pub const fn received_on_sinai() -> Self {
        Self {
            edition: TabletEdition::First,
            commandments: &TEN_COMMANDMENTS,
            written_by_finger_of_god: true,
        }
    }
    pub fn shatter_at_golden_calf(self) -> BrokenTablets {
        BrokenTablets {
            cause: "Golden Calf idolatry",
            reference: "Exodus 32:19",
        }
    }
    pub fn renew_after_intercession(_broken: BrokenTablets) -> Self {
        Self {
            edition: TabletEdition::RenewedSecond,
            commandments: &TEN_COMMANDMENTS,
            written_by_finger_of_god: true,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArkOfCovenant {
    pub overlaid_with_pure_gold: bool,
    pub testimony: StoneTablets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MercySeat {
    pub pure_gold: bool,
    pub cherubim_count: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Veil {
    pub separates_most_holy: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Tabernacle {
    pub ark: ArkOfCovenant,
    pub mercy_seat: MercySeat,
    pub veil: Veil,
    pub shekinah_glory_filled: bool,
}

impl Tabernacle {
    pub fn erect_and_fill(tablets: StoneTablets) -> Self {
        Self {
            ark: ArkOfCovenant {
                overlaid_with_pure_gold: true,
                testimony: tablets,
            },
            mercy_seat: MercySeat {
                pure_gold: true,
                cherubim_count: 2,
            },
            veil: Veil {
                separates_most_holy: true,
            },
            shekinah_glory_filled: true,
        }
    }
    pub const fn moses_can_enter_during_cloud(&self) -> bool {
        !self.shekinah_glory_filled
    }
}

pub fn execute() -> BookWitness {
    let early_ok = HebrewMidwife::SHIPHRAH.defy_pharaoh_and_save()
        && HebrewMidwife::PUAH.defy_pharaoh_and_save()
        && ArkOfBulrushes::launch_on_nile("Moses").draw_from_water() == Some("Moses");

    let bush = BurningBush::on_horeb();
    let horeb_ok = core::ptr::eq(bush.reveal_essence(), &DIVINE_ESSENCE)
        && bush.aflame
        && !bush.consumed
        && StaffForm::ShepherdRod.cast_on_ground().take_by_tail() == StaffForm::ShepherdRod
        && HandSign::Healthy.put_in_bosom().put_in_bosom() == HandSign::RestoredLikeFlesh;

    let mut judgment = EgyptJudgment::new();
    let mut last_plague = None;
    while let Some(plague) = judgment.strike_next() {
        last_plague = Some(plague);
    }
    let plagues_ok = judgment.plagues_executed() == 10
        && judgment.pharaoh_hardened_heart_count == 9
        && judgment.israel_released
        && last_plague == Some(Plague::DeathOfFirstborn);

    let blood = SpotlessLamb::select_unblemished().slaughter_at_twilight();
    let spared = Doorpost::new("Goshen")
        .apply_blood(blood)
        .pass_over_in_safety();

    let oath = Prophecy::<JosephBonesPromise>::issue("Genesis 50:25", "Carry up my bones");
    let carried = carry_josephs_bones(oath);
    let carried_ok = carried.carried_by == "Moses" && carried.reference == "Exodus 13:19";
    let returned = carried.into_promise();

    let mut sea = [SeaCell::DeepWater; 9];
    let crossing_ok = part_red_sea(&mut sea, 3, 3).is_some_and(|p| p.is_safe_crossing());
    close_waters_over_chariots(&mut sea);

    let (day_one, day_six) = (WildernessDay::new(1), WildernessDay::new(6));
    let manna_ok = day_one.gather_manna(1).and_then(Manna::keep_overnight)
        == Err(MannaError::BredWormsAndStank)
        && day_six
            .gather_manna(2)
            .and_then(Manna::keep_overnight)
            .is_ok_and(|p| p.omers == 2)
        && WildernessDay::new(7).gather_manna(1) == Err(MannaError::NoneOnSabbath);

    let broken = StoneTablets::received_on_sinai().shatter_at_golden_calf();
    let tab = Tabernacle::erect_and_fill(StoneTablets::renew_after_intercession(broken));
    let tab_ok = tab.ark.testimony.edition == TabletEdition::RenewedSecond
        && tab.ark.testimony.commandments[0] == TEN_COMMANDMENTS[0]
        && tab.mercy_seat.cherubim_count == 2
        && tab.veil.separates_most_holy
        && tab.shekinah_glory_filled
        && !tab.moses_can_enter_during_cloud();

    let passed = early_ok
        && horeb_ok
        && plagues_ok
        && spared.reference == "Exodus 12:13"
        && carried_ok
        && returned.issued_at == "Genesis 50:25"
        && crossing_ok
        && sea.iter().all(|&c| c == SeaCell::DeepWater)
        && manna_ok
        && tab_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn exodus_witness_and_plagues_verify() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        let mut judgment = EgyptJudgment::new();
        for expected in Plague::ALL {
            amen!(judgment.strike_next(), Some(expected));
        }
        amen!(judgment.strike_next(), None);
        amen!(TEN_COMMANDMENTS[9], "Thou shalt not covet");
    }

    #[test]
    fn red_sea_bounds_and_manna_edge_cases() {
        let mut sea = [SeaCell::DeepWater; 6];
        amen!(part_red_sea(&mut sea, 0, 2).is_none());
        amen!(part_red_sea(&mut sea, 2, 0).is_none());
        amen!(part_red_sea(&mut sea, 2, 4).is_none());
        let parted = part_red_sea(&mut sea, 2, 2).expect("valid partition");
        amen!(parted.dry_path.len(), 2);
        amen!(parted.is_safe_crossing());

        let friday = WildernessDay::new(6);
        amen!(
            friday.gather_manna(1).expect("day 6").keep_overnight(),
            Err(MannaError::BredWormsAndStank)
        );
        amen!(
            friday
                .gather_manna(2)
                .expect("double")
                .keep_overnight()
                .expect("sabbath")
                .omers,
            2
        );
    }
}
