//! What the Rust code makes of project files: every fixture and demo saved again, and thousands of
//! damaged copies that are either refused or loaded.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Serialize;
use studio_library::packs;
use studio_project::{load_project, save_project};

use crate::random::Random;

pub const SOURCES: [&str; 5] = [
    "assets/demo/night-drive.osp",
    "assets/demo/black-ice.osp",
    "crates/project/tests/fixtures/alpha1-screens.osp",
    "crates/project/tests/fixtures/v2-instrument-effect.osp",
    "crates/project/tests/fixtures/v3-night-drive.osp",
];
/// Truncation points per file.
const CUTS: usize = 32;
/// Single-byte changes per file.
const FLIPS: usize = 200;
/// Most numbers replaced per file, each by all of `NUMBERS`.
const FIELDS: usize = 60;
const NUMBERS: [&str; 7] = [
    "0",
    "-1",
    "4294967295",
    "18446744073709551615",
    "0.5",
    "1.0e300",
    "-1.0e300",
];

#[derive(Serialize)]
struct Index {
    /// The installed packs, which both sides resolve references against.
    packs: Option<String>,
    files: Vec<File>,
}

#[derive(Serialize)]
struct File {
    /// Name in the folders `in` and `out`.
    name: String,
    damages: Vec<Damage>,
}

/// The file with bytes `from..to` replaced.
#[derive(Serialize)]
struct Damage {
    from: usize,
    to: usize,
    with: Vec<u8>,
    /// Digest of the file saved again, `None` when it is refused.
    saved: Option<String>,
}

/// FNV-1a, which is quick to write in any language.
pub fn digest(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    for name in ["in", "out", "damaged"] {
        fs::create_dir_all(folder.join(name))?;
    }
    let mut files = Vec::new();
    let mut random = Random::new(0x9e37_79b9_7f4a_7c15);
    for source in SOURCES {
        let bytes = fs::read(source)?;
        let name = Path::new(source)
            .file_name()
            .ok_or("a source has no name")?
            .to_string_lossy()
            .into_owned();
        let input = folder.join("in").join(&name);
        fs::write(&input, &bytes)?;
        save_project(
            &load_project(&input)?.project,
            &folder.join("out").join(&name),
        )?;
        let mut damages = damages(&bytes, &mut random);
        for damage in &mut damages {
            damage.saved = saved_again(folder, &damage.applied(&bytes))?;
        }
        files.push(File { name, damages });
    }
    let index = Index {
        packs: packs::root().map(|root| root.to_string_lossy().into_owned()),
        files,
    };
    fs::write(folder.join("index.json"), serde_json::to_vec(&index)?)?;
    Ok(())
}

impl Damage {
    fn new(from: usize, to: usize, with: &[u8]) -> Self {
        Self {
            from,
            to,
            with: with.to_vec(),
            saved: None,
        }
    }

    fn applied(&self, bytes: &[u8]) -> Vec<u8> {
        [&bytes[..self.from], &self.with, &bytes[self.to..]].concat()
    }
}

fn saved_again(folder: &Path, bytes: &[u8]) -> Result<Option<String>, Box<dyn Error>> {
    let input = folder.join("damaged").join("in.osp");
    let output = folder.join("damaged").join("out.osp");
    fs::write(&input, bytes)?;
    let Ok(loaded) = load_project(&input) else {
        return Ok(None);
    };
    save_project(&loaded.project, &output)?;
    Ok(Some(digest(&fs::read(output)?)))
}

fn damages(bytes: &[u8], random: &mut Random) -> Vec<Damage> {
    let content = bytes.trim_ascii_end().len();
    let mut damages: Vec<Damage> = (0..CUTS)
        .map(|cut| Damage::new(cut * content / CUTS, bytes.len(), &[]))
        .collect();
    for _ in 0..FLIPS {
        let at = random.below(bytes.len());
        damages.push(Damage::new(at, at + 1, &[random.step() as u8]));
    }
    let numbers = numbers(bytes);
    let stride = numbers.len().div_ceil(FIELDS).max(1);
    for (from, to) in numbers.into_iter().step_by(stride) {
        for number in NUMBERS {
            damages.push(Damage::new(from, to, number.as_bytes()));
        }
    }
    damages
}

/// Where the numbers of a JSON text are.
fn numbers(bytes: &[u8]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'"' => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            b'-' | b'0'..=b'9' => {
                let from = at;
                while at < bytes.len()
                    && matches!(bytes[at], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                {
                    at += 1;
                }
                found.push((from, at));
            }
            _ => at += 1,
        }
    }
    found
}
