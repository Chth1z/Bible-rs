//! Genesis 50 — Burial in Machpelah, Providential Forgiveness, and Joseph's Bones Oath.
//!
//! Completes Genesis with Jacob's burial in Machpelah, the Genesis 50:20 combinator
//! transforming `Err(MeantForEvil)` into `Ok(MeantUntoGood)`, and Joseph's Exodus oath.

use bible_core::{AbrahamicPromise, JosephBonesPromise, Prophecy};

pub const CHAPTER: u8 = 50;
pub const TITLE: &str = "Meant Unto Good: Forgiveness and the Oath of Joseph's Bones";
pub const PATTERN: &str = "Providential Result Combinator (Err -> Ok) and Exodus Bones Oath";

/// Record of Jacob's embalming, mourning, and burial in Canaan (Genesis 50:2-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MachpelahBurial {
    pub patriarch: &'static str,
    pub embalming_days: u8,
    pub egyptian_mourning_days: u8,
    pub cave: &'static str,
}

impl MachpelahBurial {
    pub const fn lay_israel_to_rest() -> Self {
        Self {
            patriarch: "Israel",
            embalming_days: 40,
            egyptian_mourning_days: 70,
            cave: "Cave of the field of Machpelah",
        }
    }
}

/// Human malice intended against Joseph: "ye thought evil against me" (Genesis 50:20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeantForEvil {
    pub perpetrator: &'static str,
    pub intent: &'static str,
}

/// Divine providence overruling malice: "God meant it unto good" (Genesis 50:20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeantUntoGood {
    pub author: &'static str,
    pub overruled_from: &'static str,
    pub redeemed_intent: &'static str,
    pub purpose: &'static str,
}

/// Genesis 50:20 combinator: transforms `Err(MeantForEvil)` into `Ok(MeantUntoGood)`.
pub fn redeem_by_providence(
    event: Result<MeantUntoGood, MeantForEvil>,
) -> Result<MeantUntoGood, MeantForEvil> {
    event.or_else(|evil| {
        Ok(MeantUntoGood {
            author: "God",
            overruled_from: evil.perpetrator,
            redeemed_intent: evil.intent,
            purpose: "To save much people alive",
        })
    })
}

/// Joseph's final charge at age 110: embalmed in a coffin awaiting the Exodus (Gen 50:24-26).
#[derive(Debug, PartialEq, Eq)]
pub struct JosephBonesOath {
    pub age_at_death: u16,
    pub resting_place: &'static str,
    pub exodus_oath: Prophecy<AbrahamicPromise>,
}

impl JosephBonesOath {
    pub const fn swear_to_children_of_israel() -> Self {
        Self {
            age_at_death: 110,
            resting_place: "Coffin in Egypt",
            exodus_oath: Prophecy::issue(
                "Genesis 50:25",
                "God will surely visit you, and ye shall carry up my bones from hence",
            ),
        }
    }
}

/// Issues the cross-book `Prophecy<JosephBonesPromise>` carried out of Egypt in Exodus 13:19
/// and finally fulfilled by burial at Shechem in Joshua 24:32.
pub const fn issue_bones_promise() -> Prophecy<JosephBonesPromise> {
    Prophecy::issue(
        "Genesis 50:25",
        "Ye shall carry up my bones from hence into the promised land",
    )
}

pub fn execute() -> bool {
    let burial = MachpelahBurial::lay_israel_to_rest();
    let malice = Err(MeantForEvil {
        perpetrator: "Brothers",
        intent: "Sold into Egypt",
    });
    let redeemed = redeem_by_providence(malice);
    let oath = JosephBonesOath::swear_to_children_of_israel();

    burial.patriarch == "Israel"
        && burial.embalming_days == 40
        && burial.egyptian_mourning_days == 70
        && burial.cave == "Cave of the field of Machpelah"
        && matches!(
            redeemed,
            Ok(MeantUntoGood {
                author: "God",
                overruled_from: "Brothers",
                redeemed_intent: "Sold into Egypt",
                purpose: "To save much people alive",
            })
        )
        && oath.age_at_death == 110
        && oath.resting_place == "Coffin in Egypt"
        && oath.exodus_oath.issued_at == "Genesis 50:25"
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn genesis_closes_with_forgiveness_and_exodus_hope() {
        amen!(CHAPTER, 50);
        amen!(execute());
        let evil = Err(MeantForEvil {
            perpetrator: "Brothers",
            intent: "Betrayal",
        });
        let good = redeem_by_providence(evil).expect("God meant it unto good");
        amen!(good.author, "God");
        amen!(good.purpose, "To save much people alive");
    }
}
