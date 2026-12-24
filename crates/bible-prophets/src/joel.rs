//! # Book 29: Joel (3 Chapters)
//!
//! - **Ch. 1**: Fourfold locust plague (`Palmerworm`, `Locust`, `Cankerworm`, `Caterpillar`)
//!   devouring field, vine, and fig tree down to zero harvest.
//! - **Ch. 2:1–27**: Trumpet blown in Zion, heart-rent solemn assembly (Joel 2:13), and exact
//!   restoration of every year eaten by the fourfold swarm with former and latter rain (Joel 2:25).
//! - **Ch. 2:28–32**: Universal outpouring of [`bible_core::HolySpirit`] on all flesh (sons,
//!   daughters, old men, young men, servants, handmaids), cosmic Day of the LORD signs, and
//!   deliverance for whosoever calls on the name of the LORD.
//! - **Ch. 3**: Valley of Jehoshaphat (Valley of Decision) and eternal Zion fountain.

use alloc::vec::Vec;

use bible_core::{BookWitness, HolySpirit, Prophecy};

pub const BOOK_ID: u8 = 29;
pub const NAME: &str = "Joel";
pub const CHAPTERS: u16 = 3;
pub const PATTERN: &str = "Fourfold locust devastation & exact year restoration / Spirit poured on all flesh / Day of the LORD";

/// Joel 2:13 — Genuine inward repentance over outward display.
pub const REND_YOUR_HEART: &str =
    "And rend your heart, and not your garments, and turn unto the LORD your God";

/// Joel 2:32 — Universal salvation promise cited in Acts 2:21 and Romans 10:13.
pub const WHOSOEVER_SHALL_CALL: &str =
    "Whosoever shall call on the name of the LORD shall be delivered";

/// Cross-testament prophecy marker fulfilled at Pentecost (Acts 2:16–21).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PentecostOutpouring;

/// Joel 2:28 — Issues the prophecy of the Spirit poured out upon all flesh.
pub const fn prophesy_spirit_outpouring() -> Prophecy<PentecostOutpouring> {
    Prophecy::issue(
        "Joel 2:28-32",
        "I will pour out my spirit upon all flesh; and your sons and your daughters shall prophesy",
    )
}

// --- Chapter 1 & Chapter 2:1–27: Fourfold Locust Plague & Exact Restoration ---

/// Joel 1:4, 2:25 — The four sequential waves of the devastating locust army.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocustWave {
    Palmerworm,
    Locust,
    Cankerworm,
    Caterpillar,
}

impl LocustWave {
    pub const ALL: [Self; 4] = [
        Self::Palmerworm,
        Self::Locust,
        Self::Cankerworm,
        Self::Caterpillar,
    ];

    pub const fn stage_number(self) -> u8 {
        match self {
            Self::Palmerworm => 1,
            Self::Locust => 2,
            Self::Cankerworm => 3,
            Self::Caterpillar => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepentanceMode {
    TornGarmentsOnly,
    RentHeart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolemnAssembly {
    pub reference: &'static str,
    pub trumpet_blown_in_zion: bool,
}

/// Joel 2:12–15 — Only a rent heart, never torn garments alone, convenes an accepted assembly.
pub const fn call_solemn_assembly(mode: RepentanceMode) -> Result<SolemnAssembly, &'static str> {
    match mode {
        RepentanceMode::RentHeart => Ok(SolemnAssembly {
            reference: "Joel 2:12-17",
            trumpet_blown_in_zion: true,
        }),
        RepentanceMode::TornGarmentsOnly => {
            Err("Joel 2:13 - Rend your heart, and not your garments")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaguedLand {
    pub wheat_sheaves: u32,
    pub new_wine_vats: u32,
    pub olive_oil_vats: u32,
    years_eaten: u32,
    waves_endured: Vec<LocustWave>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoredLand {
    pub years_restored: u32,
    pub wheat_sheaves: u32,
    pub new_wine_vats: u32,
    pub olive_oil_vats: u32,
    pub former_rain: bool,
    pub latter_rain: bool,
    pub never_ashamed: bool,
}

impl PlaguedLand {
    pub fn flourishing(wheat_sheaves: u32, new_wine_vats: u32, olive_oil_vats: u32) -> Self {
        Self {
            wheat_sheaves,
            new_wine_vats,
            olive_oil_vats,
            years_eaten: 0,
            waves_endured: Vec::new(),
        }
    }

    /// Joel 1:4 — Each successive wave consumes what the preceding wave left behind.
    pub fn endure_wave(&mut self, wave: LocustWave, years_lost: u32, crop_loss: u32) {
        self.wheat_sheaves = self.wheat_sheaves.saturating_sub(crop_loss);
        self.new_wine_vats = self.new_wine_vats.saturating_sub(crop_loss);
        self.olive_oil_vats = self.olive_oil_vats.saturating_sub(crop_loss);
        self.years_eaten = self.years_eaten.saturating_add(years_lost);
        self.waves_endured.push(wave);
    }

    pub fn years_eaten(&self) -> u32 {
        self.years_eaten
    }

    pub fn endured_all_four_waves(&self) -> bool {
        LocustWave::ALL
            .iter()
            .all(|w| self.waves_endured.contains(w))
    }

    /// Joel 2:23–26 — Restores the exact years devoured by the fourfold locust swarm.
    pub fn restore_years_eaten(self, assembly: &SolemnAssembly) -> RestoredLand {
        let restored = self.years_eaten;
        RestoredLand {
            years_restored: restored,
            wheat_sheaves: self
                .wheat_sheaves
                .saturating_add(restored.saturating_mul(100)),
            new_wine_vats: self
                .new_wine_vats
                .saturating_add(restored.saturating_mul(50)),
            olive_oil_vats: self
                .olive_oil_vats
                .saturating_add(restored.saturating_mul(50)),
            former_rain: assembly.trumpet_blown_in_zion,
            latter_rain: assembly.trumpet_blown_in_zion,
            never_ashamed: assembly.trumpet_blown_in_zion,
        }
    }
}

// --- Chapter 2:28–32: Outpouring of the Spirit on All Flesh & Day of the LORD ---

/// Joel 2:28–29 — Every age, gender, and social station receives the outpoured Spirit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFlesh {
    Sons,
    Daughters,
    OldMen,
    YoungMen,
    Servants,
    Handmaids,
}

impl AllFlesh {
    pub const ALL: [Self; 6] = [
        Self::Sons,
        Self::Daughters,
        Self::OldMen,
        Self::YoungMen,
        Self::Servants,
        Self::Handmaids,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiritGift {
    Prophesy,
    DreamDreams,
    SeeVisions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiritOutpouring {
    pub recipient: AllFlesh,
    pub gift: SpiritGift,
    pub reference: &'static str,
}

/// Joel 2:28–29 — Pours out the [`HolySpirit`] upon every category of all flesh without bias.
pub const fn pour_out_spirit(_spirit: &HolySpirit, recipient: AllFlesh) -> SpiritOutpouring {
    let gift = match recipient {
        AllFlesh::Sons | AllFlesh::Daughters | AllFlesh::Servants | AllFlesh::Handmaids => {
            SpiritGift::Prophesy
        }
        AllFlesh::OldMen => SpiritGift::DreamDreams,
        AllFlesh::YoungMen => SpiritGift::SeeVisions,
    };
    SpiritOutpouring {
        recipient,
        gift,
        reference: "Joel 2:28-29",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOfTheLord {
    pub sun_turned_darkness: bool,
    pub moon_turned_blood: bool,
    pub wonders_in_heaven_and_earth: bool,
}

impl DayOfTheLord {
    pub const fn great_and_terrible() -> Self {
        Self {
            sun_turned_darkness: true,
            moon_turned_blood: true,
            wonders_in_heaven_and_earth: true,
        }
    }

    pub const fn signs_complete(&self) -> bool {
        self.sun_turned_darkness && self.moon_turned_blood && self.wonders_in_heaven_and_earth
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZionDeliverance {
    pub caller: &'static str,
    pub mount: &'static str,
    pub reference: &'static str,
}

/// Joel 2:32 — Whosoever calls upon the name of the LORD finds deliverance in Mount Zion.
pub fn call_on_the_lord(
    caller: &'static str,
    calls_upon_name: bool,
) -> Result<ZionDeliverance, &'static str> {
    if !calls_upon_name {
        return Err("Joel 2:32 - Deliverance belongs to whosoever calls on the name of the LORD");
    }
    Ok(ZionDeliverance {
        caller,
        mount: "Mount Zion and Jerusalem",
        reference: "Joel 2:32",
    })
}

// --- Chapter 3: Valley of Decision & Fountain from the House of the LORD ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValleyOfDecision {
    pub nations_gathered: u32,
    pub harvest_is_ripe: bool,
    pub winepress_full: bool,
}

impl ValleyOfDecision {
    pub const fn put_in_the_sickle(&self) -> bool {
        self.nations_gathered > 0 && self.harvest_is_ripe && self.winepress_full
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZionFountain {
    pub mountains_drop_new_wine: bool,
    pub hills_flow_with_milk: bool,
    pub fountain_waters_shittim: bool,
    pub lord_dwells_in_zion: bool,
}

impl ZionFountain {
    pub const fn eternal_blessing() -> Self {
        Self {
            mountains_drop_new_wine: true,
            hills_flow_with_milk: true,
            fountain_waters_shittim: true,
            lord_dwells_in_zion: true,
        }
    }
}

pub fn execute() -> BookWitness {
    let mut land = PlaguedLand::flourishing(400, 200, 200);
    for (&wave, years) in LocustWave::ALL.iter().zip([1_u32, 2, 1, 3]) {
        land.endure_wave(wave, years, 100);
    }
    let devastated_ok =
        land.endured_all_four_waves() && land.wheat_sheaves == 0 && land.years_eaten() == 7;

    let garment_rejected = call_solemn_assembly(RepentanceMode::TornGarmentsOnly).is_err();
    let restored_ok = garment_rejected
        && call_solemn_assembly(RepentanceMode::RentHeart).is_ok_and(|a| {
            let restored = land.restore_years_eaten(&a);
            restored.years_restored == 7
                && restored.former_rain
                && restored.latter_rain
                && restored.never_ashamed
                && restored.wheat_sheaves == 700
        });

    let spirit = HolySpirit;
    let outpourings: Vec<SpiritOutpouring> = AllFlesh::ALL
        .iter()
        .map(|&r| pour_out_spirit(&spirit, r))
        .collect();
    let spirit_ok = outpourings.len() == 6
        && outpourings.iter().all(|o| o.reference == "Joel 2:28-29")
        && pour_out_spirit(&spirit, AllFlesh::Sons).gift == SpiritGift::Prophesy
        && pour_out_spirit(&spirit, AllFlesh::Daughters).gift == SpiritGift::Prophesy
        && pour_out_spirit(&spirit, AllFlesh::OldMen).gift == SpiritGift::DreamDreams
        && pour_out_spirit(&spirit, AllFlesh::YoungMen).gift == SpiritGift::SeeVisions;

    let pentecost = prophesy_spirit_outpouring().fulfill("Acts 2:16-21");
    let rescue_ok = DayOfTheLord::great_and_terrible().signs_complete()
        && pentecost.issued_at == "Joel 2:28-32"
        && call_on_the_lord("Refuser", false).is_err()
        && call_on_the_lord("Remnant", true).is_ok()
        && REND_YOUR_HEART.contains("heart")
        && WHOSOEVER_SHALL_CALL.contains("delivered");

    let valley = ValleyOfDecision {
        nations_gathered: 70,
        harvest_is_ripe: true,
        winepress_full: true,
    };
    let fountain = ZionFountain::eternal_blessing();
    let ch03_ok = valley.put_in_the_sickle()
        && fountain.mountains_drop_new_wine
        && fountain.hills_flow_with_milk
        && fountain.fountain_waters_shittim
        && fountain.lord_dwells_in_zion;

    let passed = devastated_ok && restored_ok && spirit_ok && rescue_ok && ch03_ok;
    BookWitness::verified(BOOK_ID, NAME, CHAPTERS, PATTERN, passed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn fourfold_locust_plague_and_exact_restoration() {
        let witness = execute();
        amen!(witness.passed);
        amen!(witness.id, BOOK_ID);
        amen!(witness.chapters_modeled, CHAPTERS);

        let mut field = PlaguedLand::flourishing(200, 120, 80);
        field.endure_wave(LocustWave::Palmerworm, 2, 50);
        field.endure_wave(LocustWave::Locust, 3, 50);
        field.endure_wave(LocustWave::Cankerworm, 1, 50);
        amen!(!field.endured_all_four_waves());
        field.endure_wave(LocustWave::Caterpillar, 4, 50);
        amen!(field.endured_all_four_waves());
        amen!(field.years_eaten(), 10);
        amen!(field.wheat_sheaves, 0);

        amen!(call_solemn_assembly(RepentanceMode::TornGarmentsOnly).is_err());
        let assembly =
            call_solemn_assembly(RepentanceMode::RentHeart).expect("rent heart accepted");
        let restored = field.restore_years_eaten(&assembly);
        amen!(restored.years_restored, 10);
        amen!(restored.former_rain);
        amen!(restored.latter_rain);
        amen!(restored.never_ashamed);
    }

    #[test]
    fn spirit_on_all_flesh_and_day_of_the_lord() {
        let spirit = HolySpirit;
        amen!(
            pour_out_spirit(&spirit, AllFlesh::Sons).gift,
            SpiritGift::Prophesy
        );
        amen!(
            pour_out_spirit(&spirit, AllFlesh::Daughters).gift,
            SpiritGift::Prophesy
        );
        amen!(
            pour_out_spirit(&spirit, AllFlesh::OldMen).gift,
            SpiritGift::DreamDreams
        );
        amen!(
            pour_out_spirit(&spirit, AllFlesh::YoungMen).gift,
            SpiritGift::SeeVisions
        );
        amen!(
            pour_out_spirit(&spirit, AllFlesh::Servants).gift,
            SpiritGift::Prophesy
        );
        amen!(
            pour_out_spirit(&spirit, AllFlesh::Handmaids).gift,
            SpiritGift::Prophesy
        );

        amen!(DayOfTheLord::great_and_terrible().signs_complete());
        amen!(call_on_the_lord("Silent", false).is_err());
        let delivered = call_on_the_lord("Supplicant", true).expect("whosoever calls is saved");
        amen!(delivered.reference, "Joel 2:32");

        let unripe = ValleyOfDecision {
            nations_gathered: 10,
            harvest_is_ripe: false,
            winepress_full: false,
        };
        amen!(!unripe.put_in_the_sickle());
        amen!(LocustWave::Caterpillar.stage_number(), 4);
    }
}
