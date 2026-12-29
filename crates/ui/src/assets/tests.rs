use std::fs;
use std::path::{Path, PathBuf};

use gpui::AssetSource as _;
use gpui::assets::{AllAssets, IconName};

use super::Assets;
use super::config::BLOOD_ICONS;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_drawn_icon_replaces_the_bundled_one() {
    for (path, ours) in BLOOD_ICONS {
        let loaded = Assets.load(path).unwrap().unwrap();
        assert_eq!(&*loaded, *ours, "{path} is not our drawing");
        // Fails for a name the component library does not know.
        let bundled = AllAssets.load(path).unwrap().unwrap();
        assert_ne!(loaded, bundled, "{path} is the bundled drawing");
    }
}

#[test]
fn every_drawn_file_is_embedded_once() {
    let mut files: Vec<String> = fs::read_dir(Path::new(ROOT).join("assets/icons/blood"))
        .unwrap()
        .map(|entry| format!("icons/{}", entry.unwrap().file_name().display()))
        .collect();
    files.sort();
    let mut embedded: Vec<&str> = BLOOD_ICONS.iter().map(|(path, _)| *path).collect();
    embedded.sort();
    assert_eq!(embedded, files);
}

#[test]
fn every_icon_the_app_names_is_drawn() {
    let mut files = Vec::new();
    sources(&Path::new(ROOT).join("crates"), &mut files);
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        for after in text.split("IconName::").skip(1) {
            let name: String = after.chars().take_while(|c| c.is_alphanumeric()).collect();
            let Some(icon) = IconName::ALL
                .iter()
                .find(|icon| format!("{icon:?}") == name)
            else {
                continue;
            };
            let path = icon.path();
            assert!(
                BLOOD_ICONS.iter().any(|(drawn, _)| *drawn == path.as_ref()),
                "{} uses {path}, which scripts/blood/build-icons.py does not draw",
                file.display()
            );
        }
    }
}

#[test]
fn list_has_our_icons_and_no_doubles() {
    let listed = Assets.list("icons/").unwrap();
    let mut unique = listed.clone();
    unique.dedup();
    assert_eq!(listed, unique);
    for (path, _) in BLOOD_ICONS {
        assert!(listed.iter().any(|name| name.as_ref() == *path), "{path}");
    }
}
