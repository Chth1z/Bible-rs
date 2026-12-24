//! # Book 71: Baruch (6 Chapters, Including the Letter of Jeremiah)
//!
//! - **Ch. 1:1–3:8**: Scribe Baruch reading the exilic scroll in Babylon by the river Sud;
//!   penitential confession moving ownership of [`Sin`] to God, attributing righteousness to the
//!   LORD and confusion of face to the exiles.
//! - **Ch. 3:9–4:4**: Praise of Wisdom — unfound by princes, merchants of Teman, or ancient
//!   giants, but given by God to Jacob as the Book of the Commandments that endures forever.
//! - **Ch. 4:5–5:9**: Mother Zion comforting her exiled children ("Arise, O Jerusalem, stand upon
//!   the height"), trading garments of sorrow for the robe of righteousness along leveled paths.
//! - **Ch. 6 (Letter of Jeremiah)**: [`IdolMockery`] proving that wooden idols overlaid with gold
//!   and silver cannot speak, walk, rise, ward off fire or dust, or save anyone — they are not gods.

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use bible_core::{BookWitness, Sin};

pub const BOOK_ID: u8 = 71;
pub const NAME: &str = "Baruch";
pub const CHAPTERS: u16 = 6;
pub const PATTERN: &str = "Exilic confession typestate & Sin ownership move / Wisdom-as-Torah lookup / Mother Zion garment typestate / Ch 6 IdolMockery";

// --- Chapters 1:1–3:8: Scribe Baruch Reading Exilic Confession in Babylon ---

/// Baruch 1:15 / 2:6 — Core polarity of the exilic confession.
pub const CONFESSION_AXIOM: &str =
    "To the Lord our God belongs righteousness, but to us confusion of face";

/// Typestate markers for Baruch's scroll read by the river Sud in Babylon (Ch. 1).
#[derive(Debug)]
pub struct UnreadInBabylon;
#[derive(Debug)]
pub struct WeptAndFasted;

#[derive(Debug)]
pub struct ExileScroll<State> {
    pub scribe: &'static str,
    pub location: &'static str,
    pub fifth_year_after_burning: bool,
    _state: PhantomData<State>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoralAttribution {
    RighteousnessToGod,
    ConfusionOfFaceToExiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenitentialConfession {
    pub sins_confessed: usize,
    pub god_attribution: MoralAttribution,
    pub exile_attribution: MoralAttribution,
    pub new_heart_promised: bool,
    pub reference: &'static str,
}

impl ExileScroll<UnreadInBabylon> {
    pub const fn inscribed_by_baruch() -> Self {
        Self {
            scribe: "Baruch son of Neriah",
            location: "Babylon by the river Sud",
            fifth_year_after_burning: true,
            _state: PhantomData,
        }
    }

    /// Baruch 1:3–5 — Reading the words before Jeconiah and all the people brings weeping and fasting.
    pub const fn read_before_exiles(self) -> ExileScroll<WeptAndFasted> {
        ExileScroll {
            scribe: self.scribe,
            location: self.location,
            fifth_year_after_burning: self.fifth_year_after_burning,
            _state: PhantomData,
        }
    }
}

impl ExileScroll<WeptAndFasted> {
    /// Baruch 1:15–3:8 — Genuine confession surrenders ownership of `Vec<Sin>` and pleads solely on God's mercy.
    pub fn confess_exilic_sins(
        self,
        sins: Vec<Sin>,
    ) -> Result<PenitentialConfession, &'static str> {
        if sins.is_empty() {
            return Err("Baruch 2:12 - Confession requires owning actual transgression");
        }
        let sins_confessed = sins.len();
        drop(sins);
        Ok(PenitentialConfession {
            sins_confessed,
            god_attribution: MoralAttribution::RighteousnessToGod,
            exile_attribution: MoralAttribution::ConfusionOfFaceToExiles,
            new_heart_promised: true,
            reference: "Baruch 2:31; 3:1-8",
        })
    }
}

// --- Chapters 3:9–4:4: Praise of Wisdom Identified with the Book of the Commandments ---

/// Baruch 4:1 — Explicit identification of cosmic Wisdom with God's Torah.
pub const WISDOM_IS_TORAH: &str =
    "She is the book of the commandments of God, and the law that endures for ever";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WisdomSeeker {
    PrincesOfNations,
    MerchantsOfMerranAndTeman,
    AncientGiants,
    JacobHisServant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WisdomEluded {
    VanishedToHades,
    UnboughtBySilver,
    PerishedForLackOfPrudence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookOfCommandments {
    pub recipient: &'static str,
    pub endures_forever: bool,
    pub gives_life: bool,
}

/// Baruch 3:16–4:4 — Neither rulers, merchants, nor giants found Wisdom; God gave her to Jacob.
pub const fn seek_wisdom(seeker: WisdomSeeker) -> Result<BookOfCommandments, WisdomEluded> {
    match seeker {
        WisdomSeeker::PrincesOfNations => Err(WisdomEluded::VanishedToHades),
        WisdomSeeker::MerchantsOfMerranAndTeman => Err(WisdomEluded::UnboughtBySilver),
        WisdomSeeker::AncientGiants => Err(WisdomEluded::PerishedForLackOfPrudence),
        WisdomSeeker::JacobHisServant => Ok(BookOfCommandments {
            recipient: "Jacob His servant and Israel whom He loved",
            endures_forever: true,
            gives_life: true,
        }),
    }
}

// --- Chapters 4:5–5:9: Jerusalem Comforting Her Exiled Children ---

/// Baruch 5:5 — Divine summons to restored Jerusalem.
pub const ARISE_O_JERUSALEM: &str = "Arise, O Jerusalem, stand upon the height";

#[derive(Debug)]
pub struct SorrowAndAffliction;
#[derive(Debug)]
pub struct RobeOfRighteousness;

#[derive(Debug)]
pub struct MotherZion<Garment> {
    pub city: &'static str,
    pub new_name: &'static str,
    _garment: PhantomData<Garment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighwayTerrain {
    pub high_mountains_made_low: bool,
    pub everlasting_valleys_filled: bool,
}

impl HighwayTerrain {
    /// Baruch 5:7 — God orders every high mountain made low and every valley filled to level ground.
    pub const fn leveled_by_god() -> Self {
        Self {
            high_mountains_made_low: true,
            everlasting_valleys_filled: true,
        }
    }

    pub const fn is_safe_for_israel(&self) -> bool {
        self.high_mountains_made_low && self.everlasting_valleys_filled
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatheredChildren {
    pub city_name: &'static str,
    pub returned_from_west: u32,
    pub returned_from_east: u32,
    pub terrain: HighwayTerrain,
    pub summons: &'static str,
}

impl GatheredChildren {
    pub const fn total_returned(&self) -> u32 {
        self.returned_from_west + self.returned_from_east
    }
}

impl MotherZion<SorrowAndAffliction> {
    pub const fn weeping_in_sackcloth() -> Self {
        Self {
            city: "Jerusalem",
            new_name: "Widow and Desolate",
            _garment: PhantomData,
        }
    }

    /// Baruch 5:1–4 — Put off the garment of sorrow and put on the robe of righteousness and glory.
    pub const fn put_on_robe_of_righteousness(self) -> MotherZion<RobeOfRighteousness> {
        MotherZion {
            city: self.city,
            new_name: "Righteous Peace, Godly Glory",
            _garment: PhantomData,
        }
    }
}

impl MotherZion<RobeOfRighteousness> {
    /// Baruch 5:5–9 — Stand upon the height and watch exiled children return from west and east.
    pub const fn stand_upon_the_height(self, from_west: u32, from_east: u32) -> GatheredChildren {
        GatheredChildren {
            city_name: self.new_name,
            returned_from_west: from_west,
            returned_from_east: from_east,
            terrain: HighwayTerrain::leveled_by_god(),
            summons: ARISE_O_JERUSALEM,
        }
    }
}

// --- Chapter 6 (Letter of Jeremiah): Mocking Lifeless Wooden Idols (`IdolMockery`) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMetal {
    Gold,
    Silver,
    GildedBronze,
}

/// Wooden Babylonian idol overlaid with gold or silver (Baruch 6:4, 8, 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WoodenIdol {
    pub title: &'static str,
    pub overlay: OverlayMetal,
    pub carried_on_shoulders: bool,
}

impl WoodenIdol {
    pub const fn carved_in_babylon(title: &'static str, overlay: OverlayMetal) -> Self {
        Self {
            title,
            overlay,
            carried_on_shoulders: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAGodError {
    pub idol_title: &'static str,
    pub reason: &'static str,
}

/// Baruch 6 (Letter of Jeremiah) — Systematic audit proving lifeless wooden idols cannot speak,
/// walk, rise when fallen, clear dust, escape fire or thieves, or save anyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdolMockery {
    pub idol_title: &'static str,
    pub can_speak: bool,
    pub can_walk: bool,
    pub can_rise_when_fallen: bool,
    pub can_wipe_dust_or_rust: bool,
    pub can_escape_fire_or_thieves: bool,
    pub can_save_worshipper: bool,
}

impl IdolMockery {
    /// Inspects any [`WoodenIdol`], proving all six divine capacities are permanently `false`.
    pub const fn audit(idol: &WoodenIdol) -> Self {
        Self {
            idol_title: idol.title,
            can_speak: false,
            can_walk: false,
            can_rise_when_fallen: false,
            can_wipe_dust_or_rust: false,
            can_escape_fire_or_thieves: false,
            can_save_worshipper: false,
        }
    }

    /// Baruch 6:16, 23, 29, 65 — Refrain repeated throughout the Letter of Jeremiah.
    pub const fn is_god(&self) -> bool {
        self.can_speak
            || self.can_walk
            || self.can_rise_when_fallen
            || self.can_wipe_dust_or_rust
            || self.can_escape_fire_or_thieves
            || self.can_save_worshipper
    }

    pub const fn should_be_feared(&self) -> bool {
        self.is_god()
    }

    pub const fn verify_deity_claim(&self) -> Result<(), NotAGodError> {
        if self.is_god() {
            Ok(())
        } else {
            Err(NotAGodError {
                idol_title: self.idol_title,
                reason: "Baruch 6:65 - Know therefore that they are not gods; do not fear them",
            })
        }
    }
}

pub fn execute() -> BookWitness {
    let sins = vec![
        Sin::new("Baruch 1:17", "Sinned before the Lord and disobeyed Him"),
        Sin::new("Baruch 2:10", "Did not heed the voice of the Lord our God"),
    ];
    let ch1_3_ok = ExileScroll::inscribed_by_baruch()
        .read_before_exiles()
        .confess_exilic_sins(sins)
        .is_ok_and(|c| {
            c.sins_confessed == 2
                && c.god_attribution == MoralAttribution::RighteousnessToGod
                && c.exile_attribution == MoralAttribution::ConfusionOfFaceToExiles
                && c.new_heart_promised
        })
        && CONFESSION_AXIOM.contains("righteousness");

    let ch3_4_ok = seek_wisdom(WisdomSeeker::PrincesOfNations)
        == Err(WisdomEluded::VanishedToHades)
        && seek_wisdom(WisdomSeeker::MerchantsOfMerranAndTeman)
            == Err(WisdomEluded::UnboughtBySilver)
        && seek_wisdom(WisdomSeeker::AncientGiants) == Err(WisdomEluded::PerishedForLackOfPrudence)
        && seek_wisdom(WisdomSeeker::JacobHisServant)
            .is_ok_and(|book| book.endures_forever && book.gives_life)
        && WISDOM_IS_TORAH.contains("commandments of God");

    let gathered = MotherZion::weeping_in_sackcloth()
        .put_on_robe_of_righteousness()
        .stand_upon_the_height(144, 216);
    let ch4_5_ok = gathered.total_returned() == 360
        && gathered.terrain.is_safe_for_israel()
        && gathered.city_name == "Righteous Peace, Godly Glory"
        && gathered.summons == ARISE_O_JERUSALEM;

    let gold_idol = WoodenIdol::carved_in_babylon("Bel of Babylon", OverlayMetal::Gold);
    let audit = IdolMockery::audit(&gold_idol);
    let ch6_ok = gold_idol.carried_on_shoulders
        && gold_idol.overlay == OverlayMetal::Gold
        && !audit.can_speak
        && !audit.can_walk
        && !audit.can_save_worshipper
        && !audit.is_god()
        && !audit.should_be_feared()
        && audit.verify_deity_claim().is_err();

    let passed = ch1_3_ok && ch3_4_ok && ch4_5_ok && ch6_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn baruch_witness_and_exilic_confession() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, 71);
        amen!(witness.name, "Baruch");
        amen!(witness.chapters_modeled, 6);

        amen!(
            ExileScroll::inscribed_by_baruch()
                .read_before_exiles()
                .confess_exilic_sins(Vec::new())
                .is_err()
        );

        let conf = ExileScroll::inscribed_by_baruch()
            .read_before_exiles()
            .confess_exilic_sins(vec![Sin::new("Baruch 1:19", "Rebellious toward the Lord")])
            .expect("genuine confession");
        amen!(conf.sins_confessed, 1);
        amen!(conf.god_attribution, MoralAttribution::RighteousnessToGod);
    }

    #[test]
    fn wisdom_zion_comfort_and_idol_mockery() {
        let torah = seek_wisdom(WisdomSeeker::JacobHisServant).expect("given to Jacob");
        amen!(torah.endures_forever);
        amen!(torah.gives_life);
        amen!(
            seek_wisdom(WisdomSeeker::AncientGiants),
            Err(WisdomEluded::PerishedForLackOfPrudence)
        );

        let returned = MotherZion::weeping_in_sackcloth()
            .put_on_robe_of_righteousness()
            .stand_upon_the_height(50, 75);
        amen!(returned.total_returned(), 125);
        amen!(returned.terrain.high_mountains_made_low);
        amen!(returned.terrain.everlasting_valleys_filled);
        amen!(returned.summons.contains("stand upon the height"));

        for (title, metal) in [
            ("Gilded Pole", OverlayMetal::Gold),
            ("Silver Shrine", OverlayMetal::Silver),
            ("Bronze Scarecrow", OverlayMetal::GildedBronze),
        ] {
            let idol = WoodenIdol::carved_in_babylon(title, metal);
            let mockery = IdolMockery::audit(&idol);
            amen!(!mockery.can_speak && !mockery.can_walk && !mockery.can_rise_when_fallen);
            amen!(!mockery.can_wipe_dust_or_rust && !mockery.can_escape_fire_or_thieves);
            amen!(!mockery.can_save_worshipper && !mockery.is_god() && !mockery.should_be_feared());
            amen!(
                mockery
                    .verify_deity_claim()
                    .expect_err("never a god")
                    .idol_title,
                title
            );
        }
    }
}
