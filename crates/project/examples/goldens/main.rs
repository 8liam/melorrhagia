//! Writes golden data for the Blood port: what this Rust code makes of fixed inputs, for the Blood
//! code to reproduce. `daw/parity.sh` runs it and then compares.
//!
//!     cargo run --release -p studio-project --example goldens -- target/goldens project
//!     cargo run --release -p studio-project --example goldens -- --speed openstudio.delay kit.voices

mod audio;
mod edits;
mod kit;
mod legacy;
mod maths;
mod project;
mod random;

use std::error::Error;
use std::path::Path;

/// Writes one kind of golden data into a folder.
type Part = fn(&Path) -> Result<(), Box<dyn Error>>;

const PARTS: [(&str, Part); 5] = [
    ("maths", maths::write),
    ("kit", kit::write),
    ("audio", audio::write),
    ("project", project::write),
    ("edits", edits::write),
];

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [flag, ids @ ..] if flag == "--speed" => audio::print_speed(ids),
        [folder, parts @ ..] => {
            let folder = Path::new(folder);
            for (name, write) in PARTS {
                if parts.is_empty() || parts.iter().any(|part| part == name) {
                    write(&folder.join(name))?;
                }
            }
            Ok(())
        }
        _ => Err("usage: goldens FOLDER [PART...] | goldens --speed ID...".into()),
    }
}
