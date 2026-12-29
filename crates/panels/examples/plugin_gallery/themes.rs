//! The themes a capture covers and the words that pick them. The window
//! captures of `crates/app` use this file too.

use studio_core::ThemeChoice;

/// Name of each fixed theme and the name it had before, in the order of
/// `ThemeChoice::ALL`. The first one names the output folder.
const NAMES: [[&str; 2]; 4] = [
    ["clot", "dark"],
    ["gauze", "light"],
    ["flesh", "classic"],
    ["vein", "lagoon"],
];

/// Every theme but `System`, which shows one of the others.
fn all() -> impl Iterator<Item = (ThemeChoice, [&'static str; 2])> {
    ThemeChoice::ALL
        .into_iter()
        .filter(|choice| *choice != ThemeChoice::System)
        .zip(NAMES)
}

/// The themes named in `list`, as in `clot,light`, with their folder names.
/// All of them when it is empty.
pub fn parse(list: &str) -> Result<Vec<(ThemeChoice, &'static str)>, String> {
    if list.trim().is_empty() {
        return Ok(all().map(|(choice, [name, _])| (choice, name)).collect());
    }
    list.split(',')
        .map(|word| {
            let word = word.trim();
            all()
                .find(|(_, names)| names.iter().any(|name| name.eq_ignore_ascii_case(word)))
                .map(|(choice, [name, _])| (choice, name))
                .ok_or_else(|| format!("no theme is called '{word}'"))
        })
        .collect()
}
