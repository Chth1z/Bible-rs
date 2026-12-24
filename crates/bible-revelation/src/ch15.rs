//! Revelation 15: The Sea of Glass, Song of Moses and the Lamb, and Seven Golden Vials.
//!
//! - Models victors standing on the sea of glass mingled with fire (Rev 15:2).
//! - Unites Exodus 15 and the Lamb's victory in a dual-covenant hymn trait (Rev 15:3–4).
//! - Guards access to the smoke-filled heavenly temple until all 7 vials are fulfilled (Rev 15:8).

pub const CHAPTER: u8 = 15;
pub const TITLE: &str = "The Sea of Glass, Song of Moses and the Lamb, and Seven Golden Vials";
pub const PATTERN: &str =
    "Dual-covenant hymn trait, [GoldenVial; 7] angelic commission, and smoke-gated temple";

pub const LAST_PLAGUES_COUNT: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaOfGlass {
    pub mingled_with_fire: bool,
    pub victors_with_harps: usize,
}

impl SeaOfGlass {
    pub const fn behold(victors_with_harps: usize) -> Self {
        Self {
            mingled_with_fire: true,
            victors_with_harps,
        }
    }
}

/// Unites the Old Covenant deliverance song (Exodus 15) and the Song of the Lamb (Rev 15:3–4).
pub trait CovenantSong {
    fn old_covenant_anchor(&self) -> &'static str;
    fn new_covenant_anchor(&self) -> &'static str;
    fn refrain(&self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SongOfMosesAndLamb;

impl CovenantSong for SongOfMosesAndLamb {
    fn old_covenant_anchor(&self) -> &'static str {
        "Exodus 15:1"
    }

    fn new_covenant_anchor(&self) -> &'static str {
        "Revelation 15:3-4"
    }

    fn refrain(&self) -> &'static str {
        "Great and marvellous are thy works, Lord God Almighty; just and true are thy ways, thou King of saints"
    }
}

/// One of the seven golden vials full of the wrath of God given to the seven angels (Rev 15:7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoldenVial {
    pub angel_number: u8,
    pub filled_with_wrath: bool,
}

pub fn commission_seven_angels() -> [GoldenVial; LAST_PLAGUES_COUNT] {
    core::array::from_fn(|idx| GoldenVial {
        angel_number: (idx + 1) as u8,
        filled_with_wrath: true,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempleAccessError {
    FilledWithGlorySmoke { remaining_plagues: u8 },
}

/// Heavenly temple sealed by smoke from God's glory until all 7 plagues finish (Rev 15:5, 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeavenlyTemple {
    pub remaining_plagues: u8,
}

impl HeavenlyTemple {
    pub const fn open_with_seven_plagues() -> Self {
        Self {
            remaining_plagues: LAST_PLAGUES_COUNT as u8,
        }
    }

    pub fn try_enter(&self) -> Result<&'static str, TempleAccessError> {
        if self.remaining_plagues == 0 {
            Ok("Seven plagues fulfilled; temple access opened")
        } else {
            Err(TempleAccessError::FilledWithGlorySmoke {
                remaining_plagues: self.remaining_plagues,
            })
        }
    }

    pub fn complete_one_plague(&mut self) {
        self.remaining_plagues = self.remaining_plagues.saturating_sub(1);
    }
}

pub fn execute() -> bool {
    let sea = SeaOfGlass::behold(144_000);
    let song = SongOfMosesAndLamb;
    let vials = commission_seven_angels();
    let mut temple = HeavenlyTemple::open_with_seven_plagues();

    let locked_before = temple.try_enter().is_err();
    for vial in vials {
        if vial.filled_with_wrath {
            temple.complete_one_plague();
        }
    }

    sea.mingled_with_fire
        && sea.victors_with_harps == 144_000
        && song.old_covenant_anchor() == "Exodus 15:1"
        && song.refrain().contains("King of saints")
        && vials[6].angel_number == 7
        && locked_before
        && temple.try_enter().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temple_unlocks_only_after_all_seven_vials() {
        let mut temple = HeavenlyTemple::open_with_seven_plagues();
        for remaining in (1..=7u8).rev() {
            assert_eq!(
                temple.try_enter(),
                Err(TempleAccessError::FilledWithGlorySmoke {
                    remaining_plagues: remaining
                })
            );
            temple.complete_one_plague();
        }
        assert!(temple.try_enter().is_ok());
        assert_eq!(
            SongOfMosesAndLamb.new_covenant_anchor(),
            "Revelation 15:3-4"
        );
        assert!(execute());
    }
}
