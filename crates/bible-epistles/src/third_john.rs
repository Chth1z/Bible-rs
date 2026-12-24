//! # Book 64: 3 John (1 Chapter, 14 Verses)
//!
//! Epistle from the Elder to the well-beloved Gaius:
//! - **Vv. 1–4**: Soul prosperity benchmark and the Elder's greatest joy—children walking in truth.
//! - **Vv. 5–8**: Gaius's faithful hospitality toward traveling brethren and strangers, making him a
//!   fellowhelper to the truth.
//! - **Vv. 9–10**: Diotrephes's preeminence gatekeeping—four explicit charges blocking missionaries
//!   and casting hospitable believers out of the church.
//! - **V. 11**: Moral imitation imperative ("follow not that which is evil, but that which is good").
//! - **V. 12**: Demetrius's threefold good report (all men, the truth itself, and apostolic witness).
//! - **Vv. 13–14**: Peace benediction and greeting friends by name face to face.

use alloc::vec::Vec;

use bible_core::BookWitness;

pub const BOOK_ID: u8 = 64;
pub const NAME: &str = "3 John";
pub const CHAPTERS: u16 = 1;
pub const VERSES: u8 = 14;
pub const PATTERN: &str =
    "14-verse epistle / Gaius hospitality / Diotrephes gatekeeping / Demetrius 3-witness report";

/// 3 John 1:4 — Supreme pastoral joy.
pub const GREATEST_JOY: &str = "I have no greater joy than to hear that my children walk in truth.";

/// 3 John 1:11 — Canonical ethical filter between Gaius/Demetrius and Diotrephes.
pub const IMITATION_RULE: &str = "Beloved, follow not that which is evil, but that which is good.";

// --- Verses 1–4: Soul Prosperity & Walking in Truth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BelieverHealth {
    pub name: &'static str,
    pub soul_prosperity: u8,
    pub bodily_health_target: u8,
    pub walks_in_truth: bool,
}

impl BelieverHealth {
    /// 3 John 1:2 — Wishes outer prosperity proportionate to how the soul prospers.
    pub const fn bless_as_soul_prospers(name: &'static str, soul_prosperity: u8) -> Self {
        Self {
            name,
            soul_prosperity,
            bodily_health_target: soul_prosperity,
            walks_in_truth: true,
        }
    }

    pub const fn gives_elder_greatest_joy(&self) -> bool {
        self.walks_in_truth && self.soul_prosperity > 0
    }
}

// --- Verses 5–8: Gaius's Faithful Hospitality & Fellowhelpers to the Truth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TravelingMissionary {
    pub name: &'static str,
    pub went_forth_for_his_names_sake: bool,
    pub took_nothing_from_gentiles: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissionaryReception {
    pub host: &'static str,
    pub missionary: &'static str,
    pub fellowhelper_to_truth: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GaiusHospitality {
    pub host: &'static str,
    pub receives_brethren_and_strangers: bool,
}

impl GaiusHospitality {
    pub const GAIUS: Self = Self {
        host: "Gaius",
        receives_brethren_and_strangers: true,
    };

    /// 3 John 1:6–8 — Sending faithful workers forward after a godly sort makes us fellowhelpers.
    pub const fn bring_forward_godly(
        &self,
        worker: &TravelingMissionary,
    ) -> Result<MissionaryReception, &'static str> {
        if !worker.went_forth_for_his_names_sake || !worker.took_nothing_from_gentiles {
            return Err("3 John 1:7 - Worker does not match apostolic missionary standard");
        }
        Ok(MissionaryReception {
            host: self.host,
            missionary: worker.name,
            fellowhelper_to_truth: self.receives_brethren_and_strangers,
        })
    }
}

// --- Verses 9–10: Diotrephes's Preeminence Gatekeeping ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatekeepingOffense {
    LovesToHavePreeminence,
    ReceivesNotApostolicLetter,
    PratesMaliciousWords,
    ForbidsHospitalityAndCastsOut,
}

impl GatekeepingOffense {
    pub const ALL: [Self; 4] = [
        Self::LovesToHavePreeminence,
        Self::ReceivesNotApostolicLetter,
        Self::PratesMaliciousWords,
        Self::ForbidsHospitalityAndCastsOut,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatekeeperBlock {
    pub offender: &'static str,
    pub motive: GatekeepingOffense,
    pub expelled_from_church: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiotrephesGatekeeper {
    pub loves_preeminence: bool,
}

impl DiotrephesGatekeeper {
    pub const DIOTREPHES: Self = Self {
        loves_preeminence: true,
    };

    /// 3 John 1:9–10 — Preeminence-seeking leadership rejects traveling brethren and casts out hosts.
    pub const fn intercept_missionary(
        &self,
        _worker: &TravelingMissionary,
    ) -> Result<MissionaryReception, GatekeeperBlock> {
        Err(GatekeeperBlock {
            offender: "Diotrephes",
            motive: if self.loves_preeminence {
                GatekeepingOffense::LovesToHavePreeminence
            } else {
                GatekeepingOffense::ForbidsHospitalityAndCastsOut
            },
            expelled_from_church: true,
        })
    }
}

// --- Verses 11–12: Moral Imitation Rule & Demetrius's Threefold Good Report ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExampleKind {
    EvilLikeDiotrephes,
    GoodLikeGaiusAndDemetrius,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritualStanding {
    OfGod,
    HathNotSeenGod,
}

/// 3 John 1:11 — "He that doeth good is of God: but he that doeth evil hath not seen God."
pub const fn evaluate_imitation(example: ExampleKind) -> SpiritualStanding {
    match example {
        ExampleKind::GoodLikeGaiusAndDemetrius => SpiritualStanding::OfGod,
        ExampleKind::EvilLikeDiotrephes => SpiritualStanding::HathNotSeenGod,
    }
}

/// 3 John 1:12 — Demetrius attested by all men, by the truth itself, and by the Elder's record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoodReport {
    pub person: &'static str,
    pub attested_by_all_men: bool,
    pub attested_by_truth_itself: bool,
    pub attested_by_apostolic_witness: bool,
}

impl GoodReport {
    pub const DEMETRIUS: Self = Self {
        person: "Demetrius",
        attested_by_all_men: true,
        attested_by_truth_itself: true,
        attested_by_apostolic_witness: true,
    };

    pub const fn has_threefold_testimony(&self) -> bool {
        self.attested_by_all_men
            && self.attested_by_truth_itself
            && self.attested_by_apostolic_witness
    }
}

// --- Verses 13–14: Peace & Greeting Friends by Name ---

pub fn salute_friends_by_name(friends: &[&'static str]) -> Vec<&'static str> {
    friends.to_vec()
}

pub fn execute() -> BookWitness {
    let gaius_health = BelieverHealth::bless_as_soul_prospers("Gaius", 98);
    let intro_ok = gaius_health.bodily_health_target == gaius_health.soul_prosperity
        && gaius_health.gives_elder_greatest_joy()
        && GREATEST_JOY.contains("walk in truth")
        && VERSES == 14;

    let missionary = TravelingMissionary {
        name: "Demetrius",
        went_forth_for_his_names_sake: true,
        took_nothing_from_gentiles: true,
    };
    let reception = GaiusHospitality::GAIUS.bring_forward_godly(&missionary);
    let blocked = DiotrephesGatekeeper::DIOTREPHES.intercept_missionary(&missionary);
    let contrast_ok = reception.is_ok_and(|r| r.fellowhelper_to_truth && r.host == "Gaius")
        && blocked.is_err_and(|b| {
            b.offender == "Diotrephes"
                && b.motive == GatekeepingOffense::LovesToHavePreeminence
                && b.expelled_from_church
        })
        && GatekeepingOffense::ALL.len() == 4;

    let ethics_ok = evaluate_imitation(ExampleKind::GoodLikeGaiusAndDemetrius)
        == SpiritualStanding::OfGod
        && evaluate_imitation(ExampleKind::EvilLikeDiotrephes) == SpiritualStanding::HathNotSeenGod
        && GoodReport::DEMETRIUS.has_threefold_testimony()
        && IMITATION_RULE.contains("that which is good");

    let friends = salute_friends_by_name(&["Gaius", "Demetrius", "The Brethren"]);
    let closing_ok = friends == ["Gaius", "Demetrius", "The Brethren"];

    let passed = intro_ok && contrast_ok && ethics_ok && closing_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn third_john_witness_gaius_and_diotrephes_contrast() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, 1);

        let authentic_worker = TravelingMissionary {
            name: "Faithful Brother",
            went_forth_for_his_names_sake: true,
            took_nothing_from_gentiles: true,
        };
        let welcomed = GaiusHospitality::GAIUS
            .bring_forward_godly(&authentic_worker)
            .expect("Gaius welcomes faithful worker");
        amen!(welcomed.fellowhelper_to_truth);

        let rejected = DiotrephesGatekeeper::DIOTREPHES
            .intercept_missionary(&authentic_worker)
            .expect_err("Diotrephes blocks missionaries");
        amen!(rejected.offender, "Diotrephes");
        amen!(rejected.expelled_from_church);
    }

    #[test]
    fn demetrius_threefold_report_and_moral_imitation() {
        amen!(GoodReport::DEMETRIUS.has_threefold_testimony());

        let incomplete = GoodReport {
            person: "Unverified",
            attested_by_all_men: true,
            attested_by_truth_itself: false,
            attested_by_apostolic_witness: true,
        };
        amen!(!incomplete.has_threefold_testimony());

        let compromised_worker = TravelingMissionary {
            name: "Mercenary",
            went_forth_for_his_names_sake: false,
            took_nothing_from_gentiles: false,
        };
        amen!(
            GaiusHospitality::GAIUS
                .bring_forward_godly(&compromised_worker)
                .is_err()
        );

        amen!(
            evaluate_imitation(ExampleKind::GoodLikeGaiusAndDemetrius),
            SpiritualStanding::OfGod
        );
        amen!(
            evaluate_imitation(ExampleKind::EvilLikeDiotrephes),
            SpiritualStanding::HathNotSeenGod
        );
    }
}
