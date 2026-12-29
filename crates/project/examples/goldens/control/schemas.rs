//! JSON schemas, as schemars derives them from the types of the control crate.

use std::error::Error;
use std::fs;
use std::path::Path;

/// Writes the schemas of a request, a command and a response, each on one line.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    let schemas = [
        ("request", studio_control::request_schema()),
        ("command", studio_control::command_schema()),
        ("response", studio_control::response_schema()),
    ];
    for (name, schema) in schemas {
        fs::write(
            folder.join(format!("schema-{name}.json")),
            serde_json::to_string(&schema)?,
        )?;
    }
    Ok(())
}
