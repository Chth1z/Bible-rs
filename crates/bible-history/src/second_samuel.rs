//! # Book 10: 2 Samuel (24 Chapters)
//!
//! The coronation, eternal covenant, tragic fall, and brokenhearted repentance of King David:
//! - **Ch 1–6**: Crowned over Judah (Hebron) then all Israel (Jerusalem); Ark brought to Zion.
//! - **Ch 7**: Eternal **Davidic Covenant** (`establish_davidic_covenant() -> Covenant<DavidicThrone>`).
//! - **Ch 9**: Covenant kindness (*chesed*) to lame Mephibosheth at the King's table.
//! - **Ch 11–12**: Bathsheba sin, Nathan's ewe-lamb parable `match` ("Thou art the man!"), and repentance.
//! - **Ch 15–24**: Absalom's rebellion, David's Mighty Men, and purchasing Araunah's threshing floor.

use bible_core::{BookWitness, Human};
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 10;
pub const NAME: &str = "2 Samuel";
pub const CHAPTERS: u16 = 24;
pub const PATTERN: &str =
    "Davidic Covenant<DavidicThrone> / Nathan parable match / Mephibosheth grace & costly altar";

// Chapters 1–6: Hebron -> Jerusalem Typestate & Ark Brought to Zion

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverJudah;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverAllIsrael;

/// Typestate progression of David's forty-year reign (2 Samuel 2:4, 5:3–5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DavidicKingdom<Scope> {
    pub capital: &'static str,
    pub tribes_united: u8,
    pub total_reign_years: u8,
    _scope: PhantomData<Scope>,
}

impl DavidicKingdom<OverJudah> {
    pub const fn crown_at_hebron() -> Self {
        Self {
            capital: "Hebron",
            tribes_united: 1,
            total_reign_years: 7,
            _scope: PhantomData,
        }
    }

    pub const fn unite_all_israel_in_jerusalem(self) -> DavidicKingdom<OverAllIsrael> {
        DavidicKingdom {
            capital: "Jerusalem (City of David)",
            tribes_united: 12,
            total_reign_years: self.total_reign_years + 33,
            _scope: PhantomData,
        }
    }
}

/// 2 Samuel 6 — New cart caused Perez-uzzah breach; Levites' shoulders brought the Ark to Zion in joy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArkTransport {
    NewCart,
    LevitesShoulders,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZionArkEntry {
    pub destination: &'static str,
    pub sacrifices_every_six_paces: bool,
    pub david_danced_before_lord: bool,
}

pub fn bring_ark_to_zion(method: ArkTransport) -> Result<ZionArkEntry, &'static str> {
    match method {
        ArkTransport::NewCart => Err(
            "Breach at Perez-uzzah: the Ark must be carried on Levites' shoulders, not a new cart",
        ),
        ArkTransport::LevitesShoulders => Ok(ZionArkEntry {
            destination: "Tabernacle in Zion",
            sacrifices_every_six_paces: true,
            david_danced_before_lord: true,
        }),
    }
}

// Chapter 7: The Eternal Davidic Covenant

/// 2 Samuel 7:16 — Cross-Bible contract sealing the eternal throne of David, fulfilled in Christ.
pub const fn establish_davidic_covenant() -> bible_core::Covenant<bible_core::DavidicThrone> {
    bible_core::Covenant::establish(
        "2 Samuel 7:16",
        "Thine house and thy kingdom shall be established for ever before thee",
    )
}

/// 2 Samuel 7:5, 11 — David proposes a cedar house; the LORD promises to build David an eternal house.
pub const fn temple_promise_reversal(david_offers_cedar_house: bool) -> &'static str {
    if david_offers_cedar_house {
        "The LORD telleth thee that he will make thee an house"
    } else {
        "Wait upon the word of the LORD"
    }
}

// Chapter 9: Covenant Grace to Mephibosheth at the King's Table

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mephibosheth {
    pub residence: &'static str,
    pub lame_in_both_feet: bool,
    pub saul_lands_restored: bool,
    pub permanent_seat_at_kings_table: bool,
}

impl Mephibosheth {
    pub const fn in_lo_debar() -> Self {
        Self {
            residence: "Lo-debar",
            lame_in_both_feet: true,
            saul_lands_restored: false,
            permanent_seat_at_kings_table: false,
        }
    }
}

/// 2 Samuel 9:7 — Grace restores Saul's land and grants a permanent seat at the King's table.
pub const fn extend_kings_table_grace(
    heir: Mephibosheth,
    for_jonathans_sake: bool,
) -> Mephibosheth {
    if for_jonathans_sake {
        Mephibosheth {
            residence: "Jerusalem (The King's Table)",
            lame_in_both_feet: heir.lame_in_both_feet,
            saul_lands_restored: true,
            permanent_seat_at_kings_table: true,
        }
    } else {
        heir
    }
}

// Chapters 11–12: Bathsheba Sin, Nathan's Ewe-Lamb Parable `match`, & Repentance

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EweLambParable {
    RichManManyFlocks,
    PoorManOneLittleEweLamb,
    RichManSeizedPoorMansLamb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NathanJudgment {
    pub king_angered: bool,
    pub fourfold_restitution: u8,
    pub prophetic_word: &'static str,
}

/// 2 Samuel 12:1–9 — Nathan's parable exposes David's Bathsheba and Uriah sins: "Thou art the man!".
pub fn nathan_parable_match(scene: EweLambParable, david: &mut Human) -> NathanJudgment {
    match scene {
        EweLambParable::RichManManyFlocks => NathanJudgment {
            king_angered: false,
            fourfold_restitution: 0,
            prophetic_word: "There were two men in one city; the one rich, and the other poor",
        },
        EweLambParable::PoorManOneLittleEweLamb => NathanJudgment {
            king_angered: false,
            fourfold_restitution: 0,
            prophetic_word: "It grew up together with him, and was unto him as a daughter",
        },
        EweLambParable::RichManSeizedPoorMansLamb => {
            david.commit_sin("2 Samuel 11:4", "Adultery with Bathsheba");
            david.commit_sin("2 Samuel 11:15", "Uriah slain in the forefront of battle");
            NathanJudgment {
                king_angered: true,
                fourfold_restitution: 4,
                prophetic_word: "Thou art the man!",
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepentanceRecord {
    pub confession: &'static str,
    pub sins_put_away: usize,
    pub temporal_discipline_remains: bool,
}

/// 2 Samuel 12:13 — Genuine repentance surrenders ownership of accumulated `Sin` to God's mercy.
pub fn confess_and_repent(
    david: &mut Human,
    broken_and_contrite: bool,
) -> Result<RepentanceRecord, &'static str> {
    if !broken_and_contrite {
        return Err("Hardened heart conceals sin instead of confessing it");
    }
    if !david.is_sinful() {
        return Err("No unconfessed transgression recorded");
    }
    let surrendered = david.surrender_sins();
    Ok(RepentanceRecord {
        confession: "I have sinned against the LORD",
        sins_put_away: surrendered.len(),
        temporal_discipline_remains: true,
    })
}

// Chapters 15–24: Absalom's Rebellion, Mighty Men, & Araunah's Threshing Floor

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbsalomRebellionOutcome {
    pub ahithophel_defeated: bool,
    pub david_grieves_absalom: bool,
    pub throne_restored: bool,
}

pub const fn resolve_absalom_rebellion(hushai_counsel_heeded: bool) -> AbsalomRebellionOutcome {
    AbsalomRebellionOutcome {
        ahithophel_defeated: hushai_counsel_heeded,
        david_grieves_absalom: hushai_counsel_heeded,
        throne_restored: hushai_counsel_heeded,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MightyMan {
    pub name: &'static str,
    pub exploit: &'static str,
}

pub const MIGHTY_THREE: [MightyMan; 3] = [
    MightyMan {
        name: "Adino the Eznite",
        exploit: "Lifted up his spear against eight hundred at one time",
    },
    MightyMan {
        name: "Eleazar son of Dodo",
        exploit: "Smote the Philistines until his hand clave unto the sword",
    },
    MightyMan {
        name: "Shammah son of Agee",
        exploit: "Defended the plot of lentils alone until the LORD wrought victory",
    },
];

/// 2 Samuel 23:15–17 — David pours out Bethlehem water fetched at the jeopardy of his men's lives.
pub const fn pour_out_bethlehem_water(fetched_at_jeopardy_of_lives: bool) -> &'static str {
    if fetched_at_jeopardy_of_lives {
        "Poured out unto the LORD as a drink offering"
    } else {
        "Ordinary refreshment"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreshingFloorAltar {
    pub site: &'static str,
    pub silver_shekels_paid: u16,
    pub plague_stayed: bool,
}

/// 2 Samuel 24:24–25 — Refuses costless sacrifice; buys Araunah's threshing floor for 50 shekels.
pub fn purchase_araunah_threshing_floor(
    silver_shekels_offered: u16,
) -> Result<ThreshingFloorAltar, &'static str> {
    if silver_shekels_offered == 0 {
        return Err(
            "Neither will I offer burnt offerings unto the LORD my God of that which doth cost me nothing",
        );
    }
    if silver_shekels_offered < 50 {
        return Err("Purchase price falls short of fifty shekels of silver");
    }
    Ok(ThreshingFloorAltar {
        site: "Threshing floor of Araunah the Jebusite (Mount Moriah)",
        silver_shekels_paid: silver_shekels_offered,
        plague_stayed: true,
    })
}

pub fn execute() -> BookWitness {
    let united = DavidicKingdom::<OverJudah>::crown_at_hebron().unite_all_israel_in_jerusalem();
    let ark_entry = bring_ark_to_zion(ArkTransport::LevitesShoulders);
    let covenant = establish_davidic_covenant();
    let reversal = temple_promise_reversal(true);
    let mephibosheth = extend_kings_table_grace(Mephibosheth::in_lo_debar(), true);

    let mut david = Human::from_dust("David");
    let _setup = nathan_parable_match(EweLambParable::PoorManOneLittleEweLamb, &mut david);
    let indictment = nathan_parable_match(EweLambParable::RichManSeizedPoorMansLamb, &mut david);
    let sins_recorded = david.sin_count();
    let repentance = confess_and_repent(&mut david, true);

    let absalom = resolve_absalom_rebellion(true);
    let water_offering = pour_out_bethlehem_water(true);
    let altar = purchase_araunah_threshing_floor(50);

    let passed = united.tribes_united == 12
        && united.total_reign_years == 40
        && ark_entry.is_ok_and(|e| e.david_danced_before_lord)
        && covenant.reference == "2 Samuel 7:16"
        && reversal.contains("make thee an house")
        && mephibosheth.permanent_seat_at_kings_table
        && mephibosheth.lame_in_both_feet
        && indictment.prophetic_word == "Thou art the man!"
        && indictment.fourfold_restitution == 4
        && sins_recorded == 2
        && repentance.is_ok_and(|r| r.sins_put_away == 2 && !david.is_sinful())
        && absalom.throne_restored
        && MIGHTY_THREE[2].name == "Shammah son of Agee"
        && water_offering.contains("Poured out")
        && altar.is_ok_and(|a| a.silver_shekels_paid == 50 && a.plague_stayed);
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn execute_verifies_second_samuel() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(witness.name, NAME);
    }

    #[test]
    fn ark_transport_and_davidic_covenant() {
        amen!(bring_ark_to_zion(ArkTransport::NewCart).is_err());
        amen!(
            bring_ark_to_zion(ArkTransport::LevitesShoulders)
                .unwrap()
                .sacrifices_every_six_paces
        );
        let cov: bible_core::Covenant<bible_core::DavidicThrone> = establish_davidic_covenant();
        amen!(cov.reference, "2 Samuel 7:16");
        amen!(cov.sign.contains("for ever"));
    }

    #[test]
    fn mephibosheth_grace_and_absalom_rebellion() {
        let before = Mephibosheth::in_lo_debar();
        amen!(!before.permanent_seat_at_kings_table);
        let after = extend_kings_table_grace(before, true);
        amen!(after.permanent_seat_at_kings_table);
        amen!(after.saul_lands_restored);
        amen!(after.lame_in_both_feet);
        amen!(!resolve_absalom_rebellion(false).throne_restored);
    }

    #[test]
    fn nathan_parable_repentance_and_araunah_altar() {
        let mut david = Human::from_dust("David");
        amen!(!nathan_parable_match(EweLambParable::RichManManyFlocks, &mut david).king_angered);
        amen!(confess_and_repent(&mut david, true).is_err());

        let verdict = nathan_parable_match(EweLambParable::RichManSeizedPoorMansLamb, &mut david);
        amen!(verdict.prophetic_word, "Thou art the man!");
        amen!(confess_and_repent(&mut david, false).is_err());
        amen!(
            confess_and_repent(&mut david, true).unwrap().sins_put_away,
            2
        );
        amen!(!david.is_sinful());

        amen!(
            purchase_araunah_threshing_floor(0)
                .unwrap_err()
                .contains("cost me nothing")
        );
        amen!(purchase_araunah_threshing_floor(25).is_err());
        amen!(purchase_araunah_threshing_floor(50).unwrap().plague_stayed);
    }
}
