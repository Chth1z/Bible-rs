//! Genesis Chapter 10 — The Table of Nations.
//!
//! Models the complete 70-nation genealogical tree descending from Japheth (14), Ham (30),
//! and Shem (26) using recursive compile-time `const` tree traversal.

pub const CHAPTER: u8 = 10;
pub const TITLE: &str = "The Table of Nations";
pub const PATTERN: &str = "Recursive const NationNode tree summing all 70 nations (14 + 30 + 26)";

/// A node in the Genesis 10 Table of Nations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NationNode {
    pub name: &'static str,
    pub branches: &'static [NationNode],
}

impl NationNode {
    pub const fn leaf(name: &'static str) -> Self {
        Self {
            name,
            branches: &[],
        }
    }

    pub const fn branch(name: &'static str, branches: &'static [NationNode]) -> Self {
        Self { name, branches }
    }

    /// Counts this node plus every descendant recursively at compile time.
    pub const fn subtree_size(&self) -> usize {
        let mut total = 1;
        let mut i = 0;
        while i < self.branches.len() {
            total += self.branches[i].subtree_size();
            i += 1;
        }
        total
    }

    /// Counts all descendant nations beneath a progenitor (excluding the root progenitor).
    pub const fn descendant_count(&self) -> usize {
        self.subtree_size() - 1
    }

    /// Searches the lineage tree for a specific nation or founder by name.
    pub fn contains(&self, target: &str) -> bool {
        self.name == target || self.branches.iter().any(|child| child.contains(target))
    }
}

/// Genesis 10:2–5 — The 14 nations descending from Japheth.
pub const JAPHETH: NationNode = NationNode::branch(
    "Japheth",
    &[
        NationNode::branch(
            "Gomer",
            &[
                NationNode::leaf("Ashkenaz"),
                NationNode::leaf("Riphath"),
                NationNode::leaf("Togarmah"),
            ],
        ),
        NationNode::leaf("Magog"),
        NationNode::leaf("Madai"),
        NationNode::branch(
            "Javan",
            &[
                NationNode::leaf("Elishah"),
                NationNode::leaf("Tarshish"),
                NationNode::leaf("Kittim"),
                NationNode::leaf("Dodanim"),
            ],
        ),
        NationNode::leaf("Tubal"),
        NationNode::leaf("Meshech"),
        NationNode::leaf("Tiras"),
    ],
);

/// Genesis 10:6–20 — The 30 nations descending from Ham.
pub const HAM: NationNode = NationNode::branch(
    "Ham",
    &[
        NationNode::branch(
            "Cush",
            &[
                NationNode::leaf("Seba"),
                NationNode::leaf("Havilah"),
                NationNode::leaf("Sabtah"),
                NationNode::branch(
                    "Raamah",
                    &[NationNode::leaf("Sheba"), NationNode::leaf("Dedan")],
                ),
                NationNode::leaf("Sabtechah"),
                NationNode::leaf("Nimrod"),
            ],
        ),
        NationNode::branch(
            "Mizraim",
            &[
                NationNode::leaf("Ludim"),
                NationNode::leaf("Anamim"),
                NationNode::leaf("Lehabim"),
                NationNode::leaf("Naphtuhim"),
                NationNode::leaf("Pathrusim"),
                NationNode::leaf("Casluhim"),
                NationNode::leaf("Caphtorim"),
            ],
        ),
        NationNode::leaf("Phut"),
        NationNode::branch(
            "Canaan",
            &[
                NationNode::leaf("Sidon"),
                NationNode::leaf("Heth"),
                NationNode::leaf("Jebusite"),
                NationNode::leaf("Amorite"),
                NationNode::leaf("Girgasite"),
                NationNode::leaf("Hivite"),
                NationNode::leaf("Arkite"),
                NationNode::leaf("Sinite"),
                NationNode::leaf("Arvadite"),
                NationNode::leaf("Zemarite"),
                NationNode::leaf("Hamathite"),
            ],
        ),
    ],
);

/// Genesis 10:21–31 — The 26 nations descending from Shem.
pub const SHEM: NationNode = NationNode::branch(
    "Shem",
    &[
        NationNode::leaf("Elam"),
        NationNode::leaf("Asshur"),
        NationNode::branch(
            "Arphaxad",
            &[NationNode::branch(
                "Salah",
                &[NationNode::branch(
                    "Eber",
                    &[
                        NationNode::leaf("Peleg"),
                        NationNode::branch(
                            "Joktan",
                            &[
                                NationNode::leaf("Almodad"),
                                NationNode::leaf("Sheleph"),
                                NationNode::leaf("Hazarmaveth"),
                                NationNode::leaf("Jerah"),
                                NationNode::leaf("Hadoram"),
                                NationNode::leaf("Uzal"),
                                NationNode::leaf("Diklah"),
                                NationNode::leaf("Obal"),
                                NationNode::leaf("Abimael"),
                                NationNode::leaf("Sheba"),
                                NationNode::leaf("Ophir"),
                                NationNode::leaf("Havilah"),
                                NationNode::leaf("Jobab"),
                            ],
                        ),
                    ],
                )],
            )],
        ),
        NationNode::leaf("Lud"),
        NationNode::branch(
            "Aram",
            &[
                NationNode::leaf("Uz"),
                NationNode::leaf("Hul"),
                NationNode::leaf("Gether"),
                NationNode::leaf("Mash"),
            ],
        ),
    ],
);

/// Sums all nations across Japheth (14), Ham (30), and Shem (26) = 70 nations.
pub const fn total_nations() -> usize {
    JAPHETH.descendant_count() + HAM.descendant_count() + SHEM.descendant_count()
}

/// Verifies the 70-nation sum and key founders across all three sons of Noah.
pub fn execute() -> bool {
    JAPHETH.descendant_count() == 14
        && HAM.descendant_count() == 30
        && SHEM.descendant_count() == 26
        && total_nations() == 70
        && JAPHETH.contains("Tarshish")
        && HAM.contains("Nimrod")
        && SHEM.contains("Peleg")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_of_nations_sums_to_seventy() {
        assert_eq!(CHAPTER, 10);
        assert!(execute());
        assert_eq!(JAPHETH.descendant_count(), 14);
        assert_eq!(HAM.descendant_count(), 30);
        assert_eq!(SHEM.descendant_count(), 26);
        assert_eq!(total_nations(), 70);
        assert!(!JAPHETH.contains("Nimrod"));
    }
}
