# Bible-rs (`v2.0.0`)

[![CI](https://github.com/Chth1z/Bible-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Chth1z/Bible-rs/actions/workflows/ci.yml)
![Rust Edition 2024](https://img.shields.io/badge/Rust-2024%20Edition-orange?logo=rust)
![no_std](https://img.shields.io/badge/no__std-compatible-blue)
![Zero Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![Canonical Books](https://img.shields.io/badge/canonical%20books-81%2F81-purple)
![compile_fail Proofs](https://img.shields.io/badge/compile__fail%20proofs-46-red)
![License: MIT](https://img.shields.io/badge/license-MIT-green)

> **Not a string wrapper. Not a generated DSL. A complete, deeply handcrafted, 12-crate `#![no_std]` Rust rewrite of all 81 canonical books of the Bible — where Rust's own type system, ownership rules, borrow checker, lifetimes, typestates, `ManuallyDrop`, `Future`, `#![forbid(unsafe_code)]`, and `Infallible` *are* the Scripture.**

---

## By the Numbers (100% Handcrafted, Zero External Dependencies)

| Metric | Value |
| :--- | :--- |
| **Canonical Coverage** | **All 81 Books / 1,536 Chapters** (`Tanakh 39` / `Protestant 66` / `Catholic 73` / `Orthodox 81` + `Apocrypha`) |
| **Workspace Architecture** | **12 `#![no_std]` Library Crates** + unified `bible-rs` facade & CLI |
| **Handcrafted Source** | **188 `.rs` files · 47,740 lines** of pure, zero-dependency Rust 2024 |
| **Automated Verification** | **329 unit & integration tests** + **46 `rustc`-verified `compile_fail` theological proofs** |
| **Static Discipline** | `0` external crates · `0` `clippy -D warnings` · `0` `rustdoc -D warnings` · `#![forbid(unsafe_code)]` on Revelation |

---

## One Unified 9-Stage Cross-Crate Redemptive Pipeline (`Genesis 1` → `Revelation 22`)

Every single crate shares `bible-core`'s `#![no_std]` ontology so the entire Bible compiles as one unbroken ownership and prophecy graph:

```rust
// Stages 1–5: Complete Old Testament Arc (Genesis -> Torah -> History -> Wisdom -> Prophets)
// - Genesis emits non-Copy `Sin`, `LockedTreeOfLife`, `Prophecy<SeedOfWoman>`, `Utf8Error`, `Prophecy<JosephBonesPromise>`
// - Exodus 13:19 carries Joseph's bones; Leviticus 16 only borrows `&[Sin]` (cannot consume into `Salvation`)
// - Joshua 24:32 fulfills `JosephBonesPromise`; 2 Samuel 7 establishes `Covenant<DavidicThrone>`
// - Psalms 22 & 110 witness the pierced Priest-King; Isaiah/Jeremiah/Micah/Malachi emit 5 typed `Prophecy<P>` tokens
let ot = bible_rs::execute_old_testament_arc();

// Stage 6: Synoptics & Acts fulfill the Prophets' tokens & heal Babel's `Utf8Error` at Pentecost
let synoptics = bible_synoptics::execute_division_arc(
    ot.virgin_birth,
    ot.bethlehem_ruler,
    ot.davidic_covenant,
    ot.elijah_forerunner,
    ot.new_covenant,
    ot.babel_error,
);

// Stage 7: Gospel of John moves & drops all `Sin` once for all on the Cross (`Jesus::offer_once_for_all`)
let john = bible_john::execute_book_arc(ot.sins_under_law);

// Stage 8: Epistles apply `&Salvation` for zero condemnation (Rom 8:1) & fulfill Isaiah 53 (Heb 10:10–14)
let epistles = bible_epistles::execute_division_arc(&john.salvation, ot.suffering_servant);

// Stage 9: Revelation (#![forbid(unsafe_code)]) fulfills Genesis 3:15 & unlocks Eden's `TreeOfLife`
let rev = bible_revelation::execute_book_arc(
    &john.salvation,
    ot.protoevangelium,
    ot.locked_tree,
);
```

---

## 12-Crate Canonical Workspace Architecture

| Crate | Canonical Scope | Files | `compile_fail` Proofs | Signature Rust Architectures |
| :--- | :--- | :---: | :---: | :--- |
| **`bible-core`** | Shared `#![no_std]` Ontology | 2 | 3 | `&'static DIVINE_ESSENCE`, non-`Copy` `Sin`, `Human` mortal `Drop`, `Covenant<P>`, `Prophecy<P> -> Fulfilled<P>`, `LockedTreeOfLife`, `#[must_use] Salvation`, `SinlessLamb`, `block_on` |
| **`bible-genesis`** | **Book 1: Genesis** *(50/50 ch files)* | 51 | 2 | 7-Day `MaybeUninit` Creation typestate, `&mut` rib borrow, `unsafe` Fall, `ManuallyDrop` Enoch, const-generic `ArkBlueprint<300, 50, 30>`, Babel `Utf8Error`, Moriah `mem::replace`, Peniel `Jacob -> Israel`, Joseph `Err -> Ok` |
| **`bible-torah`** | **Books 2–5: Ex–Deut** *(137 ch)* | 5 | 6 | `Doorpost<Unmarked -> BloodApplied>`, Red Sea `split_at_mut`, `'day`-scoped Manna, Leviticus `&[Sin]` annual borrow & Azazel move, Nazarite vow typestate, immutable Torah re-borrow, Mount Nebo barrier |
| **`bible-history`** | **Books 6–17: Josh–Est** *(249 ch)* | 13 | 7 | 13-lap Jericho typestate, `JosephBonesPromise` fulfilled at Shechem, Kinsman-Redeemer ownership move, private `heart_upright` (1 Sam 16:7), Davidic Covenant, `split_at` 10+2 kingdom, 52-day trowel+sword shifts, zero-mention-of-God Esther |
| **`bible-wisdom`** | **Books 18–22: Job–Song** *(243 ch)* | 6 | 3 | Sealed private `Job::integrity`, all **5 Psalter Books (150 Psalms)**, Psalm 23 infallible `Provision`, King-Priest dual trait bound, `Vanity<T>` ZST (`size_of == 0`), `TryFrom<WholeHouseWealth>` failing with `UtterlyDespised` |
| **`bible-prophets`** | **Books 23–39: Isa–Mal** *(250 ch)* | 18 | 5 | 39+27 Isaiah mirror & `LiveCoal` typestate, Potter `&mut ClayVessel`, 22-letter Lamentations acrostic, Ezekiel `HeartOfStone -> HeartOfFlesh` & Dry Bones pipeline, Daniel 7x furnace & `MENE TEKEL` parser, Micah 6:8 triple trait bound |
| **`bible-synoptics`** | **Books 40–42, 44: Matt–Acts** *(96 ch)* | 5 | 2 | Incarnation prophecy fulfillment, `BuiltHouse<OnRock>` vs `OnSand`, `FiveLoavesTwoFish` exact `Iterator` (5,000 + 12 baskets), Prodigal typestate, Luke 22 New Covenant cup, Pentecost `Utf8Error` reversal, `SaulOfTarsus -> Paul` |
| **`bible-john`** | **Book 43: John** *(21/21 ch files)* | 22 | 3 | `From<Word>` Incarnation, `From<Water>` Wine, infinite `LivingWater`, lifetime-bound `AbidingBranch<'vine>`, once-for-all `Jesus::offer_once_for_all(self, Vec<Sin>)`, 3-day `ResurrectionFuture -> &'static`, Peter restored |
| **`bible-epistles`** | **Books 45–65: Rom–Jude** *(121 ch)* | 22 | 9 | Unforgeable `JustifiedByFaith`, 5-stage Golden Chain, `#![no_std]` async `EpistleChannel`, `BodyOfChrist` trait objects, 6-piece Full Armor typestate, Philippians Kenosis, `LeviticalBloodOfBulls: !SinlessLamb` (Heb 10:4), `Faith<WithoutWorks -> WithWorks>` |
| **`bible-revelation`** | **Book 66: Revelation** *(22/22 ch files)* | 23 | 2 | Crate-level **`#![forbid(unsafe_code)]`**, 7 Churches audit, 7-Seal `Scroll<State>`, 144,000 sealing, 7 Bowls typestate, `Fulfilled<SeedOfWoman>`, `type Death = Infallible`, eternal `-> !`, `TreeOfLife` unlocked |
| **`bible-deuterocanon`** | **Books 67–73: Tob–2 Macc** *(137 ch)* | 8 | 2 | Raphael/Tobit sight typestate, `GodsHand` sealing `&SoulInGodsHand` against `&mut` `Torment` (Wis 3:1), 7×3 Wisdom attributes, Ben Sira's faithful friend, `TempleState<Profaned -> Rededicated>` (8-day Hanukkah), creation ex nihilo |
| **`bible-orthodox`** | **Books 74–81: 1 Esd–Jub** *(210 ch)* | 9 | 2 | Three Guardsmen debate (`Truth` triumphs), 7 Uriel visions, `ChainedKing` penitence typestate, `EusebesLogismos` mastering passion, **all 5 Books of 1 Enoch (108 ch)** + `ManuallyDrop<Human>` (`needs_drop == false`), 49-year Jubilee calendar |

---

## Selected Highlights from the 46 Compiler-Enforced Proofs (`cargo test --workspace --doc`)

Every single one of the **46 `compile_fail` doctests** across all 12 crates has been audited against `rustc` to verify it fails for its exact intended error code (`E0507`, `E0451`, `E0277`, `E0597`, `E0594`, `E0616`, `E0382`, `E0308`, `E0599`) — zero accidental failures:

| Crate & Module | Theological Invariant | Exact `rustc` Proof |
| :--- | :--- | :--- |
| `bible_core::Sin` | Sin cannot be shrugged off by copying | `E0507` — `Sin: !Copy` |
| `bible_core::Salvation` | Salvation cannot be forged or self-atoned (`Human: !SinlessLamb`) | `E0451` & `E0277` |
| `bible_genesis::ch01` / `ch22` | Humanity cannot precede Days 1–5; Isaac cannot be sacrificed without Jehovah-Jireh's ram | `E0599` typestate |
| `bible_torah::exodus` | Unmarked doorpost cannot be passed over; Manna cannot outlive its `'day` scope | `E0599` & `E0597` lifetime |
| `bible_torah::leviticus` / `deuteronomy` | Unclean worshipper cannot enter Tabernacle; Mosaic Law cannot be mutated or diminished | `E0599` & `E0594` `&` immutability |
| `bible_history::ruth` / `first_samuel` | Redeemed estate cannot be reclaimed after move; man cannot read private `heart_upright` | `E0382` move & `E0616` privacy |
| `bible_wisdom::job` / `psalms` / `song` | Adversary cannot mutate private `Job::integrity`; mortal king lacks `EternalPriest`; `TrueLove` cannot be forged | `E0616`, `E0277`, `E0451` |
| `bible_prophets::isaiah` / `ezekiel` / `micah` | Unclean lips need altar coal; `HeartOfStone` cannot obey; missing `WalkHumbly` fails Micah 6:8 | `E0599`, `E0599`, `E0277` |
| `bible_synoptics::matthew` / `acts` | `BuiltHouse<OnSand>` cannot stand storm; `SaulOfTarsus<Persecutor>` cannot preach to Gentiles | `E0599` typestate |
| `bible_john::ch15` / `ch19` | `AbidingBranch<'vine>` cannot outlive `Vine`; `Jesus::offer_once_for_all` fails on 2nd call | `E0597` & `E0382` |
| `bible_epistles::romans` / `ephesians` / `hebrews` | `WorksOfLaw` rejected as `&Salvation`; unarmored cannot stand; `LeviticalBloodOfBulls: !SinlessLamb` | `E0308`, `E0599`, `E0277` |
| `bible_revelation::ch05` / `ch16` | Scroll cannot open before Seal 7; `"It is done."` cannot sound before Bowl 7 | `E0599` typestate |
| `bible_deuterocanon::wisdom_of_solomon` | `Torment::strike(&mut T)` cannot touch `&SoulInGodsHand` (Wisdom 3:1) | `E0308` immutability |
| `bible_orthodox::prayer_of_manasseh` / `4 Macc` | Unrepentant king cannot receive restoration; unchecked passion cannot endure martyrdom | `E0599` typestate |

---

## Historical Editions & Releases

`Bible-rs` mirrors the historical publication of Scripture via **versioned milestones** and **Cargo feature flags**:

- **`v1.0.0` — The Old Testament (Tanakh Edition)**: All 39 Old Testament books (24 traditional Tanakh scrolls) across 6 `#![no_std]` crates (`bible-core`, `bible-genesis`, `bible-torah`, `bible-history`, `bible-wisdom`, `bible-prophets`), ending with the 5 unfulfilled Messianic `Prophecy<P>` tokens awaiting Messiah.
- **`v2.0.0` — The Complete Bible (New Testament Breaking Change)**: Grace fulfills the Law — adds `bible-synoptics`, `bible-john`, `bible-epistles`, `bible-revelation` (`#![forbid(unsafe_code)]`), `bible-deuterocanon`, `bible-orthodox`, and optional `apocrypha`, plus standalone pre-built binaries for all 4 editions on the [Releases](https://github.com/Chth1z/Bible-rs/releases) page.

| Edition | Cargo Command | Books | Chapters | Crates |
| :--- | :--- | :---: | :---: | :---: |
| **Tanakh (Old Testament)** | `cargo run --no-default-features --features tanakh` | 39 *(24 scrolls)* | 929 | 6 |
| **Protestant** *(default)* | `cargo run` | **66** | **1,189** | 10 |
| **Catholic** | `cargo run --features catholic` | **73** | **1,326** | 11 |
| **Orthodox / Ethiopian** | `cargo run --features orthodox` | **81** | **1,536** | **12** |
| **All Features (+Apocrypha)** | `cargo run --all-features` | **81 + Apocrypha** | **1,536+** | **12 + Apocrypha** |

---

## Quick Start

```bash
git clone https://github.com/Chth1z/Bible-rs.git
cd Bible-rs

# Run the unified showcase & 9-stage Grand Redemptive Arc
cargo run

# Verify every single canonical book in the chosen edition (39 / 66 / 73 / 81)
cargo run --features orthodox -- verify

# Trace the cross-crate type-checked Redemptive Arc (Genesis 1 -> Revelation 22)
cargo run -- arc

# Execute every handcrafted chapter of Genesis (50), John (21), or Revelation (22)
cargo run -- genesis
cargo run -- john
cargo run -- revelation

# Inspect a single chapter or book
cargo run -- genesis 22
cargo run -- book exodus

# List all 81 canonical books or compare editions
cargo run --features orthodox -- books
cargo run -- canon

# Run all 329 unit/integration tests, all 46 compile_fail doctests, and strict clippy
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## License

[MIT](./LICENSE)
