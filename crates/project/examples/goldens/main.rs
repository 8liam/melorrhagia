//! Writes golden data for the Blood port: what this Rust code makes of fixed inputs, for the Blood
//! code to reproduce. `daw/parity.sh` runs it and then compares.
//!
//!     cargo run --release -p studio-project --example goldens -- target/goldens project
//!     cargo run --release -p studio-project --example goldens -- --speed openstudio.delay kit.voices
//!     cargo run --release -p studio-project --example goldens -- --media-speed target/goldens/speed
//!     cargo run --release -p studio-project --example goldens -- --analysis-speed target/goldens/speed
//!     cargo run --release -p studio-project --example goldens -- --compile-speed target/goldens/speed
//!     cargo run --release -p studio-project --example goldens -- --flp-speed target/goldens/speed
//!     cargo run --release -p studio-project --example goldens -- --session-speed target/goldens/speed
//!     cargo run --release -p studio-project --example goldens -- --instances target/goldens/instances openstudio.prism

mod analysis;
mod audio;
mod chains;
mod compile;
mod compose;
mod control;
mod edits;
mod engine;
mod extra;
mod files;
mod flp;
mod flp_songs;
mod instances;
mod kit;
mod legacy;
mod maths;
mod media;
mod players;
mod presets;
mod project;
mod random;
mod session;

use std::error::Error;
use std::path::Path;

/// Writes one kind of golden data into a folder.
type Part = fn(&Path) -> Result<(), Box<dyn Error>>;

const PARTS: [(&str, Part); 18] = [
    ("maths", maths::write),
    ("kit", kit::write),
    ("audio", audio::write),
    ("project", project::write),
    ("edits", edits::write),
    ("files", files::write),
    ("media", media::write),
    ("engine", engine::write),
    ("export", engine::write_exports),
    ("compile", compile::write),
    ("compose", compose::write),
    ("analysis", analysis::write),
    ("presets", presets::write),
    ("preset-sound", presets::write_sounds),
    ("control", control::write),
    ("session", session::write),
    ("flp", flp::write),
    ("instances", instances::write),
];

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [flag, ids @ ..] if flag == "--speed" => audio::print_speed(ids),
        [flag] if flag == "--engine-speed" => engine::print_speed(),
        [flag, folder] if flag == "--read-packages" => files::read_packages(Path::new(folder)),
        [flag, folder] if flag == "--media-speed" => media::print_speed(Path::new(folder)),
        [flag, folder] if flag == "--compile-speed" => compile::print_speed(Path::new(folder)),
        [flag, folder] if flag == "--analysis-speed" => analysis::print_speed(Path::new(folder)),
        [flag, folder, name] if flag == "--instances" => {
            instances::print(Path::new(folder), name)
        }
        [flag, folder] if flag == "--session-speed" => session::print_speed(Path::new(folder)),
        [flag, folder] if flag == "--flp-speed" => flp::print_speed(Path::new(folder)),
        [folder, parts @ ..] => {
            let folder = Path::new(folder);
            for (name, write) in PARTS {
                if parts.is_empty() || parts.iter().any(|part| part == name) {
                    write(&folder.join(name))?;
                }
            }
            Ok(())
        }
        _ => Err(
            "usage: goldens FOLDER [PART...] | goldens --speed ID... | goldens --media-speed FOLDER | \
             goldens --analysis-speed FOLDER | goldens --compile-speed FOLDER | \
             goldens --flp-speed FOLDER | goldens --session-speed FOLDER | goldens --engine-speed | goldens --instances FOLDER NAME | \
             goldens --read-packages FOLDER"
                .into(),
        ),
    }
}
