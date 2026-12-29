//! Renders of the DSP the processors share. The pieces are in `studio_plugin`, which keeps that code
//! to itself.

use std::error::Error;
use std::fs;
use std::path::Path;

use studio_plugin::builtin::kit_goldens::PIECES;

use crate::audio::{FRAMES, INPUT_FILE, bytes, program};

/// Writes the input and what every piece makes of it.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let input = program(FRAMES);
    fs::write(folder.join(INPUT_FILE), bytes(&input))?;
    for (name, piece) in PIECES {
        fs::write(folder.join(format!("{name}.f32")), bytes(&piece(&input)))?;
    }
    println!("{} kit pieces in {}", PIECES.len(), folder.display());
    Ok(())
}
