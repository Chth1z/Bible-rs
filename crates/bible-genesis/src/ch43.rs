//! Genesis 43 — Return with Benjamin and the Birth-Order Banquet.
//!
//! Models Judah's personal surety for Benjamin, seating all eleven brothers strictly
//! from firstborn to youngest, and serving Benjamin a fivefold mess portion.

pub const CHAPTER: u8 = 43;
pub const TITLE: &str = "Return with Benjamin: Birth-Order Seating and Fivefold Portion";
pub const PATTERN: &str = "Surety Pledge, Birth-Order Sorting Invariant, and 5x Mess Ratio";

/// Strictly ordered birth rank among Jacob's twelve sons (Joseph is 11th, Benjamin 12th).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BirthRank(pub u8);

/// Judah's solemn pledge to Jacob to bring Benjamin safely back (Genesis 43:8-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JudahSurety {
    pub guarantor: &'static str,
    pub ward: &'static str,
    pub double_silver_carried: bool,
}

impl JudahSurety {
    pub const fn pledge_for_benjamin() -> Self {
        Self {
            guarantor: "Judah",
            ward: "Benjamin",
            double_silver_carried: true,
        }
    }
}

/// One brother seated at Joseph's noon banquet table (Genesis 43:33-34).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BanquetGuest {
    pub name: &'static str,
    pub rank: BirthRank,
    pub mess_portions: u8,
}

impl BanquetGuest {
    const fn seated(name: &'static str, rank: u8) -> Self {
        Self {
            name,
            rank: BirthRank(rank),
            mess_portions: 0,
        }
    }
}

/// All eleven brothers dining before Joseph (Simeon released, Benjamin present).
#[derive(Debug)]
pub struct BanquetTable {
    pub guests: [BanquetGuest; 11],
}

impl BanquetTable {
    pub const fn arrive_unsorted() -> Self {
        Self {
            guests: [
                BanquetGuest::seated("Benjamin", 12),
                BanquetGuest::seated("Judah", 4),
                BanquetGuest::seated("Reuben", 1),
                BanquetGuest::seated("Asher", 8),
                BanquetGuest::seated("Simeon", 2),
                BanquetGuest::seated("Zebulun", 10),
                BanquetGuest::seated("Dan", 5),
                BanquetGuest::seated("Issachar", 9),
                BanquetGuest::seated("Levi", 3),
                BanquetGuest::seated("Gad", 7),
                BanquetGuest::seated("Naphtali", 6),
            ],
        }
    }

    /// Seat every brother strictly from firstborn to youngest (Genesis 43:33).
    pub fn seat_by_birth_order(&mut self) {
        self.guests.sort_unstable_by_key(|guest| guest.rank);
    }

    pub fn is_strictly_birth_ordered(&self) -> bool {
        self.guests
            .windows(2)
            .all(|pair| pair[0].rank < pair[1].rank)
    }

    /// Serve messes from Joseph's table: Benjamin receives five times as much (Genesis 43:34).
    pub fn serve_messes(&mut self, base_portion: u8) {
        for guest in &mut self.guests {
            guest.mess_portions = if guest.name == "Benjamin" {
                base_portion.saturating_mul(5)
            } else {
                base_portion
            };
        }
    }

    pub fn benjamin_to_firstborn_ratio(&self) -> Option<u8> {
        let firstborn = self.guests.first()?;
        let youngest = self.guests.last()?;
        if firstborn.mess_portions == 0 || youngest.name != "Benjamin" {
            return None;
        }
        Some(youngest.mess_portions / firstborn.mess_portions)
    }
}

pub fn execute() -> bool {
    let surety = JudahSurety::pledge_for_benjamin();
    let mut table = BanquetTable::arrive_unsorted();
    table.seat_by_birth_order();
    table.serve_messes(2);

    surety.guarantor == "Judah"
        && surety.ward == "Benjamin"
        && surety.double_silver_carried
        && table.is_strictly_birth_ordered()
        && table.guests[0].name == "Reuben"
        && table.guests[10].name == "Benjamin"
        && table.benjamin_to_firstborn_ratio() == Some(5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_core::amen;

    #[test]
    fn birth_order_seating_and_fivefold_benjamin_mess() {
        amen!(CHAPTER, 43);
        amen!(execute());
        let mut table = BanquetTable::arrive_unsorted();
        amen!(!table.is_strictly_birth_ordered());
        table.seat_by_birth_order();
        table.serve_messes(1);
        amen!(table.guests[10].mess_portions, 5);
    }
}
