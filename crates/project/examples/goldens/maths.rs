//! What the platform's maths library answers, which Rust's `sin`, `exp` and the rest call. Each
//! file holds the inputs and then the results, as raw little-endian floats.

use std::error::Error;
use std::fs;
use std::path::Path;

const POINTS: usize = 200_000;

/// A function's name and range of inputs, and the function.
type Single = (&'static str, f32, f32, fn(f32) -> f32);
type Double = (&'static str, f64, f64, fn(f64) -> f64);

const SINGLE: [Single; 10] = [
    ("sin", -50.0, 50.0, f32::sin),
    ("cos", -50.0, 50.0, f32::cos),
    ("tan", -1.5, 1.5, f32::tan),
    ("tanh", -9.0, 9.0, f32::tanh),
    ("exp", -30.0, 30.0, f32::exp),
    ("exp2", -30.0, 30.0, f32::exp2),
    ("ln", 1.0e-6, 100.0, f32::ln),
    ("log10", 1.0e-6, 100.0, f32::log10),
    ("log2", 1.0e-6, 100.0, f32::log2),
    ("pow10", -5.0, 5.0, |x| 10.0_f32.powf(x)),
];
const DOUBLE: [Double; 10] = [
    ("sin", -50.0, 50.0, f64::sin),
    ("cos", -50.0, 50.0, f64::cos),
    ("tan", -1.5, 1.5, f64::tan),
    ("tanh", -20.0, 20.0, f64::tanh),
    ("exp", -30.0, 30.0, f64::exp),
    ("exp2", -30.0, 30.0, f64::exp2),
    ("ln", 1.0e-6, 100.0, f64::ln),
    ("log10", 1.0e-6, 100.0, f64::log10),
    ("log2", 1.0e-6, 100.0, f64::log2),
    ("pow10", -5.0, 5.0, |x| 10.0_f64.powf(x)),
];

pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let share = |index: usize| index as f64 / (POINTS - 1) as f64;
    for (name, low, high, function) in SINGLE {
        let inputs: Vec<f32> = (0..POINTS)
            .map(|index| low + (high - low) * share(index) as f32)
            .collect();
        let results = inputs.iter().map(|x| function(*x));
        let bytes: Vec<u8> = (inputs.iter().copied().chain(results))
            .flat_map(f32::to_le_bytes)
            .collect();
        fs::write(folder.join(format!("{name}.f32")), bytes)?;
    }
    for (name, low, high, function) in DOUBLE {
        let inputs: Vec<f64> = (0..POINTS)
            .map(|index| low + (high - low) * share(index))
            .collect();
        let results = inputs.iter().map(|x| function(*x));
        let bytes: Vec<u8> = (inputs.iter().copied().chain(results))
            .flat_map(f64::to_le_bytes)
            .collect();
        fs::write(folder.join(format!("{name}.f64")), bytes)?;
    }
    println!(
        "{} maths tables in {}",
        SINGLE.len() + DOUBLE.len(),
        folder.display()
    );
    Ok(())
}
