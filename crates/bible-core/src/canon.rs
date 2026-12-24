//! Canonical Registry for all 81 Books & Traditional 24-Scroll Tanakh Grouping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonTier {
    OldTestament,
    NewTestament,
    CatholicDeuterocanon,
    OrthodoxExtended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthLevel {
    /// Every single chapter implemented as an independent, deeply modeled `.rs` module.
    FullChapterByChapter,
    /// Dedicated deep handcrafted canonical book module inside its division crate, wired into `bible-core`.
    DeepBookCrate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Division {
    Pentateuch,
    History,
    Wisdom,
    MajorProphets,
    MinorProphets,
    GospelsAndActs,
    PaulineEpistles,
    GeneralEpistles,
    Apocalypse,
    Deuterocanon,
    OrthodoxBooks,
}

impl Division {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pentateuch => "Pentateuch (Torah)",
            Self::History => "Historical Books",
            Self::Wisdom => "Wisdom & Poetry",
            Self::MajorProphets => "Major Prophets",
            Self::MinorProphets => "Minor Prophets",
            Self::GospelsAndActs => "Gospels & Acts",
            Self::PaulineEpistles => "Pauline Epistles",
            Self::GeneralEpistles => "General Epistles",
            Self::Apocalypse => "Apocalypse",
            Self::Deuterocanon => "Deuterocanon",
            Self::OrthodoxBooks => "Orthodox Extended",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookMeta {
    pub id: u8,
    pub slug: &'static str,
    pub name: &'static str,
    pub chapters: u16,
    pub division: Division,
    pub tier: CanonTier,
    pub depth: DepthLevel,
    pub rust_pattern: &'static str,
}

pub const TANAKH_SCROLL_GROUPS: [(&str, &[&str]); 24] = [
    ("Genesis (Bereshit)", &["genesis"]),
    ("Exodus (Shemot)", &["exodus"]),
    ("Leviticus (Vayikra)", &["leviticus"]),
    ("Numbers (Bamidbar)", &["numbers"]),
    ("Deuteronomy (Devarim)", &["deuteronomy"]),
    ("Joshua", &["joshua"]),
    ("Judges", &["judges"]),
    ("Samuel (1 & 2)", &["first_samuel", "second_samuel"]),
    ("Kings (1 & 2)", &["first_kings", "second_kings"]),
    ("Isaiah", &["isaiah"]),
    ("Jeremiah", &["jeremiah"]),
    ("Ezekiel", &["ezekiel"]),
    (
        "The Twelve Minor Prophets",
        &[
            "hosea",
            "joel",
            "amos",
            "obadiah",
            "jonah",
            "micah",
            "nahum",
            "habakkuk",
            "zephaniah",
            "haggai",
            "zechariah",
            "malachi",
        ],
    ),
    ("Psalms", &["psalms"]),
    ("Proverbs", &["proverbs"]),
    ("Job", &["job"]),
    ("Song of Solomon", &["song_of_solomon"]),
    ("Ruth", &["ruth"]),
    ("Lamentations", &["lamentations"]),
    ("Ecclesiastes", &["ecclesiastes"]),
    ("Esther", &["esther"]),
    ("Daniel", &["daniel"]),
    ("Ezra-Nehemiah", &["ezra", "nehemiah"]),
    (
        "Chronicles (1 & 2)",
        &["first_chronicles", "second_chronicles"],
    ),
];

#[rustfmt::skip]
pub const ALL_BOOKS: [BookMeta; 81] = [
    // Old Testament (1–39)
    BookMeta { id: 1, slug: "genesis", name: "Genesis", chapters: 50, division: Division::Pentateuch, tier: CanonTier::OldTestament, depth: DepthLevel::FullChapterByChapter, rust_pattern: "ALL 50 CHAPTERS handcrafted: Creation Typestate, Eden, Fall, Flood, Babel, Abraham, Isaac, Jacob, Joseph" },
    BookMeta { id: 2, slug: "exodus", name: "Exodus", chapters: 40, division: Division::Pentateuch, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "slice::split_at_mut Red Sea / 'day Manna lifetime / const Ten Commandments" },
    BookMeta { id: 3, slug: "leviticus", name: "Leviticus", chapters: 27, division: Division::Pentateuch, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Purity typestate / Azazel scapegoat ownership move / 50-year Jubilee reset" },
    BookMeta { id: 4, slug: "numbers", name: "Numbers", chapters: 36, division: Division::Pentateuch, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "12-tribe census Iterator::sum / 40-year loop / Bronze Serpent healing" },
    BookMeta { id: 5, slug: "deuteronomy", name: "Deuteronomy", chapters: 34, division: Division::Pentateuch, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Immutable Law re-borrow / Shema const / Result<Blessing, Curse>" },
    BookMeta { id: 6, slug: "joshua", name: "Joshua", chapters: 24, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Jericho 13-lap collapse / Duration::ZERO sun halt" },
    BookMeta { id: 7, slug: "judges", name: "Judges", chapters: 21, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Cyclic apostasy state machine / Gideon filter / Samson Option<Hair>" },
    BookMeta { id: 8, slug: "ruth", name: "Ruth", chapters: 4, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Boaz Kinsman-Redeemer ownership transfer / edge-slice gleaning" },
    BookMeta { id: 9, slug: "first_samuel", name: "1 Samuel", chapters: 31, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "David vs Goliath custom Ord reversal / private heart inspection" },
    BookMeta { id: 10, slug: "second_samuel", name: "2 Samuel", chapters: 24, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Davidic &'static throne / Nathan parable match" },
    BookMeta { id: 11, slug: "first_kings", name: "1 Kings", chapters: 22, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Solomon non-destructive probe / split_at divided kingdom (10+2)" },
    BookMeta { id: 12, slug: "second_kings", name: "2 Kings", chapters: 25, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Elisha 2x portion / Naaman 7 Jordan dips" },
    BookMeta { id: 13, slug: "first_chronicles", name: "1 Chronicles", chapters: 29, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Lineage traversal / const Temple blueprints" },
    BookMeta { id: 14, slug: "second_chronicles", name: "2 Chronicles", chapters: 36, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Josiah rediscovered Scroll / Cyrus restoration decree" },
    BookMeta { id: 15, slug: "ezra", name: "Ezra", chapters: 10, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Second Temple rebuild state machine" },
    BookMeta { id: 16, slug: "nehemiah", name: "Nehemiah", chapters: 13, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "52-day wall rebuild: concurrent trowel + sword" },
    BookMeta { id: 17, slug: "esther", name: "Esther", chapters: 10, division: Division::History, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Hidden providence (zero mention of God) / Haman gallows reversal" },
    BookMeta { id: 18, slug: "job", name: "Job", chapters: 42, division: Division::Wisdom, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Zeroed external fields preserving private integrity + 2x restoration" },
    BookMeta { id: 19, slug: "psalms", name: "Psalms", chapters: 150, division: Division::Wisdom, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "150 hymns / Psalm 23 infallible shepherd provision (never None)" },
    BookMeta { id: 20, slug: "proverbs", name: "Proverbs", chapters: 31, division: Division::Wisdom, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Wisdom vs Folly decision enum / Fear of the LORD const root" },
    BookMeta { id: 21, slug: "ecclesiastes", name: "Ecclesiastes", chapters: 12, division: Division::Wisdom, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Vanity<T> Zero-Sized Type (size_of == 0) / Season cycle" },
    BookMeta { id: 22, slug: "song_of_solomon", name: "Song of Solomon", chapters: 8, division: Division::Wisdom, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "TryFrom<WholeHouseWealth> -> Err(UtterlyDespised)" },
    BookMeta { id: 23, slug: "isaiah", name: "Isaiah", chapters: 66, division: Division::MajorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "66-chapter miniature Bible (39+27) / Suffering Servant" },
    BookMeta { id: 24, slug: "jeremiah", name: "Jeremiah", chapters: 52, division: Division::MajorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Potter & &mut ClayVessel reshape / New Covenant on heart" },
    BookMeta { id: 25, slug: "lamentations", name: "Lamentations", chapters: 5, division: Division::MajorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "22-letter Hebrew acrostic / daily mercy refresh" },
    BookMeta { id: 26, slug: "ezekiel", name: "Ezekiel", chapters: 48, division: Division::MajorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Valley of Dry Bones Vec<DryBone> -> Vec<LivingSoldier>" },
    BookMeta { id: 27, slug: "daniel", name: "Daniel", chapters: 12, division: Division::MajorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Sevenfold furnace / lions' den / MENE TEKEL parser" },
    BookMeta { id: 28, slug: "hosea", name: "Hosea", chapters: 14, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Unconditional covenant redemption" },
    BookMeta { id: 29, slug: "joel", name: "Joel", chapters: 3, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Restored locust years / Spirit poured out on all flesh" },
    BookMeta { id: 30, slug: "amos", name: "Amos", chapters: 9, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "PlumbLine justice deviation check" },
    BookMeta { id: 31, slug: "obadiah", name: "Obadiah", chapters: 1, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Shortest OT book (1 ch) / symmetric sowing & reaping" },
    BookMeta { id: 32, slug: "jonah", name: "Jonah", chapters: 4, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "GreatFish 3-day buffer / Nineveh repentance cancels judgment" },
    BookMeta { id: 33, slug: "micah", name: "Micah", chapters: 7, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Micah 6:8 triple trait bound (ActJustly + LoveMercy + WalkHumbly)" },
    BookMeta { id: 34, slug: "nahum", name: "Nahum", chapters: 3, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Delayed yet certain justice upon Nineveh" },
    BookMeta { id: 35, slug: "habakkuk", name: "Habakkuk", chapters: 3, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Joy despite zero figs & empty stalls / The just shall live by faith" },
    BookMeta { id: 36, slug: "zephaniah", name: "Zephaniah", chapters: 3, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Preserving the humble remnant via Vec::retain" },
    BookMeta { id: 37, slug: "haggai", name: "Haggai", chapters: 2, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Temple-first priority assertion" },
    BookMeta { id: 38, slug: "zechariah", name: "Zechariah", chapters: 14, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Not by might nor by power / Humble king on a donkey colt" },
    BookMeta { id: 39, slug: "malachi", name: "Malachi", chapters: 4, division: Division::MinorProphets, tier: CanonTier::OldTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "400-year intertestamental silence / Sun of Righteousness" },

    // New Testament (40–66)
    BookMeta { id: 40, slug: "matthew", name: "Matthew", chapters: 28, division: Division::GospelsAndActs, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "FiveLoavesTwoFish Iterator (5,000 + 12 baskets) / Beatitudes" },
    BookMeta { id: 41, slug: "mark", name: "Mark", chapters: 16, division: Division::GospelsAndActs, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Zero-latency immediate calm_storm / Servant King" },
    BookMeta { id: 42, slug: "luke", name: "Luke", chapters: 24, division: Division::GospelsAndActs, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Prodigal Son Lost -> Restored / Good Samaritan" },
    BookMeta { id: 43, slug: "john", name: "John", chapters: 21, division: Division::GospelsAndActs, tier: CanonTier::NewTestament, depth: DepthLevel::FullChapterByChapter, rust_pattern: "ALL 21 CHAPTERS handcrafted: Logos Incarnation, 7 Signs, 7 I AM, Upper Room, Cross Move Atonement, Resurrection Future" },
    BookMeta { id: 44, slug: "acts", name: "Acts", chapters: 28, division: Division::GospelsAndActs, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Pentecost reverses Genesis 11 Babel Utf8Error back into valid UTF-8" },
    BookMeta { id: 45, slug: "romans", name: "Romans", chapters: 16, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Justification by grace + no_std async EpistleChannel" },
    BookMeta { id: 46, slug: "first_corinthians", name: "1 Corinthians", chapters: 16, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "BodyOfChrist Box<dyn BodyPart> polymorphism / Chapter 13 Love weight" },
    BookMeta { id: 47, slug: "second_corinthians", name: "2 Corinthians", chapters: 13, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "ClayJar<Treasure> / Strength perfected in weakness" },
    BookMeta { id: 48, slug: "galatians", name: "Galatians", chapters: 6, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Freedom from law / 9-element Fruit of the Spirit" },
    BookMeta { id: 49, slug: "ephesians", name: "Ephesians", chapters: 6, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "FullArmorOfGod 6-piece Builder pattern" },
    BookMeta { id: 50, slug: "philippians", name: "Philippians", chapters: 4, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Kenosis FormOfGod -> FormOfServant / Joy in prison" },
    BookMeta { id: 51, slug: "colossians", name: "Colossians", chapters: 4, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "By him all things consist (global borrow coherence)" },
    BookMeta { id: 52, slug: "first_thessalonians", name: "1 Thessalonians", chapters: 5, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Rejoice / Pray / GiveThanks triple state" },
    BookMeta { id: 53, slug: "second_thessalonians", name: "2 Thessalonians", chapters: 3, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Handwritten signature authenticity check / work invariant" },
    BookMeta { id: 54, slug: "first_timothy", name: "1 Timothy", chapters: 6, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Overseer qualification validator" },
    BookMeta { id: 55, slug: "second_timothy", name: "2 Timothy", chapters: 4, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Passing the baton / Finished the course" },
    BookMeta { id: 56, slug: "titus", name: "Titus", chapters: 3, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Sound doctrine + good works conjunction" },
    BookMeta { id: 57, slug: "philemon", name: "Philemon", chapters: 1, division: Division::PaulineEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Onesimus debt transferred onto Paul's ledger" },
    BookMeta { id: 58, slug: "hebrews", name: "Hebrews", chapters: 13, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Hall of Faith / #[must_use] Salvation" },
    BookMeta { id: 59, slug: "james", name: "James", chapters: 5, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Faith<WithoutWorks> -> Faith<WithWorks> typestate / small rudder" },
    BookMeta { id: 60, slug: "first_peter", name: "1 Peter", chapters: 5, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "LivingStone / Fiery refinement saturating purity" },
    BookMeta { id: 61, slug: "second_peter", name: "2 Peter", chapters: 3, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "1 Lord Day == 1,000 years scaling" },
    BookMeta { id: 62, slug: "first_john", name: "1 John", chapters: 5, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "God is Light & Love / Testing the spirits" },
    BookMeta { id: 63, slug: "second_john", name: "2 John", chapters: 1, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Walking in truth && love" },
    BookMeta { id: 64, slug: "third_john", name: "3 John", chapters: 1, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Gaius hospitality vs Diotrephes gatekeeping" },
    BookMeta { id: 65, slug: "jude", name: "Jude", chapters: 1, division: Division::GeneralEpistles, tier: CanonTier::NewTestament, depth: DepthLevel::DeepBookCrate, rust_pattern: "Immutable &'static faith once delivered" },
    BookMeta { id: 66, slug: "revelation", name: "Revelation", chapters: 22, division: Division::Apocalypse, tier: CanonTier::NewTestament, depth: DepthLevel::FullChapterByChapter, rust_pattern: "ALL 22 CHAPTERS handcrafted (#![forbid(unsafe_code)]): 7 Churches, 7 Seals, 7 Trumpets, SeedOfWoman fulfilled, Death=Infallible, TreeOfLife restored" },

    // Catholic Deuterocanon (67–73)
    BookMeta { id: 67, slug: "tobit", name: "Tobit", chapters: 14, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Raphael guidance / fish-gall sight restoration" },
    BookMeta { id: 68, slug: "judith", name: "Judith", chapters: 16, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Deliverance of Bethulia" },
    BookMeta { id: 69, slug: "wisdom_of_solomon", name: "Wisdom of Solomon", chapters: 19, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Immortality of righteous souls in God's hand" },
    BookMeta { id: 70, slug: "sirach", name: "Sirach", chapters: 51, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Faithful friend invariant / honoring physicians" },
    BookMeta { id: 71, slug: "baruch", name: "Baruch", chapters: 6, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Exilic confession & restoration" },
    BookMeta { id: 72, slug: "first_maccabees", name: "1 Maccabees", chapters: 16, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Temple rededication (8-day Hanukkah)" },
    BookMeta { id: 73, slug: "second_maccabees", name: "2 Maccabees", chapters: 15, division: Division::Deuterocanon, tier: CanonTier::CatholicDeuterocanon, depth: DepthLevel::DeepBookCrate, rust_pattern: "Steadfast martyrdom & bodily resurrection hope" },

    // Orthodox Extended Canon (74–81)
    BookMeta { id: 74, slug: "first_esdras", name: "1 Esdras", chapters: 9, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "Three Guardsmen debate: Truth triumphs above all" },
    BookMeta { id: 75, slug: "second_esdras", name: "2 Esdras", chapters: 16, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "Seven apocalyptic visions with Archangel Uriel" },
    BookMeta { id: 76, slug: "prayer_of_manasseh", name: "Prayer of Manasseh", chapters: 1, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "Single-chapter penitential prayer in chains" },
    BookMeta { id: 77, slug: "psalm_151", name: "Psalm 151", chapters: 1, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "David's autobiographical psalm after Goliath" },
    BookMeta { id: 78, slug: "third_maccabees", name: "3 Maccabees", chapters: 7, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "Deliverance from Ptolemy IV's war elephants" },
    BookMeta { id: 79, slug: "fourth_maccabees", name: "4 Maccabees", chapters: 18, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "Devout reason mastering passions" },
    BookMeta { id: 80, slug: "enoch", name: "1 Enoch", chapters: 108, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "ManuallyDrop<Human>: Enoch translated without seeing Drop (death)!" },
    BookMeta { id: 81, slug: "jubilees", name: "Jubilees", chapters: 50, division: Division::OrthodoxBooks, tier: CanonTier::OrthodoxExtended, depth: DepthLevel::DeepBookCrate, rust_pattern: "49-year Jubilee epoch calendar" },
];
