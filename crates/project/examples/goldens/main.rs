//! Writes golden data for the Blood port: what this Rust code makes of fixed inputs, for the Blood
//! code to reproduce. `daw/parity.sh` runs it and then compares.
//!
//!     cargo run --release -p studio-project --example goldens -- target/goldens
//!     cargo run --release -p studio-project --example goldens -- --speed openstudio.delay
//!     cargo run --release -p studio-project --example goldens -- --media-speed target/goldens/speed

mod audio;
mod maths;
mod media;

use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [flag, ids @ ..] if flag == "--speed" => audio::print_speed(ids),
        [flag, folder] if flag == "--media-speed" => media::print_speed(Path::new(folder)),
        [folder] => {
            let folder = Path::new(folder);
            maths::write(&folder.join("maths"))?;
            audio::write(&folder.join("audio"))?;
            media::write(&folder.join("media"))
        }
        _ => Err(
            "usage: goldens FOLDER | goldens --speed ID... | goldens --media-speed FOLDER".into(),
        ),
    }
}
