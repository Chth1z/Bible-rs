//! Genesis Chapter 6 — Corruption of Earth and the Blueprint of the Ark.
//!
//! Models the antediluvian corruption threshold (Nephilim and continual evil), Noah finding
//! grace in the eyes of the LORD, and the compile-time `const` Ark dimensions `(300, 50, 30)`.

pub const CHAPTER: u8 = 6;
pub const TITLE: &str = "Corruption of Earth and the Blueprint of the Ark";
pub const PATTERN: &str = "Const-generic ArkBlueprint<300, 50, 30> + moral corruption threshold";

/// Genesis 6:3 — "Yet his days shall be an hundred and twenty years."
pub const RESPITE_YEARS: u16 = 120;

/// Genesis 6:15 — Exact cubit specifications commanded to Noah.
pub const ARK_LENGTH: u32 = 300;
pub const ARK_BREADTH: u32 = 50;
pub const ARK_HEIGHT: u32 = 30;
pub const ARK_DIMENSIONS: (u32, u32, u32) = (ARK_LENGTH, ARK_BREADTH, ARK_HEIGHT);

/// Moral diagnosis of a human heart or generation (Genesis 6:5, 6:9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartImagination {
    OnlyEvilContinually,
    JustAndWalksWithGod,
}

/// Audit of earth's condition in the days before the Flood (Genesis 6:4–12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AntediluvianAudit {
    pub nephilim_on_earth: bool,
    pub violence_severity: u8,
    pub heart: HeartImagination,
}

/// Divine judicial response to an [`AntediluvianAudit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivineVerdict {
    DecreeDeluge,
    FoundGraceInEyesOfLord,
}

/// Genesis 6:5–9 — Evaluates whether a generation falls under judgment or finds grace.
pub const fn judge_generation(audit: &AntediluvianAudit) -> DivineVerdict {
    match audit.heart {
        HeartImagination::JustAndWalksWithGod
            if !audit.nephilim_on_earth && audit.violence_severity == 0 =>
        {
            DivineVerdict::FoundGraceInEyesOfLord
        }
        _ => DivineVerdict::DecreeDeluge,
    }
}

/// Compile-time Ark blueprint parameterized by `(Length, Breadth, Height)` in cubits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArkBlueprint<const L: u32, const W: u32, const H: u32> {
    pub timber: &'static str,
    pub pitched_within_and_without: bool,
    pub stories: u8,
    pub window_cubits: u8,
    pub door_in_side: bool,
}

impl<const L: u32, const W: u32, const H: u32> ArkBlueprint<L, W, H> {
    pub const fn dimensions(&self) -> (u32, u32, u32) {
        (L, W, H)
    }

    pub const fn volume_cubic_cubits(&self) -> u32 {
        L * W * H
    }

    pub const fn deck_area_sq_cubits(&self) -> u32 {
        L * W * (self.stories as u32)
    }
}

/// Genesis 6:14–16 — The canonical gopher-wood Ark specification.
pub const NOAH_ARK: ArkBlueprint<ARK_LENGTH, ARK_BREADTH, ARK_HEIGHT> = ArkBlueprint {
    timber: "gopher wood",
    pitched_within_and_without: true,
    stories: 3,
    window_cubits: 1,
    door_in_side: true,
};

/// Genesis 6:18, 22 — Noah's covenant household (8 souls) obeying every specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltArk {
    pub spec: ArkBlueprint<ARK_LENGTH, ARK_BREADTH, ARK_HEIGHT>,
    pub covenant_souls: u8,
    pub all_commanded_done: bool,
}

impl BuiltArk {
    pub const fn construct_by_obedience() -> Self {
        Self {
            spec: NOAH_ARK,
            covenant_souls: 8,
            all_commanded_done: true,
        }
    }
}

/// Verifies earth's corruption verdict, Noah finding grace, and the `(300, 50, 30)` Ark specs.
pub fn execute() -> bool {
    let corrupt_world = AntediluvianAudit {
        nephilim_on_earth: true,
        violence_severity: 100,
        heart: HeartImagination::OnlyEvilContinually,
    };
    let noah = AntediluvianAudit {
        nephilim_on_earth: false,
        violence_severity: 0,
        heart: HeartImagination::JustAndWalksWithGod,
    };
    let ark = BuiltArk::construct_by_obedience();

    judge_generation(&corrupt_world) == DivineVerdict::DecreeDeluge
        && judge_generation(&noah) == DivineVerdict::FoundGraceInEyesOfLord
        && ark.spec.dimensions() == (300, 50, 30)
        && ark.spec.volume_cubic_cubits() == 450_000
        && ark.spec.deck_area_sq_cubits() == 45_000
        && ark.spec.pitched_within_and_without
        && ark.covenant_souls == 8
        && ark.all_commanded_done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corruption_threshold_grace_and_const_ark_blueprint() {
        assert_eq!(CHAPTER, 6);
        assert!(execute());
        assert_eq!(ARK_DIMENSIONS, (300, 50, 30));
        assert_eq!(RESPITE_YEARS, 120);
        let ark = NOAH_ARK;
        assert_eq!(ark.timber, "gopher wood");
        assert_eq!(ark.stories, 3);
        assert!(ark.door_in_side);
    }
}
