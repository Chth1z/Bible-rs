//! # `bible-genesis` — Book 1: Genesis (All 50 Chapters Handcrafted in `#![no_std]` Rust)
//!
//! Every chapter from Creation (`ch01`) to Joseph's providential forgiveness (`ch50`) is
//! an independent, idiomatic Rust module wired directly into [`bible_core`].

#![no_std]
extern crate alloc;

pub mod ch01;
pub mod ch02;
pub mod ch03;
pub mod ch04;
pub mod ch05;
pub mod ch06;
pub mod ch07;
pub mod ch08;
pub mod ch09;
pub mod ch10;
pub mod ch11;
pub mod ch12;
pub mod ch13;
pub mod ch14;
pub mod ch15;
pub mod ch16;
pub mod ch17;
pub mod ch18;
pub mod ch19;
pub mod ch20;
pub mod ch21;
pub mod ch22;
pub mod ch23;
pub mod ch24;
pub mod ch25;
pub mod ch26;
pub mod ch27;
pub mod ch28;
pub mod ch29;
pub mod ch30;
pub mod ch31;
pub mod ch32;
pub mod ch33;
pub mod ch34;
pub mod ch35;
pub mod ch36;
pub mod ch37;
pub mod ch38;
pub mod ch39;
pub mod ch40;
pub mod ch41;
pub mod ch42;
pub mod ch43;
pub mod ch44;
pub mod ch45;
pub mod ch46;
pub mod ch47;
pub mod ch48;
pub mod ch49;
pub mod ch50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterSummary {
    pub chapter: u8,
    pub title: &'static str,
    pub pattern: &'static str,
    pub passed: bool,
}

/// Execute all 50 handcrafted chapters of Genesis in canonical order.
pub fn run_all_chapters() -> [ChapterSummary; 50] {
    macro_rules! run_ch {
        ($m:ident) => {
            ChapterSummary {
                chapter: $m::CHAPTER,
                title: $m::TITLE,
                pattern: $m::PATTERN,
                passed: $m::execute(),
            }
        };
    }

    [
        run_ch!(ch01),
        run_ch!(ch02),
        run_ch!(ch03),
        run_ch!(ch04),
        run_ch!(ch05),
        run_ch!(ch06),
        run_ch!(ch07),
        run_ch!(ch08),
        run_ch!(ch09),
        run_ch!(ch10),
        run_ch!(ch11),
        run_ch!(ch12),
        run_ch!(ch13),
        run_ch!(ch14),
        run_ch!(ch15),
        run_ch!(ch16),
        run_ch!(ch17),
        run_ch!(ch18),
        run_ch!(ch19),
        run_ch!(ch20),
        run_ch!(ch21),
        run_ch!(ch22),
        run_ch!(ch23),
        run_ch!(ch24),
        run_ch!(ch25),
        run_ch!(ch26),
        run_ch!(ch27),
        run_ch!(ch28),
        run_ch!(ch29),
        run_ch!(ch30),
        run_ch!(ch31),
        run_ch!(ch32),
        run_ch!(ch33),
        run_ch!(ch34),
        run_ch!(ch35),
        run_ch!(ch36),
        run_ch!(ch37),
        run_ch!(ch38),
        run_ch!(ch39),
        run_ch!(ch40),
        run_ch!(ch41),
        run_ch!(ch42),
        run_ch!(ch43),
        run_ch!(ch44),
        run_ch!(ch45),
        run_ch!(ch46),
        run_ch!(ch47),
        run_ch!(ch48),
        run_ch!(ch49),
        run_ch!(ch50),
    ]
}

/// Cohesive intra-book state flowing through Genesis's major covenants and transitions:
/// `ch01 (Creation)` -> `ch03 (Fall)` -> `ch09 (Rainbow)` -> `ch11 (Babel)` -> `ch22 (Moriah)`
/// -> `ch32 (Israel)` -> `ch44 (Judah surety)` -> `ch50 (Providential good)`.
#[derive(Debug)]
pub struct GenesisArc {
    pub creation_sabbath: ch01::Cosmos<ch01::Day7Sabbath>,
    pub fall: ch03::FallOutcome,
    pub rainbow: bible_core::Covenant<bible_core::RainbowPromise>,
    pub babel_error: core::str::Utf8Error,
    pub moriah_offering: ch22::AcceptedBurntOffering,
    pub israel: ch32::Israel,
    pub joseph_bones: bible_core::Prophecy<bible_core::JosephBonesPromise>,
}

/// Executes the cohesive Genesis intra-book narrative chain.
pub fn execute_book_arc() -> GenesisArc {
    let (day6, _first_adam) = ch01::Void::tohu_wa_bohu()
        .speak_light(bible_core::Word::LOGOS)
        .divide_firmament()
        .gather_land_and_flora()
        .set_luminaries()
        .fill_sea_and_sky()
        .create_humanity("Adam");
    let creation_sabbath = day6.rest_on_sabbath();
    let fall = ch03::enact_fall();
    let rainbow = ch09::establish_rainbow_covenant();
    let babel_error = ch11::build_tower_of_babel(120).unwrap_err();
    let (_spared_isaac, ram_altar) =
        ch22::MoriahAltar::bind_isaac_on_wood().jehovah_jireh_substitute();
    let moriah_offering = ram_altar.offer_burnt_sacrifice();
    let israel = ch32::Jacob::alone_at_jabbok()
        .wrestle_until(ch32::NightWatch::Dawn)
        .expect("Jacob prevails at dawn");
    assert!(ch50::execute());
    let joseph_bones = ch50::issue_bones_promise();

    GenesisArc {
        creation_sabbath,
        fall,
        rainbow,
        babel_error,
        moriah_offering,
        israel,
        joseph_bones,
    }
}
