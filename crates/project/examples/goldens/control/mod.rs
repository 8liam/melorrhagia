//! The control protocol: schemas, requests, answers and errors, for the Blood code to repeat.

mod errors;
mod schemas;
mod scripts;
mod wire;

pub(crate) use scripts::{Files, bench};

use std::error::Error;
use std::fs;
use std::path::Path;

/// Writes every golden file of the control layer.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    schemas::write(folder)?;
    wire::write(folder)?;
    errors::write(folder)?;
    scripts::write(folder)?;
    Ok(())
}
