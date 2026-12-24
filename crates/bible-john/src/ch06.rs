//! # John Chapter 6 — Sign #4: Feeding 5,000, Sign #5: Walking on the Sea & I AM #1
//!
//! Models multiplying `[BarleyLoaf; 5]` and `[SmallFish; 2]` into 5,000 portions plus 12 baskets,
//! walking across the stormy Sea of Galilee, and I AM #1 ("I am the bread of life").

pub const CHAPTER: u8 = 6;
pub const TITLE: &str = "Feeding 5,000, Walking on the Sea & The Bread of Life";
pub const PATTERN: &str =
    "Sign #4 Iterator (5 Loaves + 2 Fish -> 5,000 + 12 Baskets), Sign #5 Sea Walk & I AM #1";

pub const I_AM_BREAD_OF_LIFE: &str = "I am the bread of life: he that cometh to me shall never hunger; and he that believeth on me shall never thirst.";

/// John 6:9–13 — Five barley loaves and two small fishes feed 5,000 with 12 baskets remaining.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarleyLoaf;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmallFish;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Portion {
    pub person_number: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentBasket {
    pub basket_index: u8,
}

pub struct MultitudeFeast {
    _loaves: [BarleyLoaf; 5],
    _fish: [SmallFish; 2],
    fed: usize,
    crowd_size: usize,
}

impl MultitudeFeast {
    pub const fn give_thanks(
        loaves: [BarleyLoaf; 5],
        fish: [SmallFish; 2],
        crowd_size: usize,
    ) -> Self {
        Self {
            _loaves: loaves,
            _fish: fish,
            fed: 0,
            crowd_size,
        }
    }

    /// John 6:12–13 — Gather up the fragments that remain, filling twelve baskets.
    pub fn gather_twelve_baskets(self) -> [FragmentBasket; 12] {
        core::array::from_fn(|i| FragmentBasket {
            basket_index: (i + 1) as u8,
        })
    }
}

impl Iterator for MultitudeFeast {
    type Item = Portion;

    fn next(&mut self) -> Option<Self::Item> {
        if self.fed < self.crowd_size {
            self.fed += 1;
            Some(Portion {
                person_number: self.fed,
            })
        } else {
            None
        }
    }
}

/// John 6:16–21 — Sign #5: Walking upon the stormy Sea of Galilee to Capernaum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GalileeCrossing {
    pub furlongs_rowed: u8,
    pub sea_troubled: bool,
    pub jesus_in_ship: bool,
    pub arrived_immediately: bool,
}

impl GalileeCrossing {
    pub const fn dark_headwind() -> Self {
        Self {
            furlongs_rowed: 25,
            sea_troubled: true,
            jesus_in_ship: false,
            arrived_immediately: false,
        }
    }

    pub fn willingly_receive(&mut self, voice: &str) {
        if voice == "It is I; be not afraid." {
            self.jesus_in_ship = true;
            self.sea_troubled = false;
            self.arrived_immediately = true;
        }
    }
}

/// John 6:35–37 — I AM #1: The Bread of Life satisfies forever and casts none out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreadOfLife;

impl BreadOfLife {
    pub const fn hunger_after_coming(&self) -> bool {
        false
    }
    pub const fn thirst_after_believing(&self) -> bool {
        false
    }
    pub const fn cast_out_comer(&self) -> bool {
        false
    }
}

pub fn execute() -> bool {
    let mut feast = MultitudeFeast::give_thanks([BarleyLoaf; 5], [SmallFish; 2], 5_000);
    let fed_count = feast.by_ref().count();
    let baskets = feast.gather_twelve_baskets();

    let mut boat = GalileeCrossing::dark_headwind();
    boat.willingly_receive("It is I; be not afraid.");

    let bread = BreadOfLife;
    let bread_ok =
        !bread.hunger_after_coming() && !bread.thirst_after_believing() && !bread.cast_out_comer();

    fed_count == 5_000
        && baskets[0].basket_index == 1
        && baskets[11].basket_index == 12
        && boat.jesus_in_ship
        && !boat.sea_troubled
        && boat.arrived_immediately
        && bread_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeding_sea_walk_and_bread_of_life_hold() {
        assert!(execute());
        let mut feast = MultitudeFeast::give_thanks([BarleyLoaf; 5], [SmallFish; 2], 5_000);
        assert_eq!(feast.by_ref().last().map(|p| p.person_number), Some(5_000));
        assert_eq!(feast.gather_twelve_baskets().len(), 12);
        assert!(I_AM_BREAD_OF_LIFE.contains("bread of life"));
    }
}
