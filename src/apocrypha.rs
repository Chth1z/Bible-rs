//! Extra-Canonical Historical Writings (`--features apocrypha`).
//! Not part of mainstream biblical canons, preserved here as an optional historical module.

/// Gospel of Thomas: 114 sayings (logia).
pub mod gospel_of_thomas {
    pub const LOGIA_COUNT: usize = 114;
    pub const OPENING_SAYING: &str = "These are the secret sayings which the living Jesus spoke.";
}

/// The Didache (Teaching of the Twelve Apostles): The Two Ways.
pub mod didache {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TwoWays {
        WayOfLife,
        WayOfDeath,
    }

    pub const fn choose_way(love_god_and_neighbor: bool) -> TwoWays {
        if love_god_and_neighbor {
            TwoWays::WayOfLife
        } else {
            TwoWays::WayOfDeath
        }
    }
}

/// Dead Sea Scrolls (Qumran Caves): 2,000-year sealed clay jar preservation.
pub mod dead_sea_scrolls {
    #[derive(Debug, PartialEq, Eq)]
    pub struct QumranJar<T> {
        pub cave_number: u8,
        pub years_preserved: u16,
        scroll: T,
    }

    impl<T> QumranJar<T> {
        pub const fn seal_in_cave(cave_number: u8, scroll: T) -> Self {
            Self {
                cave_number,
                years_preserved: 2_000,
                scroll,
            }
        }

        pub fn unseal(self) -> T {
            self.scroll
        }
    }
}
