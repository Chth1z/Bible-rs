# Bible-rs (`v1.0.0` — Old Testament / Tanakh Edition)

[![CI](https://github.com/Chth1z/Bible-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Chth1z/Bible-rs/actions/workflows/ci.yml)
![Rust Edition 2024](https://img.shields.io/badge/Rust-2024%20Edition-orange?logo=rust)
![no_std](https://img.shields.io/badge/no__std-compatible-blue)
![Zero Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![License: MIT](https://img.shields.io/badge/license-MIT-green)

> **First Canonical Milestone (`v1.0.0`): All 39 Old Testament Books (24 Traditional Tanakh Scrolls, 929 Chapters) deeply rewritten across 6 zero-dependency `#![no_std]` Rust crates.**

## 6-Crate Old Testament Workspace

| Crate | Scope | Highlights |
| :--- | :--- | :--- |
| **`bible-core`** | Unified `#![no_std]` Ontology | `&'static DIVINE_ESSENCE`, non-`Copy` `Sin`, `Human` mortal `Drop`, `Covenant<P>`, `Prophecy<P> -> Fulfilled<P>`, `LockedTreeOfLife`, `#[must_use] Salvation` |
| **`bible-genesis`** | **Book 1: Genesis** *(50/50 ch files)* | 7-Day `MaybeUninit` Creation, `&mut` rib borrow, `unsafe` Fall, `ManuallyDrop` Enoch, const-generic Ark, Babel `Utf8Error`, Moriah ram substitution, Peniel `Jacob -> Israel`, Joseph's Oath |
| **`bible-torah`** | **Books 2–5: Ex–Deut** *(137 ch)* | Passover blood typestate, Red Sea `split_at_mut`, `'day`-scoped Manna, Leviticus `&[Sin]` borrow-only covering, Nazarite vow, immutable Torah re-borrow, Mount Nebo barrier |
| **`bible-history`** | **Books 6–17: Josh–Est** *(249 ch)* | 13-lap Jericho typestate, `JosephBonesPromise` fulfilled at Shechem, Kinsman-Redeemer move, private `heart_upright`, Davidic Covenant, 52-day trowel+sword shifts, zero-mention-of-God Esther |
| **`bible-wisdom`** | **Books 18–22: Job–Song** *(243 ch)* | Private `Job::integrity`, all **5 Psalter Books (150 Psalms)**, Psalm 23 infallible Shepherd, `Vanity<T>` ZST (`size_of == 0`), `TryFrom<WholeHouseWealth>` rejected |
| **`bible-prophets`** | **Books 23–39: Isa–Mal** *(250 ch)* | 39+27 Isaiah mirror & `LiveCoal`, Potter `&mut ClayVessel`, Ezekiel Dry Bones & `HeartOfStone -> HeartOfFlesh`, Daniel furnace & wall parser, Micah 6:8 triple trait bound, 5 unfulfilled Messianic prophecies awaiting `v2.0.0` |

## Quick Start

```bash
cargo run
cargo run -- verify
cargo run -- arc
cargo run -- genesis
cargo test --workspace --all-features
```

## License

[MIT](./LICENSE)
