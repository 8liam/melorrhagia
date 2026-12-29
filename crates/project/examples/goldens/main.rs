//! Writes golden data for the Blood port: what this Rust code makes of fixed inputs, for the Blood
//! code to reproduce. `daw/parity.sh` runs it and then compares.
//!
//!     cargo run --release -p studio-project --example goldens -- target/goldens
//!     cargo run --release -p studio-project --example goldens -- --speed openstudio.delay kit.voices

mod audio;
mod kit;
mod legacy;
mod maths;

use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [flag, ids @ ..] if flag == "--speed" => audio::print_speed(ids),
        [folder] => {
            let folder = Path::new(folder);
            maths::write(&folder.join("maths"))?;
            kit::write(&folder.join("kit"))?;
            audio::write(&folder.join("audio"))
        }
        _ => Err("usage: goldens FOLDER | goldens --speed ID...".into()),
    }
}
