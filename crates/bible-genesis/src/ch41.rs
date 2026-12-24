//! Genesis 41 — Pharaoh's Twin Dreams and Joseph's Promotion to Vizier.
//!
//! Models doubled dream confirmation (7 fat/lean kine & 7 full/thin ears), typestate
//! elevation from `Prisoner` to `Vizier(&mut Egypt)` in one day, and a 20% grain reserve.

pub const CHAPTER: u8 = 41;
pub const TITLE: &str = "Pharaoh's Twin Dreams: From Prisoner to Vizier in One Day";
pub const PATTERN: &str = "Typestate Promotion, Exclusive &mut Realm Borrow, and 20% Reserve";

/// Pharaoh's doubled dream signifying one unified decree of God (Genesis 41:1-7, 25-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwinDreams {
    pub fat_kine: u8,
    pub lean_kine: u8,
    pub full_ears: u8,
    pub thin_ears: u8,
}

impl TwinDreams {
    pub const fn pharaoh_vision() -> Self {
        Self {
            fat_kine: 7,
            lean_kine: 7,
            full_ears: 7,
            thin_ears: 7,
        }
    }

    /// Doubled because the thing is established by God (Genesis 41:32).
    pub const fn is_established(&self) -> bool {
        self.fat_kine == 7 && self.full_ears == 7 && self.lean_kine == 7 && self.thin_ears == 7
    }
}

/// Economic storehouse of Egypt placed under exclusive stewardship.
#[derive(Debug, PartialEq, Eq)]
pub struct Egypt {
    pub annual_plenty_harvest: u32,
    pub granary_reserve: u32,
    pub people_sustained: bool,
}

impl Egypt {
    pub const fn new(annual_plenty_harvest: u32) -> Self {
        Self {
            annual_plenty_harvest,
            granary_reserve: 0,
            people_sustained: false,
        }
    }
}

/// Typestates for Joseph's one-day elevation from dungeon to vizier (Genesis 41:14, 40-45).
#[derive(Debug, PartialEq, Eq)]
pub struct Prisoner {
    pub name: &'static str,
    pub years_forgotten: u8,
}

#[derive(Debug)]
pub struct Vizier<'a> {
    pub name: &'static str,
    pub egyptian_name: &'static str,
    pub realm: &'a mut Egypt,
}

impl Prisoner {
    /// Consumes `Prisoner` by value and elevates him to `Vizier(&mut Egypt)` in one day.
    pub fn promote_in_one_day<'a>(
        self,
        dreams: &TwinDreams,
        egypt: &'a mut Egypt,
    ) -> Option<Vizier<'a>> {
        if dreams.is_established() && self.years_forgotten >= 2 {
            Some(Vizier {
                name: self.name,
                egyptian_name: "Zaphnath-paaneah",
                realm: egypt,
            })
        } else {
            None
        }
    }
}

impl Vizier<'_> {
    /// Collect a fifth part (20%) of the land during each year of plenty (Genesis 41:34).
    pub fn gather_fifth_part(&mut self, years: u8) {
        let fifth = self.realm.annual_plenty_harvest / 5;
        let collected = fifth.saturating_mul(u32::from(years));
        self.realm.granary_reserve = self.realm.granary_reserve.saturating_add(collected);
    }

    /// Open storehouses across the famine years, returning `Ok(surplus)` or `Err(shortfall)`.
    pub fn sustain_famine(&mut self, years: u8, annual_consumption: u32) -> Result<u32, u32> {
        let total_need = annual_consumption.saturating_mul(u32::from(years));
        if self.realm.granary_reserve >= total_need {
            self.realm.granary_reserve -= total_need;
            self.realm.people_sustained = true;
            Ok(self.realm.granary_reserve)
        } else {
            Err(total_need - self.realm.granary_reserve)
        }
    }
}

pub fn execute() -> bool {
    let dreams = TwinDreams::pharaoh_vision();
    let mut egypt = Egypt::new(500);
    let prisoner = Prisoner {
        name: "Joseph",
        years_forgotten: 2,
    };
    let Some(mut vizier) = prisoner.promote_in_one_day(&dreams, &mut egypt) else {
        return false;
    };
    vizier.gather_fifth_part(dreams.fat_kine);
    let stored = vizier.realm.granary_reserve;
    let balance = vizier.sustain_famine(dreams.lean_kine, 100);

    vizier.name == "Joseph"
        && vizier.egyptian_name == "Zaphnath-paaneah"
        && stored == 700
        && balance == Ok(0)
        && vizier.realm.people_sustained
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn twin_dreams_promote_joseph_and_balance_famine() {
        amen!(CHAPTER, 41);
        amen!(execute());
        let dreams = TwinDreams::pharaoh_vision();
        let mut egypt = Egypt::new(100);
        let mut vizier = Prisoner {
            name: "Joseph",
            years_forgotten: 2,
        }
        .promote_in_one_day(&dreams, &mut egypt)
        .expect("promoted");
        amen!(vizier.sustain_famine(7, 20), Err(140));
    }
}
