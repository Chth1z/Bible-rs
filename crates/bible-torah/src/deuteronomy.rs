//! # Book 5: Deuteronomy — Immutable Torah Re-Borrow, Shema, and Covenant Renewal
//!
//! Models the 34-chapter covenant renewal on the Plains of Moab:
//! - Ch 1–4: Historical retrospective & [`ImmutableLaw`] shared re-borrow (`&[&'static str; 10]`).
//! - Ch 5–6: Decalogue re-statement & [`SHEMA`] ("Hear, O Israel: The LORD our God is one LORD").
//! - Ch 8: Living not by bread alone, but by every [`Word`] from the mouth of the LORD.
//! - Ch 17–18: Law of the King (`TryFrom<KingCandidate>`) & Prophet like unto Moses [`Prophecy`].
//! - Ch 27–30: Mount Gerizim (`Ok`) vs Mount Ebal (`Err`) & "Choose life" (Deut 30:19).
//! - Ch 31–32: Commissioning of Joshua & Song of Moses ("He is the Rock, his work is perfect").
//! - Ch 33–34: Moses' blessing of 12 tribes & [`MountNeboView`] (sees Canaan yet cannot cross).

use bible_core::{BookWitness, DIVINE_ESSENCE, Essence, Prophecy, Word};

pub const BOOK_ID: u8 = 5;
pub const NAME: &str = "Deuteronomy";
pub const CHAPTERS: u16 = 34;
pub const PATTERN: &str = "Immutable Law shared re-borrow / Shema const / TryFrom King law / Result<Blessing, Curse> / MountNeboView barrier";

// --- Ch 1-5: Historical Retrospective & Immutable Law Re-Borrow ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildernessRetrospective {
    pub years_from_horeb: u8,
    pub amorite_kings_defeated: [&'static str; 2],
    pub garments_unworn: bool,
}

/// Deuteronomy 1-3 — Forty years from Horeb and victory over Sihon and Og.
pub const fn recount_wilderness_journey() -> WildernessRetrospective {
    WildernessRetrospective {
        years_from_horeb: 40,
        amorite_kings_defeated: ["Sihon king of Heshbon", "Og king of Bashan"],
        garments_unworn: true,
    }
}

/// Deuteronomy 5:6-21 — The Ten Commandments re-stated at Moab.
pub const DECALOGUE: [&str; 10] = [
    "Thou shalt have none other gods before me",
    "Thou shalt not make thee any graven image",
    "Thou shalt not take the name of the LORD thy God in vain",
    "Keep the sabbath day to sanctify it",
    "Honour thy father and thy mother",
    "Thou shalt not kill",
    "Neither shalt thou commit adultery",
    "Neither shalt thou steal",
    "Neither shalt thou bear false witness against thy neighbour",
    "Neither shalt thou covet",
];

/// Immutable scroll of the Mosaic Law (Deuteronomy 4:2; 5:6-21).
///
/// Exposes only a shared re-borrow `&[&'static str; 10]` — never `&mut` — enforcing
/// "ye shall not add unto the word... neither shall ye diminish ought from it."
///
/// Attempting to mutate or diminish a commandment fails at compile time:
/// ```compile_fail
/// use bible_torah::deuteronomy::ImmutableLaw;
///
/// let mut law = ImmutableLaw::at_plains_of_moab();
/// law.commandments()[0] = "Have other gods"; // Compile error: shared `&` borrow!
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmutableLaw {
    commandments: [&'static str; 10],
    reference: &'static str,
}

impl ImmutableLaw {
    pub const fn at_plains_of_moab() -> Self {
        Self {
            commandments: DECALOGUE,
            reference: "Deuteronomy 4:2; 5:6-21",
        }
    }

    pub const fn commandments(&self) -> &[&'static str; 10] {
        &self.commandments
    }
    pub const fn reference(&self) -> &'static str {
        self.reference
    }
}

// --- Ch 6: The Shema & Undivided Covenant Love ---

/// Deuteronomy 6:4 — The foundational monotheistic confession of Israel.
pub const SHEMA: &str = "Hear, O Israel: The LORD our God is one LORD";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShemaDevotion {
    pub confession: &'static str,
    pub with_all_heart: bool,
    pub with_all_soul: bool,
    pub with_all_might: bool,
    pub taught_to_children: bool,
}

impl ShemaDevotion {
    pub const fn bind_upon_heart() -> Self {
        Self {
            confession: SHEMA,
            with_all_heart: true,
            with_all_soul: true,
            with_all_might: true,
            taught_to_children: true,
        }
    }

    pub const fn is_undivided(&self) -> bool {
        self.with_all_heart && self.with_all_soul && self.with_all_might && self.taught_to_children
    }
}

// --- Ch 8: Not by Bread Only, but by Every Word of the LORD ---

/// Deuteronomy 8:3 — Quoted verbatim by Jesus in Matthew 4:4.
pub const DEUT_8_3_WORD: Word = Word(
    "Man doth not live by bread only, but by every word that proceedeth out of the mouth of the LORD",
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreadOnly {
    pub loaves: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SustainedLife {
    pub word: Word,
}

pub const fn live_by_bread_only(_bread: BreadOnly) -> Result<SustainedLife, &'static str> {
    Err("Man doth not live by bread only (Deuteronomy 8:3)")
}

pub const fn live_by_every_word(word: Word) -> SustainedLife {
    SustainedLife { word }
}

// --- Ch 17-18: Law of the King & Promise of the Prophet like unto Moses ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KingCandidate {
    pub name: &'static str,
    pub is_israelite_brother: bool,
    pub multiplied_horses: bool,
    pub multiplied_wives: bool,
    pub multiplied_silver_and_gold: bool,
    pub copied_and_reads_torah: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KingViolation {
    ForeignRuler,
    MultipliedHorses,
    MultipliedWives,
    MultipliedSilverAndGold,
    NeglectedTorahCopy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LawfulKing {
    pub name: &'static str,
}

impl TryFrom<KingCandidate> for LawfulKing {
    type Error = KingViolation;

    fn try_from(c: KingCandidate) -> Result<Self, Self::Error> {
        if !c.is_israelite_brother {
            Err(KingViolation::ForeignRuler)
        } else if c.multiplied_horses {
            Err(KingViolation::MultipliedHorses)
        } else if c.multiplied_wives {
            Err(KingViolation::MultipliedWives)
        } else if c.multiplied_silver_and_gold {
            Err(KingViolation::MultipliedSilverAndGold)
        } else if !c.copied_and_reads_torah {
            Err(KingViolation::NeglectedTorahCopy)
        } else {
            Ok(Self { name: c.name })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProphetLikeMoses;

pub const fn issue_prophet_like_moses() -> Prophecy<ProphetLikeMoses> {
    Prophecy::issue(
        "Deuteronomy 18:15-18",
        "The LORD thy God will raise up unto thee a Prophet from the midst of thee, of thy brethren, like unto me; unto him ye shall hearken",
    )
}

// --- Ch 27-30: Mount Gerizim (Blessing) vs Mount Ebal (Curse) & Choose Life ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenantChoice {
    ObeyVoiceOfTheLord,
    TurnAsideToOtherGods,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantBlessing {
    pub mountain: &'static str,
    pub decree: &'static str,
    pub life_and_good: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantCurse {
    pub mountain: &'static str,
    pub decree: &'static str,
    pub death_and_evil: bool,
}

pub const COVENANT_WITNESSES: [&str; 2] = ["Heaven", "Earth"];

/// Deuteronomy 27-28 — Mount Gerizim proclaims blessing (`Ok`); Mount Ebal proclaims curse (`Err`).
pub const fn proclaim_two_mountains(
    choice: CovenantChoice,
) -> Result<CovenantBlessing, CovenantCurse> {
    match choice {
        CovenantChoice::ObeyVoiceOfTheLord => Ok(CovenantBlessing {
            mountain: "Mount Gerizim",
            decree: "Blessed shalt thou be in the city, and blessed shalt thou be in the field",
            life_and_good: true,
        }),
        CovenantChoice::TurnAsideToOtherGods => Err(CovenantCurse {
            mountain: "Mount Ebal",
            decree: "Cursed shalt thou be in the city, and cursed shalt thou be in the field",
            death_and_evil: true,
        }),
    }
}

/// Deuteronomy 30:19 — "Therefore choose life, that both thou and thy seed may live."
pub const fn choose_life() -> Result<CovenantBlessing, CovenantCurse> {
    proclaim_two_mountains(CovenantChoice::ObeyVoiceOfTheLord)
}

// --- Ch 31-32: Commissioning of Joshua & Song of Moses ---

#[derive(Debug, PartialEq, Eq)]
pub struct JoshuaCommission {
    pub successor: &'static str,
    pub strong_and_of_good_courage: bool,
    pub lord_goes_before: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EnteredCanaan {
    pub leader: &'static str,
    pub crossed_jordan: bool,
}

impl JoshuaCommission {
    pub const fn charge_joshua() -> Self {
        Self {
            successor: "Joshua",
            strong_and_of_good_courage: true,
            lord_goes_before: true,
        }
    }

    /// Only Joshua's commission holds the right to cross Jordan into Canaan.
    pub const fn cross_jordan(self) -> EnteredCanaan {
        EnteredCanaan {
            leader: self.successor,
            crossed_jordan: true,
        }
    }
}

pub const SONG_OF_MOSES_ROCK: &str =
    "He is the Rock, his work is perfect: for all his ways are judgment";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SongOfMoses {
    pub witnesses: &'static [&'static str; 2],
    pub rock_confession: &'static str,
    pub divine_essence: &'static Essence,
}

pub const fn sing_song_of_moses() -> SongOfMoses {
    SongOfMoses {
        witnesses: &COVENANT_WITNESSES,
        rock_confession: SONG_OF_MOSES_ROCK,
        divine_essence: &DIVINE_ESSENCE,
    }
}

// --- Ch 33-34: Blessing of the Twelve Tribes & Mount Nebo View ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TribalBlessing {
    pub tribe: &'static str,
    pub benediction: &'static str,
}

pub const TWELVE_TRIBAL_BLESSINGS: [TribalBlessing; 12] = [
    TribalBlessing {
        tribe: "Reuben",
        benediction: "Let Reuben live, and not die",
    },
    TribalBlessing {
        tribe: "Judah",
        benediction: "Hear, LORD, the voice of Judah",
    },
    TribalBlessing {
        tribe: "Levi",
        benediction: "Let thy Thummim and thy Urim be with thy holy one",
    },
    TribalBlessing {
        tribe: "Benjamin",
        benediction: "The beloved of the LORD shall dwell in safety by him",
    },
    TribalBlessing {
        tribe: "Ephraim",
        benediction: "They are the ten thousands of Ephraim",
    },
    TribalBlessing {
        tribe: "Manasseh",
        benediction: "And they are the thousands of Manasseh",
    },
    TribalBlessing {
        tribe: "Zebulun",
        benediction: "Rejoice, Zebulun, in thy going out",
    },
    TribalBlessing {
        tribe: "Issachar",
        benediction: "And, Issachar, in thy tents",
    },
    TribalBlessing {
        tribe: "Gad",
        benediction: "Blessed be he that enlargeth Gad",
    },
    TribalBlessing {
        tribe: "Dan",
        benediction: "Dan is a lion's whelp",
    },
    TribalBlessing {
        tribe: "Naphtali",
        benediction: "Satisfied with favour, and full with the blessing of the LORD",
    },
    TribalBlessing {
        tribe: "Asher",
        benediction: "As thy days, so shall thy strength be",
    },
];

pub const EVERLASTING_ARMS: &str =
    "The eternal God is thy refuge, and underneath are the everlasting arms";

#[derive(Debug, PartialEq, Eq)]
pub struct MosesBurial {
    pub place: &'static str,
    pub buried_by_the_lord: bool,
    pub known_sepulchre: Option<&'static str>,
}

/// Deuteronomy 34:1-7 — Moses beholds every region of Canaan from Pisgah, yet cannot cross.
///
/// `MountNeboView` intentionally omits `cross_jordan` (present only on [`JoshuaCommission`]):
/// ```compile_fail
/// use bible_torah::deuteronomy::MountNeboView;
///
/// let moses_view = MountNeboView::ascend_pisgah();
/// let _forbidden = moses_view.cross_jordan(); // Compile error: Moses cannot cross the Jordan!
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct MountNeboView {
    pub viewer: &'static str,
    pub summit: &'static str,
    pub age_years: u8,
    pub eye_dimmed: bool,
    pub natural_force_abated: bool,
    regions_beheld: [&'static str; 6],
}

impl MountNeboView {
    pub const fn ascend_pisgah() -> Self {
        Self {
            viewer: "Moses",
            summit: "Mount Nebo (top of Pisgah)",
            age_years: 120,
            eye_dimmed: false,
            natural_force_abated: false,
            regions_beheld: [
                "Gilead unto Dan",
                "All Naphtali",
                "Ephraim and Manasseh",
                "All Judah unto the utmost sea",
                "The south",
                "Plain of the valley of Jericho unto Zoar",
            ],
        }
    }

    pub const fn regions_beheld(&self) -> &[&'static str; 6] {
        &self.regions_beheld
    }
    pub const fn permitted_to_cross_jordan(&self) -> bool {
        false
    }

    pub const fn depart_in_moab(self) -> MosesBurial {
        MosesBurial {
            place: "Valley in Moab, over against Beth-peor",
            buried_by_the_lord: true,
            known_sepulchre: None,
        }
    }
}

/// Executes and verifies the full 34-chapter Deuteronomy witness.
pub fn execute() -> BookWitness {
    let retro = recount_wilderness_journey();
    let law = ImmutableLaw::at_plains_of_moab();
    let devotion = ShemaDevotion::bind_upon_heart();
    let sustained = live_by_every_word(DEUT_8_3_WORD);
    let lawful_king = LawfulKing::try_from(KingCandidate {
        name: "Josiah",
        is_israelite_brother: true,
        multiplied_horses: false,
        multiplied_wives: false,
        multiplied_silver_and_gold: false,
        copied_and_reads_torah: true,
    });
    let prophet = issue_prophet_like_moses();
    let joshua = JoshuaCommission::charge_joshua();
    let joshua_ready = joshua.strong_and_of_good_courage && joshua.lord_goes_before;
    let entered = joshua.cross_jordan();
    let song = sing_song_of_moses();

    let nebo = MountNeboView::ascend_pisgah();
    let nebo_ok = nebo.regions_beheld().len() == 6
        && !nebo.permitted_to_cross_jordan()
        && nebo.age_years == 120
        && !nebo.eye_dimmed
        && !nebo.natural_force_abated;
    let burial = nebo.depart_in_moab();

    let passed = retro.years_from_horeb == 40
        && retro.amorite_kings_defeated.len() == 2
        && retro.garments_unworn
        && law.commandments().len() == 10
        && law.reference() == "Deuteronomy 4:2; 5:6-21"
        && devotion.confession == SHEMA
        && devotion.is_undivided()
        && live_by_bread_only(BreadOnly { loaves: 5 }).is_err()
        && sustained.word == DEUT_8_3_WORD
        && lawful_king == Ok(LawfulKing { name: "Josiah" })
        && prophet.issued_at == "Deuteronomy 18:15-18"
        && choose_life().is_ok_and(|b| b.mountain == "Mount Gerizim" && b.life_and_good)
        && proclaim_two_mountains(CovenantChoice::TurnAsideToOtherGods)
            .is_err_and(|c| c.mountain == "Mount Ebal" && c.death_and_evil)
        && joshua_ready
        && entered.crossed_jordan
        && entered.leader == "Joshua"
        && song.rock_confession == SONG_OF_MOSES_ROCK
        && song.divine_essence.name == "I AM THAT I AM"
        && TWELVE_TRIBAL_BLESSINGS.len() == 12
        && EVERLASTING_ARMS.contains("everlasting arms")
        && nebo_ok
        && burial.buried_by_the_lord
        && burial.known_sepulchre.is_none();

    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn deuteronomy_witness_law_and_shema() {
        let w = execute();
        amen!(w.id, 5);
        amen!(w.name, "Deuteronomy");
        amen!(w.chapters_modeled, 34);
        amen!(w.passed);
        let law = ImmutableLaw::at_plains_of_moab();
        amen!(
            law.commandments()[0],
            "Thou shalt have none other gods before me"
        );
        amen!(law.commandments()[9], "Neither shalt thou covet");
        amen!(SHEMA, "Hear, O Israel: The LORD our God is one LORD");
        amen!(live_by_bread_only(BreadOnly { loaves: 40 }).is_err());
    }

    #[test]
    fn king_law_violations_and_covenant_boundaries() {
        let base = KingCandidate {
            name: "Model",
            is_israelite_brother: true,
            multiplied_horses: false,
            multiplied_wives: false,
            multiplied_silver_and_gold: false,
            copied_and_reads_torah: true,
        };
        amen!(
            LawfulKing::try_from(KingCandidate {
                is_israelite_brother: false,
                ..base
            }),
            Err(KingViolation::ForeignRuler)
        );
        amen!(
            LawfulKing::try_from(KingCandidate {
                multiplied_horses: true,
                ..base
            }),
            Err(KingViolation::MultipliedHorses)
        );
        amen!(
            LawfulKing::try_from(KingCandidate {
                multiplied_wives: true,
                ..base
            }),
            Err(KingViolation::MultipliedWives)
        );
        amen!(
            LawfulKing::try_from(KingCandidate {
                multiplied_silver_and_gold: true,
                ..base
            }),
            Err(KingViolation::MultipliedSilverAndGold)
        );
        amen!(
            LawfulKing::try_from(KingCandidate {
                copied_and_reads_torah: false,
                ..base
            }),
            Err(KingViolation::NeglectedTorahCopy)
        );

        let blessing = choose_life().expect("choosing life yields Gerizim");
        amen!(blessing.mountain, "Mount Gerizim");
        let curse = proclaim_two_mountains(CovenantChoice::TurnAsideToOtherGods)
            .expect_err("apostasy yields Ebal");
        amen!(curse.mountain, "Mount Ebal");

        let nebo = MountNeboView::ascend_pisgah();
        amen!(!nebo.permitted_to_cross_jordan());
        amen!(nebo.regions_beheld()[0], "Gilead unto Dan");
        amen!(nebo.depart_in_moab().known_sepulchre.is_none());
    }
}
