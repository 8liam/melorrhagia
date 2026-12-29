use gpui::{App, Hsla, TestAppContext};
use studio_core::{Bleeding, ThemeChoice};

use super::bake::{picture, shelved};
use super::clock::{Vitals, feed, pulse, set_bleeding, thrown};
use super::config::*;
use super::fills::stain;
use super::marks::grown;
use super::ramp::{ends, gloss};
use super::sheet::{
    ACROSS, DRIPS, POOL_GAP, POOL_SCALE, POOL_SIDE, POOL_VARIANTS, SPLATS, Sheet, UPRIGHT,
};
use super::smear::lay;
use super::types::Cell;
use super::*;
use crate::theme::{contrast, theme};

const THEMES: [ThemeChoice; 4] = [
    ThemeChoice::Clot,
    ThemeChoice::Gauze,
    ThemeChoice::Flesh,
    ThemeChoice::Vein,
];

fn is_blood(color: Hsla) -> bool {
    let degrees = color.h * 360.0;
    !(20.5..=339.5).contains(&degrees)
}

#[test]
fn a_seed_gives_the_same_mark_for_ever() {
    let seed = Seed::of("clip");
    assert_eq!(seed, Seed::of("clip"));
    assert_eq!(seed.roll(3), Seed::of("clip").roll(3));
    assert_ne!(seed, Seed::of("clop"));
    assert_ne!(seed.part(0), seed.part(1));
    let rolls: Vec<f32> = (0..1000).map(|index| seed.roll(index)).collect();
    assert!(rolls.iter().all(|roll| (0.0..1.0).contains(roll)));
    let mean = rolls.iter().sum::<f32>() / 1000.0;
    assert!((mean - 0.5).abs() < 0.05, "rolls average {mean}");
}

#[test]
fn the_pieces_of_a_smear_fit_exactly() {
    for (flow, sheets) in [(Flow::Right, ACROSS), (Flow::Up, UPRIGHT)] {
        for sheet in sheets {
            for tenths in (DAB_RATIO * 10.0) as u32..2000 {
                let ratio = tenths as f32 / 10.0 + 0.05;
                let (mut length, mut shortest) = (0.0, f32::INFINITY);
                lay(sheet, flow, ratio, Seed::of(tenths), |_, share| {
                    length += share;
                    shortest = shortest.min(share);
                });
                assert!(
                    (length - ratio).abs() < 0.01 * ratio,
                    "{length} for {ratio}"
                );
                assert!(shortest > 0.0);
            }
        }
    }
}

#[test]
fn every_piece_lies_on_its_sheet() {
    let ink = Ink::wet(gpui::hsla(0.0, 0.8, 0.5, 1.0));
    let inside = |sheet: Sheet, cells: &[Cell]| {
        let picture = picture(sheet, ink).expect("the sheet decodes");
        for cell in cells {
            assert!(cell.x >= 0.0 && cell.y >= 0.0 && cell.width > 0.0 && cell.height > 0.0);
            assert!(
                cell.x + cell.width <= picture.width() as f32,
                "{sheet:?} {cell:?}"
            );
            assert!(
                cell.y + cell.height <= picture.height() as f32,
                "{sheet:?} {cell:?}"
            );
        }
    };
    for sheet in ACROSS.iter().chain(UPRIGHT) {
        for cells in [sheet.start, sheet.short, sheet.long, sheet.end, sheet.dab] {
            assert!(!cells.is_empty());
            inside(sheet.sheet, cells);
        }
    }
    for sheet in SPLATS {
        inside(Sheet::Splat, sheet.cells);
    }
    for sheet in DRIPS {
        assert_eq!(sheet.foot.len(), sheet.trail.len());
        assert_eq!(sheet.foot.len(), sheet.head.len());
        for cells in [sheet.foot, sheet.trail, sheet.head] {
            inside(Sheet::Drip, cells);
        }
    }
    let side = POOL_SIDE * POOL_SCALE;
    let last = (POOL_VARIANTS - 1) as f32 * (side + POOL_GAP);
    inside(
        Sheet::Pool,
        &[Cell {
            x: last,
            y: 0.0,
            width: side,
            height: side,
        }],
    );
}

/// The text of a control is chosen for the ink, so the mark has to be that
/// color on the whole.
#[test]
fn marks_average_to_their_ink() {
    for lightness in [0.15, 0.45, 0.7] {
        let color = gpui::hsla(0.0, 0.8, lightness, 1.0);
        for ink in [Ink::wet(color), Ink::dry(color)] {
            for sheet in Sheet::ALL
                .into_iter()
                .filter(|sheet| *sheet != Sheet::Stain)
            {
                let picture = picture(sheet, ink).expect("the sheet decodes");
                let (mut sum, mut weight) = ([0.0_f64; 3], 0.0_f64);
                for pixel in picture.pixels() {
                    let [blue, green, red, alpha] = pixel.0.map(f64::from);
                    for (sum, channel) in sum.iter_mut().zip([red, green, blue]) {
                        *sum += channel * alpha;
                    }
                    weight += alpha * 255.0;
                }
                let wanted: gpui::Rgba = color.into();
                for (sum, wanted) in sum.iter().zip([wanted.r, wanted.g, wanted.b]) {
                    let off = (sum / weight - f64::from(wanted)).abs();
                    assert!(off < 0.13, "{sheet:?} {ink:?} is {off:.2} off");
                }
            }
        }
    }
}

#[test]
fn every_tone_of_an_ink_is_blood() {
    assert!(is_blood(gloss()));
    for degrees in [341, 350, 0, 10, 19] {
        for lightness in [0.05, 0.3, 0.6, 0.95] {
            let ink = Ink::wet(gpui::hsla(degrees as f32 / 360.0, 0.7, lightness, 1.0));
            for ink in [ink, ink.dried()] {
                let (dark, light) = ends(ink);
                assert!(is_blood(dark) && is_blood(light) && is_blood(ink.color()));
                assert!(dark.l < light.l);
            }
        }
    }
}

#[gpui::test]
fn stains_leave_the_text_readable(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        crate::init(cx);
        for choice in THEMES {
            crate::set_theme(choice, cx);
            let colors = theme(cx).colors;
            let ink = stain(&colors);
            let (dark, light) = ends(ink);
            for tone in [dark, ink.color(), light] {
                let face = colors.panel.blend(tone.opacity(1.0).opacity(ink.color().a));
                for (name, text) in [("text", colors.text), ("text_muted", colors.text_muted)] {
                    let ratio = contrast(text, face);
                    assert!(ratio >= 4.5, "{choice:?} {name}: {ratio:.2}");
                }
            }
        }
    });
}

#[test]
fn a_drip_runs_down_and_then_thins_out() {
    let mut last = 0.0;
    for step in 0..=100 {
        let (length, width) = grown(step as f32 / 100.0);
        assert!(length >= last, "a drip never climbs");
        assert!((0.0..=1.0).contains(&width));
        last = length;
    }
    assert_eq!(grown(1.0).1, 0.0);
}

const LOUD: Vitals = Vitals {
    playing: true,
    level: 1.2,
    beat: 0.0,
};

fn play(vitals: Vitals, feeds: usize, cx: &mut App) {
    for _ in 0..feeds {
        feed(vitals, 0.05, cx);
    }
}

#[gpui::test]
fn blood_flows_only_while_the_transport_runs(cx: &mut TestAppContext) {
    cx.update(|cx| {
        assert_eq!(pulse(cx), Pulse::default());
        play(
            Vitals {
                playing: false,
                ..LOUD
            },
            3,
            cx,
        );
        assert_eq!(pulse(cx), Pulse::default(), "a stopped clock stands still");
        play(LOUD, 10, cx);
        let playing = pulse(cx);
        assert!(playing.flowing && playing.level == 1.0 && playing.beat == 1.0);
        assert!((playing.time - 0.5).abs() < 1e-3);
        play(
            Vitals {
                level: 0.0,
                beat: 0.5,
                ..LOUD
            },
            1,
            cx,
        );
        let quiet = pulse(cx);
        assert!(
            quiet.level > 0.8 && quiet.level < 1.0,
            "the level falls slowly"
        );
        assert!(quiet.beat < 0.2);
        feed(Vitals::default(), 0.05, cx);
        let stopped = pulse(cx);
        assert!(!stopped.flowing && stopped.level == 0.0 && stopped.beat == 0.0);
        assert_eq!(stopped.time, quiet.time, "drips stay where they were");
        assert_eq!(thrown(cx), 0, "the glass is wiped");
    });
}

#[gpui::test]
fn the_setting_picks_how_much_moves(cx: &mut TestAppContext) {
    cx.update(|cx| {
        set_bleeding(Bleeding::Seep, cx);
        play(LOUD, 10, cx);
        let seep = pulse(cx);
        assert!(seep.flowing && seep.level == 0.0 && seep.beat == 0.0);
        assert!(seep.time > 0.0 && seep.time < 0.5);
        assert_eq!(thrown(cx), 0);
        set_bleeding(Bleeding::Dry, cx);
        play(LOUD, 10, cx);
        assert_eq!(
            pulse(cx),
            Pulse {
                time: seep.time,
                ..Pulse::default()
            }
        );
        set_bleeding(Bleeding::Hemorrhage, cx);
        assert!(feed(LOUD, 0.05, cx), "a spatter lands");
        assert!(!feed(LOUD, 0.05, cx), "and stays as it is");
        play(LOUD, 400, cx);
        assert!((1..=MAX_SPATTERS).contains(&thrown(cx)));
        cx.set_reduce_motion(true);
        assert!(!pulse(cx).flowing, "reduced motion is Dry");
    });
}

#[test]
fn colored_sheets_stay_within_their_memory() {
    let inks = |count: u32| {
        (0..count).map(|index| Ink::wet(gpui::hsla(0.0, 0.8, 0.1 + index as f32 / 300.0, 1.0)))
    };
    let few = shelved(inks(4));
    assert!(
        few > 0 && shelved(inks(4).chain(inks(4))) == few,
        "each is made once"
    );
    let many = shelved(inks(240));
    assert!(
        many > MAX_BAKED_BYTES / 2 && many <= MAX_BAKED_BYTES,
        "{many}"
    );
}
