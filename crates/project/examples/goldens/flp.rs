//! What the Rust code makes of FL Studio projects: the songs of `flp_songs` imported, and thousands
//! of damaged copies that are either refused or imported.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Serialize;
use studio_library::packs;
use studio_project::{import_flp, save_project};

use crate::flp_songs;
use crate::media::time;
use crate::project::digest;
use crate::random::Random;

/// Truncation points per song.
const CUTS: usize = 24;
/// Single-byte changes per song.
const FLIPS: usize = 120;
/// Changes of a few bytes to others, which may be fewer or more.
const SPLICES: usize = 80;
const SPLICE_MAX: usize = 9;
/// Changes of four bytes to a number at the edge of what fits.
const EDGES: usize = 60;
const EDGE_NUMBERS: [u32; 6] = [0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff, 0x7f80_0000];

#[derive(Serialize)]
struct Index {
    /// The installed packs, which hold the stand-ins for factory samples.
    packs: Option<String>,
    songs: Vec<Song>,
}

#[derive(Serialize)]
struct Song {
    /// Name in the folders `in` and `out`.
    name: String,
    warnings: Vec<String>,
    missing: Vec<u64>,
    damages: Vec<Damage>,
}

/// The song with bytes `from..to` replaced.
#[derive(Serialize)]
struct Damage {
    from: usize,
    to: usize,
    with: Vec<u8>,
    /// The digest of the saved project, its warnings and missing samples, or why it is refused.
    answer: String,
}

impl Damage {
    fn new(from: usize, to: usize, with: Vec<u8>) -> Self {
        Self {
            from,
            to,
            with,
            answer: String::new(),
        }
    }
}

pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    for name in ["in", "out"] {
        fs::create_dir_all(folder.join(name))?;
    }
    fs::write(folder.join("in/Vox.wav"), flp_songs::wav(48_000, 480))?;
    fs::write(folder.join("in/Warm Strings.sf2"), b"RIFF")?;
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let mut songs = Vec::new();
    for (name, bytes) in flp_songs::all() {
        let input = folder.join("in").join(format!("{name}.flp"));
        fs::write(&input, &bytes)?;
        let imported = import_flp(&input)?;
        save_project(
            &imported.project,
            &folder.join("out").join(format!("{name}.osp")),
        )?;
        let mut damages = damages(&bytes, &mut random);
        for damage in &mut damages {
            let copy = [&bytes[..damage.from], &damage.with, &bytes[damage.to..]].concat();
            damage.answer = answer(folder, &copy)?;
        }
        songs.push(Song {
            name: name.to_owned(),
            warnings: imported.warnings,
            missing: imported.missing_samples.iter().map(|id| id.0).collect(),
            damages,
        });
    }
    let index = Index {
        packs: packs::root().map(|root| root.to_string_lossy().into_owned()),
        songs,
    };
    fs::write(folder.join("index.json"), serde_json::to_vec(&index)?)?;
    Ok(())
}

/// Imports `bytes` as a file beside the songs, so it finds the same samples.
fn answer(folder: &Path, bytes: &[u8]) -> Result<String, Box<dyn Error>> {
    let input = folder.join("in/damaged.flp");
    let output = folder.join("out/damaged.osp");
    fs::write(&input, bytes)?;
    let imported = match import_flp(&input) {
        Ok(imported) => imported,
        Err(error) => return Ok(error.to_string()),
    };
    save_project(&imported.project, &output)?;
    let mut all = fs::read(output)?;
    for warning in &imported.warnings {
        all.extend(warning.bytes());
        all.push(b'\n');
    }
    for id in &imported.missing_samples {
        all.extend(id.0.to_string().bytes());
        all.push(b'\n');
    }
    Ok(digest(&all))
}

fn damages(bytes: &[u8], random: &mut Random) -> Vec<Damage> {
    let mut damages: Vec<Damage> = (0..CUTS)
        .map(|cut| Damage::new(cut * bytes.len() / CUTS, bytes.len(), Vec::new()))
        .collect();
    for _ in 0..FLIPS {
        let at = random.below(bytes.len());
        damages.push(Damage::new(at, at + 1, vec![random.step() as u8]));
    }
    for _ in 0..SPLICES {
        let from = random.below(bytes.len());
        let to = (from + random.below(SPLICE_MAX)).min(bytes.len());
        let with = (0..random.below(SPLICE_MAX))
            .map(|_| random.step() as u8)
            .collect();
        damages.push(Damage::new(from, to, with));
    }
    for _ in 0..EDGES {
        let from = random.below(bytes.len());
        let number = random.pick(&EDGE_NUMBERS).to_le_bytes();
        damages.push(Damage::new(
            from,
            (from + number.len()).min(bytes.len()),
            number.to_vec(),
        ));
    }
    damages
}

/// Times the import of a large project.
pub fn print_speed(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let file = folder.join("large.flp");
    fs::write(&file, flp_songs::large())?;
    time("import large.flp", || import_flp(&file));
    Ok(())
}
