//! # John Chapter 13 — Foot Washing, the Betrayal Sop & the New Commandment
//!
//! Models hierarchy inversion via [`ServantLeadership`] where [`Master`] washes each
//! [`Disciple`]'s feet, Judas's irreversible typestate transition from [`AtTable`] into
//! [`Night`] upon taking the [`DippedSop`], and the reciprocal [`AgapeLove`] commandment.

pub const CHAPTER: u8 = 13;
pub const TITLE: &str = "Foot Washing, the Betrayal Sop, and the New Commandment";
pub const PATTERN: &str =
    "Trait Inversion (Master Serves Disciple), Typestate (AtTable -> Night) & Agape Trait";
pub const NEW_COMMANDMENT: &str = "Love one another; as I have loved you";

#[derive(Debug, PartialEq, Eq)]
pub struct Disciple {
    pub name: &'static str,
    pub feet_washed: bool,
    pub heart_clean: bool,
}

impl Disciple {
    pub const fn new(name: &'static str, heart_clean: bool) -> Self {
        Self {
            name,
            feet_washed: false,
            heart_clean,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TowelAndBasin {
    pub water_poured: bool,
}

/// John 13:13–15 — The Master and Lord inverts rank by washing His disciples' feet.
pub trait ServantLeadership {
    fn wash_feet(&self, basin: &TowelAndBasin, disciple: &mut Disciple);
}

#[derive(Debug, PartialEq, Eq)]
pub struct Master {
    pub title: &'static str,
}

impl Master {
    pub const fn lord_and_master() -> Self {
        Self {
            title: "Master and Lord",
        }
    }

    pub fn wash_all(&self, basin: &TowelAndBasin, disciples: &mut [Disciple]) {
        for disciple in disciples {
            self.wash_feet(basin, disciple);
        }
    }
}

impl ServantLeadership for Master {
    fn wash_feet(&self, basin: &TowelAndBasin, disciple: &mut Disciple) {
        if basin.water_poured {
            disciple.feet_washed = true;
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AtTable;

#[derive(Debug, PartialEq, Eq)]
pub struct Night {
    pub sop_received: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DippedSop;

/// Typestate transition for Judas Iscariot (John 13:26–30): `AtTable` -> `Night`.
#[derive(Debug, PartialEq, Eq)]
pub struct Judas<State> {
    pub name: &'static str,
    pub state: State,
}

impl Judas<AtTable> {
    pub const fn seated() -> Self {
        Self {
            name: "Judas Iscariot",
            state: AtTable,
        }
    }

    /// John 13:30 — "Having received the sop, he went immediately out: and it was night."
    #[must_use]
    pub const fn receive_sop_and_depart(self, _sop: DippedSop) -> Judas<Night> {
        Judas {
            name: self.name,
            state: Night { sop_received: true },
        }
    }
}

impl Judas<Night> {
    pub const fn is_in_darkness(&self) -> bool {
        self.state.sop_received
    }
}

/// John 13:34–35 — Reciprocal Christlike love marks true disciples.
pub trait AgapeLove {
    fn loves(&self, other: &Disciple) -> bool;
}

impl AgapeLove for Disciple {
    fn loves(&self, other: &Disciple) -> bool {
        self.feet_washed && self.heart_clean && other.feet_washed
    }
}

pub fn known_as_disciples(first: &Disciple, second: &Disciple) -> bool {
    first.loves(second) && second.loves(first)
}

pub fn execute() -> bool {
    let master = Master::lord_and_master();
    let basin = TowelAndBasin { water_poured: true };
    let mut group = [
        Disciple::new("Simon Peter", true),
        Disciple::new("John", true),
        Disciple::new("Judas Iscariot", false),
    ];

    master.wash_all(&basin, &mut group);
    let judas_night = Judas::seated().receive_sop_and_depart(DippedSop);

    group.iter().all(|d| d.feet_washed)
        && group.iter().any(|d| !d.heart_clean)
        && judas_night.is_in_darkness()
        && known_as_disciples(&group[0], &group[1])
        && !known_as_disciples(&group[0], &group[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_washes_feet_and_judas_departs_into_night() {
        let master = Master::lord_and_master();
        let basin = TowelAndBasin { water_poured: true };
        let mut peter = Disciple::new("Simon Peter", true);
        let mut john = Disciple::new("John", true);
        assert!(!known_as_disciples(&peter, &john));
        master.wash_feet(&basin, &mut peter);
        master.wash_feet(&basin, &mut john);
        assert!(known_as_disciples(&peter, &john));

        let departed = Judas::seated().receive_sop_and_depart(DippedSop);
        assert!(departed.is_in_darkness());
        assert!(execute());
    }
}
