//! # Book 9: 1 Samuel (31 Chapters)
//!
//! Traces Israel's transition from judges to monarchy under the LORD's sovereign standard:
//! - **Ch 1–3**: Hannah's vow and Samuel's call ("Speak; for thy servant heareth").
//! - **Ch 4–7**: Ark captured by Philistia, Dagon's twofold collapse, and return to Ebenezer.
//! - **Ch 8–15**: Saul anointed then irreversibly rejected ("to obey is better than sacrifice").
//! - **Ch 16**: Private heart inspection ([`Candidate`]) — human sight sees stature; God sees the heart.
//! - **Ch 17**: David vs. Goliath custom [`Ord`] reversal and five smooth stones (1 used).
//! - **Ch 18–31**: Covenant friendship with Jonathan, sparing Saul twice in caves, and Gilboa.

use bible_core::BookWitness;
use core::cmp::Ordering;
use core::marker::PhantomData;

pub const BOOK_ID: u8 = 9;
pub const NAME: &str = "1 Samuel";
pub const CHAPTERS: u16 = 31;
pub const PATTERN: &str =
    "Private heart inspection / David vs Goliath custom Ord reversal / Saul rejection typestate";

// Chapters 1–3: Hannah's Prayer & Samuel's Call at Shiloh

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HannahVow {
    pub wept_and_prayed: bool,
    pub lent_to_the_lord: bool,
    pub child_name: &'static str,
}

impl HannahVow {
    pub const fn dedicate_samuel() -> Self {
        Self {
            wept_and_prayed: true,
            lent_to_the_lord: true,
            child_name: "Samuel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallResponse {
    RanToEli { attempt: u8 },
    ServantListening { reply: &'static str },
}

/// 1 Samuel 3:4–10 — Calls 1–3 run to Eli; on the 4th, Samuel answers as instructed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ShilohCall {
    calls_heard: u8,
}

impl ShilohCall {
    pub const fn new() -> Self {
        Self { calls_heard: 0 }
    }
    pub const fn calls_heard(&self) -> u8 {
        self.calls_heard
    }

    pub fn hear_voice(&mut self, eli_counsel_applied: bool) -> CallResponse {
        self.calls_heard = self.calls_heard.saturating_add(1);
        if self.calls_heard >= 4 && eli_counsel_applied {
            CallResponse::ServantListening {
                reply: "Speak; for thy servant heareth",
            }
        } else {
            CallResponse::RanToEli {
                attempt: self.calls_heard,
            }
        }
    }
}

// Chapters 4–7: Ark Captured by Philistines (Dagon Falls) & Returned

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhilistineIdol {
    pub name: &'static str,
    pub standing: bool,
    pub head_and_palms_intact: bool,
}

impl PhilistineIdol {
    pub const fn dagon() -> Self {
        Self {
            name: "Dagon",
            standing: true,
            head_and_palms_intact: true,
        }
    }
}

/// Non-`Copy`, non-`Clone` Ark of the Covenant (1 Samuel 4–7).
#[derive(Debug, PartialEq, Eq)]
pub struct ArkOfCovenant {
    pub current_location: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReturnedArk {
    pub ark: ArkOfCovenant,
    pub guilt_offerings: u8,
    pub ebenezer_inscription: &'static str,
}

impl ArkOfCovenant {
    pub const fn capture_to_ashdod() -> Self {
        Self {
            current_location: "House of Dagon in Ashdod",
        }
    }

    /// 1 Samuel 5:3–4 — Night 1: Dagon falls face down; Night 2: head and palms severed.
    pub fn confront_idol(&self, idol: &mut PhilistineIdol, night: u8) {
        if night >= 1 {
            idol.standing = false;
        }
        if night >= 2 {
            idol.head_and_palms_intact = false;
        }
    }

    /// 1 Samuel 6:4, 7:12 — Returned with five golden trespass offerings; Ebenezer raised.
    pub fn return_to_israel(mut self, trespass_offerings: u8) -> Result<ReturnedArk, &'static str> {
        if trespass_offerings != 5 {
            return Err("Five Philistine lords require five golden trespass offerings");
        }
        self.current_location = "Kirjath-jearim";
        Ok(ReturnedArk {
            ark: self,
            guilt_offerings: trespass_offerings,
            ebenezer_inscription: "Hitherto hath the LORD helped us",
        })
    }
}

// Chapters 8–15: Saul Anointed then Rejected ("to obey is better than sacrifice")

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anointed;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejected;

/// Typestate king: Amalek disobedience moves `KingSaul<Anointed>` irreversibly to `KingSaul<Rejected>`.
#[derive(Debug, PartialEq, Eq)]
pub struct KingSaul<State> {
    pub name: &'static str,
    pub tribe: &'static str,
    _state: PhantomData<State>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RejectionVerdict {
    pub king: KingSaul<Rejected>,
    pub oracle: &'static str,
    pub robe_torn_sign: bool,
}

impl KingSaul<Anointed> {
    pub const fn anoint_by_samuel() -> Self {
        Self {
            name: "Saul son of Kish",
            tribe: "Benjamin",
            _state: PhantomData,
        }
    }

    /// 1 Samuel 15:22–28 — Sacrifice cannot substitute for obedience to the LORD's command.
    pub fn judge_amalek_obedience(
        self,
        spared_agag_and_flocks: bool,
        offered_sacrifice: bool,
    ) -> Result<Self, RejectionVerdict> {
        let _ = offered_sacrifice;
        if spared_agag_and_flocks {
            Err(RejectionVerdict {
                king: KingSaul {
                    name: self.name,
                    tribe: self.tribe,
                    _state: PhantomData,
                },
                oracle: "Behold, to obey is better than sacrifice, and to hearken than the fat of rams",
                robe_torn_sign: true,
            })
        } else {
            Ok(self)
        }
    }
}

// Chapter 16: God Looks on Private `heart_upright`, Not Public `stature_cm`

/// 1 Samuel 16:7 — "Man looketh on the outward appearance, but the LORD looketh on the heart."
///
/// Human observers can inspect `name` and `stature_cm`, but cannot read the private
/// `heart_upright` field directly — only [`Candidate::god_evaluates_heart`] sees within:
///
/// ```compile_fail
/// use bible_history::first_samuel::Candidate;
///
/// let eliab = Candidate::new("Eliab", 195, false);
/// let _human_peek = eliab.heart_upright;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub name: &'static str,
    pub stature_cm: u16,
    heart_upright: bool,
}

impl Candidate {
    pub const fn new(name: &'static str, stature_cm: u16, heart_upright: bool) -> Self {
        Self {
            name,
            stature_cm,
            heart_upright,
        }
    }
    pub const fn outward_appearance(&self) -> u16 {
        self.stature_cm
    }
    pub const fn god_evaluates_heart(&self) -> bool {
        self.heart_upright
    }
}

pub fn choose_anointed_king(sons_of_jesse: &[Candidate]) -> Option<&Candidate> {
    sons_of_jesse.iter().find(|c| c.god_evaluates_heart())
}

// Chapter 17: David vs. Goliath Custom `Ord` Reversal & Five Smooth Stones

/// Custom [`Ord`] reverses worldly metrics: `trusts_lord` outweighs giant stature and bronze armor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combatant {
    pub name: &'static str,
    pub stature_cm: u16,
    pub bronze_armor_shekels: u16,
    pub trusts_lord: bool,
}

impl Ord for Combatant {
    fn cmp(&self, other: &Self) -> Ordering {
        self.trusts_lord
            .cmp(&other.trusts_lord)
            .then_with(|| self.stature_cm.cmp(&other.stature_cm))
            .then_with(|| self.bronze_armor_shekels.cmp(&other.bronze_armor_shekels))
            .then_with(|| self.name.cmp(other.name))
    }
}

impl PartialOrd for Combatant {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElahVictory {
    pub victor: &'static str,
    pub stones_used: u8,
    pub stones_remaining: u8,
}

/// 1 Samuel 17:40, 49 — Five smooth stones gathered from the brook; one stone fells Goliath.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShepherdPouch {
    stones: u8,
}

impl ShepherdPouch {
    pub const fn gather_five_smooth_stones() -> Self {
        Self { stones: 5 }
    }
    pub const fn stones_remaining(&self) -> u8 {
        self.stones
    }

    pub fn sling_against(
        &mut self,
        champion: &Combatant,
        adversary: &Combatant,
    ) -> Result<ElahVictory, &'static str> {
        if self.stones == 0 {
            return Err("Shepherd pouch is empty");
        }
        self.stones -= 1;
        if champion > adversary {
            Ok(ElahVictory {
                victor: champion.name,
                stones_used: 1,
                stones_remaining: self.stones,
            })
        } else {
            Err("Without the LORD of hosts the giant prevails")
        }
    }
}

// Chapters 18–31: Covenant Friendship, Two Caves of Mercy, & Mount Gilboa

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CovenantFriendship {
    pub prince: &'static str,
    pub anointed_successor: &'static str,
    pub robe_and_weapons_yielded: bool,
    pub souls_knit: bool,
}

impl CovenantFriendship {
    pub const fn david_and_jonathan() -> Self {
        Self {
            prince: "Jonathan",
            anointed_successor: "David",
            robe_and_weapons_yielded: true,
            souls_knit: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaveMercy {
    pub location: &'static str,
    pub proof_taken: &'static str,
    pub saul_spared: bool,
}

/// 1 Samuel 24 (En-gedi) & 1 Samuel 26 (Hill of Hachilah) — Refusal to harm the LORD's anointed.
pub fn spare_lords_anointed(
    location: &'static str,
    proof_taken: &'static str,
    strike_king: bool,
) -> Result<CaveMercy, &'static str> {
    if strike_king {
        return Err(
            "The LORD forbid that I should stretch forth mine hand against the LORD's anointed",
        );
    }
    Ok(CaveMercy {
        location,
        proof_taken,
        saul_spared: true,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GilboaTragedy {
    pub fallen_king: &'static str,
    pub jonathan_slain: bool,
    pub throne_awaits_david: bool,
}

/// 1 Samuel 31 — Consumes `KingSaul<Rejected>` by value on Mount Gilboa.
pub fn fall_at_mount_gilboa(saul: KingSaul<Rejected>) -> GilboaTragedy {
    GilboaTragedy {
        fallen_king: saul.name,
        jonathan_slain: true,
        throne_awaits_david: true,
    }
}

pub fn execute() -> BookWitness {
    let vow = HannahVow::dedicate_samuel();
    let mut call = ShilohCall::new();
    let three_to_eli =
        (0..3).all(|_| matches!(call.hear_voice(false), CallResponse::RanToEli { .. }));
    let fourth_heard = matches!(
        call.hear_voice(true),
        CallResponse::ServantListening {
            reply: "Speak; for thy servant heareth"
        }
    );

    let ark = ArkOfCovenant::capture_to_ashdod();
    let mut dagon = PhilistineIdol::dagon();
    ark.confront_idol(&mut dagon, 1);
    ark.confront_idol(&mut dagon, 2);
    let ark_returned = ark
        .return_to_israel(5)
        .is_ok_and(|r| r.guilt_offerings == 5 && r.ark.current_location == "Kirjath-jearim");

    let verdict = match KingSaul::<Anointed>::anoint_by_samuel().judge_amalek_obedience(true, true)
    {
        Err(v) => v,
        Ok(_) => return BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, false),
    };

    let sons = [
        Candidate::new("Eliab", 195, false),
        Candidate::new("Abinadab", 188, false),
        Candidate::new("Shammah", 184, false),
        Candidate::new("David", 168, true),
    ];
    let david_chosen = choose_anointed_king(&sons).is_some_and(|c| c.name == "David");

    let david = Combatant {
        name: "David",
        stature_cm: 168,
        bronze_armor_shekels: 0,
        trusts_lord: true,
    };
    let goliath = Combatant {
        name: "Goliath",
        stature_cm: 297,
        bronze_armor_shekels: 5_000,
        trusts_lord: false,
    };
    let mut pouch = ShepherdPouch::gather_five_smooth_stones();
    let elah_won = pouch
        .sling_against(&david, &goliath)
        .is_ok_and(|v| v.victor == "David" && v.stones_used == 1 && v.stones_remaining == 4);

    let covenant = CovenantFriendship::david_and_jonathan();
    let en_gedi = spare_lords_anointed("Cave of En-gedi", "Skirt of Saul's robe", false);
    let hachilah = spare_lords_anointed("Hill of Hachilah", "Saul's spear and water cruse", false);
    let gilboa = fall_at_mount_gilboa(verdict.king);

    let passed = vow.lent_to_the_lord
        && three_to_eli
        && fourth_heard
        && call.calls_heard() == 4
        && !dagon.standing
        && !dagon.head_and_palms_intact
        && ark_returned
        && verdict.robe_torn_sign
        && david_chosen
        && david > goliath
        && elah_won
        && covenant.souls_knit
        && en_gedi.is_ok_and(|c| c.saul_spared)
        && hachilah.is_ok_and(|c| c.saul_spared)
        && gilboa.jonathan_slain
        && gilboa.throne_awaits_david;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn execute_verifies_first_samuel() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);
        amen!(witness.name, NAME);
    }

    #[test]
    fn ark_dagon_and_trespass_offerings() {
        let ark = ArkOfCovenant::capture_to_ashdod();
        let mut dagon = PhilistineIdol::dagon();
        ark.confront_idol(&mut dagon, 1);
        amen!(!dagon.standing);
        amen!(dagon.head_and_palms_intact);
        ark.confront_idol(&mut dagon, 2);
        amen!(!dagon.head_and_palms_intact);
        amen!(ark.return_to_israel(3).is_err());
    }

    #[test]
    fn saul_rejection_and_candidate_heart() {
        amen!(
            KingSaul::<Anointed>::anoint_by_samuel()
                .judge_amalek_obedience(false, false)
                .is_ok()
        );
        let v = KingSaul::<Anointed>::anoint_by_samuel()
            .judge_amalek_obedience(true, true)
            .unwrap_err();
        amen!(v.oracle.contains("obey is better than sacrifice"));
        let sons = [
            Candidate::new("Eliab", 198, false),
            Candidate::new("David", 168, true),
        ];
        let picked = choose_anointed_king(&sons).unwrap();
        amen!(picked.name, "David");
        amen!(picked.outward_appearance() < sons[0].outward_appearance());
    }

    #[test]
    fn combatant_ord_and_cave_mercy_edge_cases() {
        let fearful = Combatant {
            name: "Soldier",
            stature_cm: 180,
            bronze_armor_shekels: 500,
            trusts_lord: false,
        };
        let goliath = Combatant {
            name: "Goliath",
            stature_cm: 297,
            bronze_armor_shekels: 5_000,
            trusts_lord: false,
        };
        amen!(fearful < goliath);
        let mut pouch = ShepherdPouch::gather_five_smooth_stones();
        amen!(pouch.sling_against(&fearful, &goliath).is_err());
        amen!(pouch.stones_remaining(), 4);
        amen!(spare_lords_anointed("En-gedi", "Robe", true).is_err());
    }
}
