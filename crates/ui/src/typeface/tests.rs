use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Font, FontRun, FontWeight, PlatformTextSystem, TestAppContext, font, px};

use super::config::FILES;
use super::{GUSH, HAND};

/// Characters in the source that may show in a system font, with the reason.
const FALLBACK: [(char, &str); 0] = [];

/// The text system of the platform. The macOS platform only starts on the main
/// thread, so its text system is built directly.
fn text_system() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    let system: Arc<dyn PlatformTextSystem> = Arc::new(gpui_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    let system = gpui::platform::current_platform(true).text_system();
    system
        .add_fonts(FILES.map(Cow::Borrowed).to_vec())
        .expect("the fonts load");
    system
}

fn weighted(family: &'static str, weight: FontWeight) -> Font {
    Font {
        weight,
        ..font(family)
    }
}

#[test]
fn both_families_resolve_with_their_weights() {
    let system = text_system();
    let names = system.all_font_names();
    for family in [HAND, GUSH] {
        assert!(names.iter().any(|name| name == family), "no {family}");
    }
    let ids = [
        weighted(HAND, FontWeight::NORMAL),
        weighted(HAND, FontWeight::SEMIBOLD),
        weighted(HAND, FontWeight::BOLD),
        weighted(GUSH, FontWeight::NORMAL),
    ]
    .map(|font| system.font_id(&font).expect("the font is found"));
    for (at, id) in ids.iter().enumerate() {
        assert!(!ids[..at].contains(id), "font {at} is a double");
    }
}

#[test]
fn digits_share_one_width_and_runs_leave_the_line_height_alone() {
    let system = text_system();
    for font in [
        weighted(HAND, FontWeight::NORMAL),
        weighted(HAND, FontWeight::SEMIBOLD),
        weighted(HAND, FontWeight::BOLD),
        weighted(GUSH, FontWeight::NORMAL),
    ] {
        let id = system.font_id(&font).expect("the font is found");
        let widths: Vec<f32> = ('0'..='9')
            .map(|digit| {
                let glyph = system.glyph_for_char(id, digit).expect("a digit");
                system.advance(id, glyph).expect("a width").width
            })
            .collect();
        assert!(widths.iter().all(|width| *width == widths[0]), "{widths:?}");
        let metrics = system.font_metrics(id);
        let height = (metrics.ascent - metrics.descent) / metrics.units_per_em as f32;
        // SF Pro has 1.18.
        assert!((1.15..1.2).contains(&height), "{height} em");
    }
}

#[test]
fn a_word_never_repeats_a_drawing() {
    let system = text_system();
    for (family, word, letter) in [
        (HAND, "assessed", 's'),
        (HAND, "10203040", '0'),
        (GUSH, "Hemorrhage", 'r'),
    ] {
        let font_id = system.font_id(&font(family)).expect("the font is found");
        let runs = [FontRun {
            len: word.len(),
            font_id,
        }];
        let line = system.layout_line(word, px(64.0), &runs);
        let mut drawn: Vec<u32> = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .filter(|glyph| word[glyph.index..].starts_with(letter))
            .map(|glyph| glyph.id.0)
            .collect();
        let count = drawn.len();
        assert_eq!(count, word.matches(letter).count(), "{word}");
        drawn.sort_unstable();
        drawn.dedup();
        assert_eq!(drawn.len(), count, "{word} repeats a drawing of {letter}");
    }
}

#[gpui::test]
fn the_theme_sets_all_text_in_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        crate::init(cx);
        for choice in studio_core::ThemeChoice::ALL {
            crate::set_theme(choice, cx);
            let theme = gpui::component::theme::Theme::global(cx);
            assert_eq!(theme.font_family, HAND);
            assert_eq!(theme.mono_font_family, HAND);
        }
    });
}

/// Every Rust file of the workspace that is not a test.
fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.contains("tests") || name == "examples" || name == "benches" {
            continue;
        }
        if path.is_dir() {
            sources(&path, found);
        } else if name.ends_with(".rs") {
            found.push(path);
        }
    }
}

/// The characters outside ASCII that a line of code holds, written out or as
/// `\u{..}`. Comments do not count.
fn characters(line: &str) -> Vec<char> {
    let code = line.split("// ").next().unwrap_or_default();
    if code.trim_start().starts_with("//") {
        return Vec::new();
    }
    let escaped = code.split("\\u{").skip(1).filter_map(|rest| {
        let digits = rest.split('}').next()?;
        char::from_u32(u32::from_str_radix(digits, 16).ok()?)
    });
    code.chars()
        .chain(escaped)
        .filter(|character| !character.is_ascii() && !character.is_control())
        .collect()
}

#[test]
fn every_character_of_the_interface_has_a_glyph() {
    let mut files = Vec::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    sources(&crates, &mut files);
    assert!(files.len() > 100, "the sources were not found");
    let mut wanted: BTreeMap<char, PathBuf> = (' '..='~').map(|c| (c, PathBuf::new())).collect();
    for file in files {
        let text = fs::read_to_string(&file).expect("a source file");
        for character in text.lines().flat_map(characters) {
            wanted.entry(character).or_insert_with(|| file.clone());
        }
    }
    let system = text_system();
    for family in [HAND, GUSH] {
        let id = system.font_id(&font(family)).expect("the font is found");
        let missing: Vec<_> = wanted
            .iter()
            .filter(|(character, _)| {
                system.glyph_for_char(id, **character).is_none()
                    && !FALLBACK.iter().any(|(known, _)| known == *character)
            })
            .collect();
        assert!(missing.is_empty(), "{family} lacks {missing:?}");
    }
}
