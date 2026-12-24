//! # Book 77: Psalm 151 (1 Chapter, 7 Verses)
//!
//! David's autobiographical Septuagint and Dead Sea Scroll (`11QPs^a` / `11Q5`) psalm
//! standing outside the 150-psalm Masoretic count (`PSALM_NUMBER == 151`):
//! - **vv. 1–3**: Smallest among his brothers, tending Jesse's sheep, crafting flute,
//!   lyre, and harp with his own hands while the Lord Himself hears directly.
//! - **vv. 4–5**: Samuel's anointing from the flock; custom [`Ord`] reversing outward
//!   height and handsomeness so the youngest shepherd outranks all seven older brothers.
//! - **vv. 6–7**: Single combat with Goliath — idol curses fail, David moves Goliath's
//!   own non-`Copy` [`GoliathSword`] out of his hand to behead him, and consumes
//!   [`ReproachOfIsrael`] from the people of Israel.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::marker::PhantomData;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 77;
pub const NAME: &str = "Psalm 151";
pub const CHAPTERS: u16 = 1;
pub const PSALM_NUMBER: u16 = 151;
pub const CANONICAL_PSALTER_COUNT: u16 = 150;
pub const VERSE_COUNT: u8 = 7;
pub const PATTERN: &str = "Supernumerary Psalm 151 / Shepherd-to-Anointed typestate / Election Ord reversal / Goliath own-sword ownership move";

pub const SUPERSCRIPTION: &str = "This psalm is ascribed to David as his own composition, outside the number, after he fought Goliath in single combat";

/// Verifies that Psalm 151 stands immediately outside the 150-psalm collection.
pub const fn is_outside_the_150(psalm_number: u16) -> bool {
    psalm_number > CANONICAL_PSALTER_COUNT
}

// --- Textual Witnesses (Septuagint & Qumran 11Q5) & 7-Verse Structure ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManuscriptTradition {
    SeptuagintUnified,
    DeadSeaScroll11Q5,
}

impl ManuscriptTradition {
    /// Septuagint transmits 1 unified psalm (7 vv.); Qumran 11Q5 splits 151A (vv. 1-5) & 151B (vv. 6-7).
    pub const fn psalm_divisions(self) -> u8 {
        match self {
            Self::SeptuagintUnified => 1,
            Self::DeadSeaScroll11Q5 => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PsalmVerseTheme {
    SmallestBrother,
    CraftedInstruments,
    LordHimselfHears,
    AnointedFromFlock,
    TallBrothersPassedOver,
    PhilistineIdolCurse,
    OwnSwordRemovesReproach,
}

impl PsalmVerseTheme {
    pub const ALL: [Self; 7] = [
        Self::SmallestBrother,
        Self::CraftedInstruments,
        Self::LordHimselfHears,
        Self::AnointedFromFlock,
        Self::TallBrothersPassedOver,
        Self::PhilistineIdolCurse,
        Self::OwnSwordRemovesReproach,
    ];

    pub const fn is_shepherd_half(self) -> bool {
        !matches!(
            self,
            Self::PhilistineIdolCurse | Self::OwnSwordRemovesReproach
        )
    }
}

// --- vv. 1-5: Shepherd Musician, Sons of Jesse, & Custom Ord Reversing Stature ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShepherdInstrument {
    Flute,
    Lyre,
    Harp,
}

/// A son of Jesse ordered by divine pleasure above height or handsomeness (Psalm 151:4-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SonOfJesse {
    pub name: &'static str,
    pub birth_rank: u8,
    pub height_score: u8,
    pub handsomeness_score: u8,
    pleased_the_lord: bool,
}

impl SonOfJesse {
    const fn record(
        name: &'static str,
        birth_rank: u8,
        height_score: u8,
        handsomeness_score: u8,
        pleased_the_lord: bool,
    ) -> Self {
        Self {
            name,
            birth_rank,
            height_score,
            handsomeness_score,
            pleased_the_lord,
        }
    }

    pub const fn house_of_jesse() -> [Self; 8] {
        [
            Self::record("Eliab", 1, 98, 96, false),
            Self::record("Abinadab", 2, 93, 92, false),
            Self::record("Shammah", 3, 90, 89, false),
            Self::record("Nethanel", 4, 88, 86, false),
            Self::record("Raddai", 5, 86, 84, false),
            Self::record("Ozem", 6, 84, 82, false),
            Self::record("Seventh Son", 7, 82, 80, false),
            Self::record("David", 8, 65, 75, true),
        ]
    }

    pub const fn pleased_the_lord(&self) -> bool {
        self.pleased_the_lord
    }

    pub const fn is_taller_and_handsomer_than(&self, other: &Self) -> bool {
        self.height_score > other.height_score && self.handsomeness_score > other.handsomeness_score
    }
}

impl Ord for SonOfJesse {
    fn cmp(&self, other: &Self) -> Ordering {
        self.pleased_the_lord
            .cmp(&other.pleased_the_lord)
            .then_with(|| self.birth_rank.cmp(&other.birth_rank))
            .then_with(|| self.height_score.cmp(&other.height_score))
            .then_with(|| self.handsomeness_score.cmp(&other.handsomeness_score))
            .then_with(|| self.name.cmp(other.name))
    }
}

impl PartialOrd for SonOfJesse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProphetMessenger {
    pub name: &'static str,
    pub carries_anointing_oil: bool,
}

#[derive(Debug)]
pub struct InPasture;
#[derive(Debug)]
pub struct AnointedByOil;

/// Typestate of David from pasture shepherd (`InPasture`) to anointed champion (`AnointedByOil`).
#[derive(Debug)]
pub struct ShepherdDavid<State> {
    pub name: &'static str,
    pub birth_rank: u8,
    pub heard_directly_by_lord: bool,
    instruments: Vec<ShepherdInstrument>,
    anointed_by: Option<&'static str>,
    _state: PhantomData<State>,
}

impl ShepherdDavid<InPasture> {
    /// Psalm 151:1-3 — Smallest brother tending sheep; no human herald, yet the Lord Himself hears.
    pub fn youngest_of_jesse() -> Self {
        Self {
            name: "David",
            birth_rank: 8,
            heard_directly_by_lord: true,
            instruments: Vec::new(),
            anointed_by: None,
            _state: PhantomData,
        }
    }

    pub fn craft_instrument(&mut self, kind: ShepherdInstrument) {
        self.instruments.push(kind);
    }

    pub fn instrument_count(&self) -> usize {
        self.instruments.len()
    }

    /// Psalm 151:4 — Samuel takes David from his father's sheep and anoints him with oil.
    pub fn receive_anointing(
        self,
        messenger: ProphetMessenger,
    ) -> Result<ShepherdDavid<AnointedByOil>, &'static str> {
        if !messenger.carries_anointing_oil {
            return Err("Psalm 151:4 - Messenger must carry the Lord's anointing oil");
        }
        Ok(ShepherdDavid {
            name: self.name,
            birth_rank: self.birth_rank,
            heard_directly_by_lord: self.heard_directly_by_lord,
            instruments: self.instruments,
            anointed_by: Some(messenger.name),
            _state: PhantomData,
        })
    }
}

// --- vv. 6-7: Goliath's Idol Curse, Own-Sword Ownership Move, & Reproach Removed ---

/// Non-`Copy`, non-`Clone` sword belonging to Goliath; moved into David's hand in v. 7.
#[derive(Debug, PartialEq, Eq)]
pub struct GoliathSword {
    pub original_owner: &'static str,
    pub drawn_from_own_sheath: bool,
}

/// Non-`Copy`, non-`Clone` national reproach consumed and abolished in Psalm 151:7.
#[derive(Debug, PartialEq, Eq)]
pub struct ReproachOfIsrael {
    pub taunter: &'static str,
    pub defiance_phrase: &'static str,
}

#[derive(Debug)]
pub struct PhilistineGiant {
    pub name: &'static str,
    sword: Option<GoliathSword>,
    pub cursed_by_idols: bool,
    pub defeated: bool,
}

impl PhilistineGiant {
    pub fn goliath_of_gath() -> Self {
        Self {
            name: "Goliath",
            sword: Some(GoliathSword {
                original_owner: "Goliath",
                drawn_from_own_sheath: true,
            }),
            cursed_by_idols: true,
            defeated: false,
        }
    }

    pub const fn has_sword(&self) -> bool {
        self.sword.is_some()
    }

    /// Psalm 151:6 — Idol curses are powerless against the Lord's anointed.
    pub const fn idol_curse_prevails(&self) -> bool {
        false
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct IsraelVindicated {
    pub victor: &'static str,
    pub anointed_by: &'static str,
    pub trophy_sword: GoliathSword,
    pub goliath_beheaded: bool,
    pub reproach_removed: bool,
}

impl ShepherdDavid<AnointedByOil> {
    pub fn instrument_count(&self) -> usize {
        self.instruments.len()
    }

    /// Psalm 151:6-7 — Draws Goliath's own [`GoliathSword`] by ownership transfer,
    /// beheads him, and removes [`ReproachOfIsrael`] from the people of Israel.
    pub fn slay_with_own_sword(
        self,
        goliath: &mut PhilistineGiant,
        reproach: ReproachOfIsrael,
    ) -> Result<IsraelVindicated, &'static str> {
        if goliath.idol_curse_prevails() {
            return Err("Idol curses cannot prevail over the Lord's anointed");
        }
        let own_sword = goliath
            .sword
            .take()
            .ok_or("Psalm 151:7 - Goliath's sword was already drawn")?;
        goliath.defeated = true;
        let _ = reproach;
        Ok(IsraelVindicated {
            victor: self.name,
            anointed_by: self.anointed_by.unwrap_or("Samuel"),
            trophy_sword: own_sword,
            goliath_beheaded: true,
            reproach_removed: true,
        })
    }
}

pub fn execute() -> BookWitness {
    let number_ok = is_outside_the_150(PSALM_NUMBER)
        && PSALM_NUMBER == 151
        && ManuscriptTradition::SeptuagintUnified.psalm_divisions() == 1
        && ManuscriptTradition::DeadSeaScroll11Q5.psalm_divisions() == 2
        && PsalmVerseTheme::ALL.len() == usize::from(VERSE_COUNT);

    let sons = SonOfJesse::house_of_jesse();
    let david_son = sons[7];
    let brothers_ok = sons.iter().copied().max() == Some(david_son)
        && david_son.name == "David"
        && david_son.pleased_the_lord()
        && sons[..7]
            .iter()
            .all(|b| b.is_taller_and_handsomer_than(&david_son) && !b.pleased_the_lord());

    let mut shepherd = ShepherdDavid::youngest_of_jesse();
    shepherd.craft_instrument(ShepherdInstrument::Flute);
    shepherd.craft_instrument(ShepherdInstrument::Lyre);
    shepherd.craft_instrument(ShepherdInstrument::Harp);
    let music_ok = shepherd.instrument_count() == 3 && shepherd.heard_directly_by_lord;

    let mut goliath = PhilistineGiant::goliath_of_gath();
    let reproach = ReproachOfIsrael {
        taunter: "Goliath",
        defiance_phrase: "Defying the armies of the living God",
    };
    let combat_ok = shepherd
        .receive_anointing(ProphetMessenger {
            name: "Samuel",
            carries_anointing_oil: true,
        })
        .is_ok_and(|champion| {
            champion.instrument_count() == 3
                && champion
                    .slay_with_own_sword(&mut goliath, reproach)
                    .is_ok_and(|v| {
                        !goliath.has_sword()
                            && goliath.defeated
                            && goliath.cursed_by_idols
                            && v.victor == "David"
                            && v.anointed_by == "Samuel"
                            && v.trophy_sword.original_owner == "Goliath"
                            && v.trophy_sword.drawn_from_own_sheath
                            && v.goliath_beheaded
                            && v.reproach_removed
                    })
        });

    BookWitness::verified(
        BOOK_ID,
        NAME,
        CHAPTERS,
        PATTERN,
        number_ok && brothers_ok && music_ok && combat_ok,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn psalm_151_witness_and_own_sword_victory() {
        const {
            assert!(PSALM_NUMBER == 151);
            assert!(is_outside_the_150(PSALM_NUMBER));
            assert!(!is_outside_the_150(CANONICAL_PSALTER_COUNT));
        }
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.name, NAME);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(SUPERSCRIPTION.contains("Goliath"));

        let mut david = ShepherdDavid::youngest_of_jesse();
        david.craft_instrument(ShepherdInstrument::Lyre);
        david.craft_instrument(ShepherdInstrument::Harp);
        let anointed = david
            .receive_anointing(ProphetMessenger {
                name: "Samuel",
                carries_anointing_oil: true,
            })
            .expect("Samuel carries anointing oil");

        let mut goliath = PhilistineGiant::goliath_of_gath();
        amen!(goliath.has_sword());
        amen!(!goliath.idol_curse_prevails());
        let victory = anointed
            .slay_with_own_sword(
                &mut goliath,
                ReproachOfIsrael {
                    taunter: "Goliath",
                    defiance_phrase: "Idolatrous boast",
                },
            )
            .expect("Goliath defeated with his own sword");
        amen!(!goliath.has_sword());
        amen!(goliath.defeated);
        amen!(victory.trophy_sword.original_owner, "Goliath");
        amen!(victory.reproach_removed);
    }

    #[test]
    fn election_ord_and_negative_edge_cases() {
        let sons = SonOfJesse::house_of_jesse();
        amen!(sons[0].is_taller_and_handsomer_than(&sons[7]));
        amen!(sons[7] > sons[0]);
        amen!(
            ShepherdDavid::youngest_of_jesse()
                .receive_anointing(ProphetMessenger {
                    name: "Unoiled Envoy",
                    carries_anointing_oil: false
                })
                .is_err()
        );

        let mut disarmed = PhilistineGiant::goliath_of_gath();
        let _ = disarmed.sword.take();
        let champion = ShepherdDavid::youngest_of_jesse()
            .receive_anointing(ProphetMessenger {
                name: "Samuel",
                carries_anointing_oil: true,
            })
            .expect("anointed");
        amen!(
            champion
                .slay_with_own_sword(
                    &mut disarmed,
                    ReproachOfIsrael {
                        taunter: "Goliath",
                        defiance_phrase: "Already disarmed"
                    },
                )
                .is_err()
        );

        let part_a = PsalmVerseTheme::ALL
            .iter()
            .filter(|v| v.is_shepherd_half())
            .count();
        amen!(part_a, 5);
        amen!(PsalmVerseTheme::ALL.len() - part_a, 2);
    }
}
