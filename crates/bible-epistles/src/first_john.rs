//! # Book 62: 1 John (5 Chapters)
//!
//! - **Ch. 1**: Eyewitness proclamation of the Word of Life; "God is light, and in him is no
//!   darkness at all" (`DARKNESS_LEVEL == 0`); fellowship in the light vs. walking in darkness;
//!   confessing sins so God is faithful and just to forgive and cleanse.
//! - **Ch. 2**: Jesus Christ the Righteous as our Advocate and propitiation; obedience and brotherly
//!   love tests; overcoming the world's threefold lust (flesh, eyes, pride of life).
//! - **Ch. 3**: Adopted children of God; loving not in word only, but in deed and in truth.
//! - **Ch. 4**: Testing the spirits (`confesses_christ_in_flesh`); "God is love" and perfect love
//!   casting out all tormenting fear (1 John 4:18); loving unseen God requires loving seen brother.
//! - **Ch. 5**: Faith overcoming the world; three agreeing witnesses (Spirit, Water, Blood);
//!   explicit eternal life assurance ("He that hath the Son hath life", 1 John 5:12–13).

use bible_core::{BookWitness, Human, Salvation, Sin, SinlessLamb};

pub const BOOK_ID: u8 = 62;
pub const NAME: &str = "1 John";
pub const CHAPTERS: u16 = 5;
pub const PATTERN: &str = "God is Light (zero darkness) / Sin confession cleansing / Testing spirits / Perfect love casts out fear";

/// 1 John 1:5 — Foundational apostolic message.
pub const GOD_IS_LIGHT: &str = "God is light, and in him is no darkness at all.";

/// 1 John 4:8, 16 — Essence of divine love.
pub const GOD_IS_LOVE: &str = "God is love.";

/// 1 John 5:13 — Purpose statement of the epistle.
pub const ASSURANCE_PURPOSE: &str = "That ye may know that ye have eternal life.";

// --- Ch. 1: God Is Light, Walking in Light, & Faithful Confession Cleansing ---

/// 1 John 1:5 — Unalloyed divine light with compile-time zero darkness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivineLight;

impl DivineLight {
    pub const DARKNESS_LEVEL: u8 = 0;

    pub const fn is_pure_light(&self) -> bool {
        Self::DARKNESS_LEVEL == 0
    }

    pub const fn darkness_measure(&self) -> u8 {
        Self::DARKNESS_LEVEL
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkSphere {
    InTheLight,
    InDarkness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FellowshipError {
    WalkingInLie,
    SelfDeceivedDenyingSin,
}

/// 1 John 1:6–7 — Claiming fellowship while walking in darkness is a lie; walking in light cleanses.
pub const fn verify_fellowship(
    claims_fellowship: bool,
    walk: WalkSphere,
) -> Result<&'static str, FellowshipError> {
    match (claims_fellowship, walk) {
        (true, WalkSphere::InTheLight) => {
            Ok("1 John 1:7 - We have fellowship one with another, and the blood cleanseth us")
        }
        _ => Err(FellowshipError::WalkingInLie),
    }
}

/// 1 John 2:1 — Jesus Christ the Righteous, our sinless Advocate with the Father.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RighteousAdvocate;

impl SinlessLamb for RighteousAdvocate {
    fn is_sinless(&self) -> bool {
        true
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ForgivenessReceipt {
    pub believer: &'static str,
    pub salvation: Salvation,
    pub faithful_and_just: bool,
    pub cleansed_from_all_unrighteousness: bool,
}

/// 1 John 1:8–10 — Denying sin deceives oneself; confessing sins yields faithful forgiveness.
pub fn confess_sins(
    human: &mut Human,
    claims_no_sin: bool,
) -> Result<ForgivenessReceipt, FellowshipError> {
    if claims_no_sin {
        return Err(FellowshipError::SelfDeceivedDenyingSin);
    }
    let confessed_sins: alloc::vec::Vec<Sin> = human.surrender_sins();
    let salvation = Salvation::from_atonement(RighteousAdvocate, confessed_sins);
    Ok(ForgivenessReceipt {
        believer: human.name,
        salvation,
        faithful_and_just: true,
        cleansed_from_all_unrighteousness: true,
    })
}

// --- Ch. 2–3: Three Worldly Lusts Passing Away & Love in Deed and Truth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldlyLust {
    LustOfTheFlesh,
    LustOfTheEyes,
    PrideOfLife,
}

impl WorldlyLust {
    pub const ALL: [Self; 3] = [Self::LustOfTheFlesh, Self::LustOfTheEyes, Self::PrideOfLife];

    /// 1 John 2:16–17 — None of these are of the Father; the world and its lust pass away.
    pub const fn is_of_the_father(self) -> bool {
        false
    }

    pub const fn abides_forever(self) -> bool {
        false
    }
}

/// 1 John 3:18 — Love must not be in word or tongue alone, but in deed and in truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrotherlyLove {
    pub in_word: bool,
    pub in_deed: bool,
    pub in_truth: bool,
}

impl BrotherlyLove {
    pub const fn is_genuine(&self) -> bool {
        self.in_deed && self.in_truth
    }
}

// --- Ch. 4: Testing the Spirits & Perfect Love Casting Out Fear ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiritClaim {
    pub speaker: &'static str,
    pub confesses_christ_in_flesh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritOrigin {
    OfGod,
    SpiritOfAntichrist,
}

/// 1 John 4:1–3 — Try the spirits whether they are of God by the Incarnation confession.
pub const fn test_spirit(claim: &SpiritClaim) -> SpiritOrigin {
    if claim.confesses_christ_in_flesh {
        SpiritOrigin::OfGod
    } else {
        SpiritOrigin::SpiritOfAntichrist
    }
}

/// 1 John 4:18 — "There is no fear in love; but perfect love casteth out fear."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeartLoveState {
    pub love_maturity: u8,
    pub tormenting_fear: u8,
}

impl HeartLoveState {
    pub const fn new_believer(initial_fear: u8) -> Self {
        Self {
            love_maturity: 0,
            tormenting_fear: initial_fear,
        }
    }

    /// Grows love toward perfection (100); perfect love reduces tormenting fear to 0.
    pub fn mature_in_love(&mut self, growth: u8) {
        self.love_maturity = self.love_maturity.saturating_add(growth).min(100);
        if self.love_maturity == 100 {
            self.tormenting_fear = 0;
        } else {
            self.tormenting_fear = self.tormenting_fear.saturating_sub(growth);
        }
    }

    pub const fn fear_cast_out(&self) -> bool {
        self.love_maturity == 100 && self.tormenting_fear == 0
    }
}

/// 1 John 4:20 — Cannot claim to love the unseen God while hating a seen brother.
pub const fn verify_love_of_god(
    claims_to_love_god: bool,
    hates_brother: bool,
) -> Result<&'static str, &'static str> {
    if !claims_to_love_god || hates_brother {
        return Err(
            "1 John 4:20 - He that loveth not his brother whom he hath seen cannot love God",
        );
    }
    Ok("1 John 4:21 - He who loveth God loveth his brother also")
}

// --- Ch. 5: Three Agreeing Witnesses & Eternal Life Assurance ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EarthlyWitness {
    TheSpirit,
    TheWater,
    TheBlood,
}

impl EarthlyWitness {
    pub const ALL: [Self; 3] = [Self::TheSpirit, Self::TheWater, Self::TheBlood];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EternalLifeAssurance {
    pub has_the_son: bool,
    pub has_eternal_life: bool,
    pub overcomes_the_world: bool,
}

/// 1 John 5:4, 12–13 — "He that hath the Son hath life; and he that hath not the Son hath not life."
pub const fn check_eternal_life(has_the_son: bool) -> EternalLifeAssurance {
    EternalLifeAssurance {
        has_the_son,
        has_eternal_life: has_the_son,
        overcomes_the_world: has_the_son,
    }
}

pub fn execute() -> BookWitness {
    let light = DivineLight;
    let mut penitent = Human::from_dust("Believer");
    penitent.commit_sin("1 John 1:9", "Confessed transgression");
    let denied = confess_sins(&mut penitent, true);
    let forgiven = confess_sins(&mut penitent, false);
    let ch1_ok = light.is_pure_light()
        && light.darkness_measure() == 0
        && verify_fellowship(true, WalkSphere::InTheLight).is_ok()
        && verify_fellowship(true, WalkSphere::InDarkness) == Err(FellowshipError::WalkingInLie)
        && denied == Err(FellowshipError::SelfDeceivedDenyingSin)
        && forgiven.is_ok_and(|r| {
            r.faithful_and_just
                && r.cleansed_from_all_unrighteousness
                && r.salvation.sins_forgiven() == 1
        })
        && !penitent.is_sinful()
        && GOD_IS_LIGHT.contains("no darkness");

    let ch2_3_ok = WorldlyLust::ALL.len() == 3
        && WorldlyLust::ALL
            .iter()
            .all(|&l| !l.is_of_the_father() && !l.abides_forever())
        && BrotherlyLove {
            in_word: true,
            in_deed: true,
            in_truth: true,
        }
        .is_genuine()
        && !BrotherlyLove {
            in_word: true,
            in_deed: false,
            in_truth: false,
        }
        .is_genuine();

    let true_prophet = SpiritClaim {
        speaker: "Apostolic Witness",
        confesses_christ_in_flesh: true,
    };
    let docetist = SpiritClaim {
        speaker: "False Spirit",
        confesses_christ_in_flesh: false,
    };
    let mut heart = HeartLoveState::new_believer(80);
    heart.mature_in_love(100);
    let ch4_ok = test_spirit(&true_prophet) == SpiritOrigin::OfGod
        && test_spirit(&docetist) == SpiritOrigin::SpiritOfAntichrist
        && heart.fear_cast_out()
        && verify_love_of_god(true, false).is_ok()
        && verify_love_of_god(true, true).is_err()
        && GOD_IS_LOVE.contains("love");

    let with_son = check_eternal_life(true);
    let without_son = check_eternal_life(false);
    let ch5_ok = EarthlyWitness::ALL.len() == 3
        && with_son.has_eternal_life
        && with_son.overcomes_the_world
        && !without_son.has_eternal_life
        && ASSURANCE_PURPOSE.contains("eternal life");

    let passed = ch1_ok && ch2_3_ok && ch4_ok && ch5_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn first_john_witness_light_and_confession() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        amen!(DivineLight.darkness_measure(), 0);
        amen!(verify_fellowship(false, WalkSphere::InTheLight).is_err());

        let mut sinner = Human::from_dust("Thomas");
        sinner.commit_sin("1 John 1:9", "Unrighteousness");
        amen!(confess_sins(&mut sinner, true).is_err());
        amen!(sinner.is_sinful());

        let receipt = confess_sins(&mut sinner, false).expect("faithful and just to forgive");
        amen!(receipt.salvation.sins_forgiven(), 1);
        amen!(receipt.cleansed_from_all_unrighteousness);
        amen!(!sinner.is_sinful());
    }

    #[test]
    fn testing_spirits_perfect_love_and_eternal_life() {
        let orthodox = SpiritClaim {
            speaker: "Elder",
            confesses_christ_in_flesh: true,
        };
        let deceiver = SpiritClaim {
            speaker: "Deceiver",
            confesses_christ_in_flesh: false,
        };
        amen!(test_spirit(&orthodox), SpiritOrigin::OfGod);
        amen!(test_spirit(&deceiver), SpiritOrigin::SpiritOfAntichrist);

        let mut heart = HeartLoveState::new_believer(95);
        heart.mature_in_love(40);
        amen!(!heart.fear_cast_out());
        amen!(heart.tormenting_fear, 55);
        heart.mature_in_love(60);
        amen!(heart.fear_cast_out());
        amen!(heart.tormenting_fear, 0);

        amen!(check_eternal_life(true).has_eternal_life);
        amen!(!check_eternal_life(false).has_eternal_life);
    }
}
