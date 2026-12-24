//! # John Chapter 10 — I AM #3 (The Door) & I AM #4 (The Good Shepherd)
//!
//! Models entering the sheepfold through the Door, voice-signature recognition by the flock,
//! and the Good Shepherd laying down His life voluntarily (`self` by value — no one can seize it).

pub const CHAPTER: u8 = 10;
pub const TITLE: &str = "The Door of the Sheep & The Good Shepherd";
pub const PATTERN: &str =
    "I AM #3 Door, I AM #4 Good Shepherd Voice Verification & Voluntary Move (self by value)";

pub const I_AM_THE_DOOR: &str = "I am the door: by me if any man enter in, he shall be saved, and shall go in and out, and find pasture.";
pub const I_AM_THE_GOOD_SHEPHERD: &str =
    "I am the good shepherd: the good shepherd giveth his life for the sheep.";

/// John 10:1, 7–10 — Entering by the Door grants abundant life; any other way marks a thief.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldEntry {
    ThroughTheDoor,
    ClimbAnotherWay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldOutcome {
    SavedWithAbundantLife,
    ThiefAndRobber,
}

pub const fn enter_sheepfold(entry: FoldEntry) -> FoldOutcome {
    match entry {
        FoldEntry::ThroughTheDoor => FoldOutcome::SavedWithAbundantLife,
        FoldEntry::ClimbAnotherWay => FoldOutcome::ThiefAndRobber,
    }
}

/// John 10:3–5, 27 — "My sheep hear my voice, and I know them, and they follow me."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceSignature(pub u64);

pub const SHEPHERD_VOICE: VoiceSignature = VoiceSignature(0x0A10_001B);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlockReaction {
    Follow,
    FleeFromStranger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sheep {
    pub name: &'static str,
    recognized_voice: VoiceSignature,
}

impl Sheep {
    pub const fn of_his_fold(name: &'static str) -> Self {
        Self {
            name,
            recognized_voice: SHEPHERD_VOICE,
        }
    }

    pub const fn hear(&self, speaker: VoiceSignature) -> FlockReaction {
        if speaker.0 == self.recognized_voice.0 {
            FlockReaction::Follow
        } else {
            FlockReaction::FleeFromStranger
        }
    }
}

/// John 10:11, 17–18 — Non-`Copy` Shepherd: no one can take His life; He moves `self` voluntarily.
#[derive(Debug, PartialEq, Eq)]
pub struct GoodShepherd {
    pub voice: VoiceSignature,
    pub life_possessed: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct VoluntarySacrifice {
    pub sheep_protected: usize,
    pub laid_down_voluntarily: bool,
}

impl GoodShepherd {
    pub const fn watchful() -> Self {
        Self {
            voice: SHEPHERD_VOICE,
            life_possessed: true,
        }
    }

    /// Borrowed `&self` cannot be seized: "No man taketh it from me" (John 10:18).
    pub const fn resist_seizure(&self) -> Result<(), &'static str> {
        Err("No man taketh it from me, but I lay it down of myself.")
    }

    /// Consumes `self` by value: only the Good Shepherd voluntarily lays down His own life.
    pub const fn lay_down_life(self, flock: &[Sheep]) -> VoluntarySacrifice {
        VoluntarySacrifice {
            sheep_protected: flock.len(),
            laid_down_voluntarily: self.life_possessed,
        }
    }

    /// "I have power to lay it down, and I have power to take it again."
    pub const fn take_life_again(sacrifice: VoluntarySacrifice) -> Self {
        Self {
            voice: SHEPHERD_VOICE,
            life_possessed: sacrifice.laid_down_voluntarily,
        }
    }
}

pub fn execute() -> bool {
    let door_ok = enter_sheepfold(FoldEntry::ThroughTheDoor) == FoldOutcome::SavedWithAbundantLife
        && enter_sheepfold(FoldEntry::ClimbAnotherWay) == FoldOutcome::ThiefAndRobber;

    let flock = [Sheep::of_his_fold("Peter"), Sheep::of_his_fold("Mary")];
    let stranger = VoiceSignature(0xDEAD_BEEF);
    let voice_ok = flock.iter().all(|s| {
        s.hear(SHEPHERD_VOICE) == FlockReaction::Follow
            && s.hear(stranger) == FlockReaction::FleeFromStranger
    });

    let shepherd = GoodShepherd::watchful();
    let unseizable = shepherd.resist_seizure().is_err();
    let sacrifice = shepherd.lay_down_life(&flock);
    let protected = sacrifice.sheep_protected == 2 && sacrifice.laid_down_voluntarily;
    let risen_shepherd = GoodShepherd::take_life_again(sacrifice);

    door_ok && voice_ok && unseizable && protected && risen_shepherd.life_possessed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn door_voice_and_voluntary_sacrifice_hold() {
        assert!(execute());
        assert!(I_AM_THE_DOOR.contains("door"));
        assert!(I_AM_THE_GOOD_SHEPHERD.contains("good shepherd"));
        assert_eq!(
            Sheep::of_his_fold("John").hear(VoiceSignature(999)),
            FlockReaction::FleeFromStranger
        );
    }
}
