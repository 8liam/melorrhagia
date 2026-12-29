//! Random scripts of commands on real projects: the answer to each command, the project after it and
//! the project after its undo, for the Blood code to repeat. Values come from the JSON schema of
//! `Command`, with ids, files and numbers chosen so that every command both works and fails.

mod facts;
mod maker;
mod start;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Serialize;
use studio_control::{ControlError, Response, command_schema};
use studio_core::Project;
use studio_project::load_project;

use crate::project::digest;
use crate::random::Random;
use facts::Facts;
use maker::Maker;
pub(crate) use start::{Files, bench};

const SCRIPTS: usize = 6_000;
/// Most commands of one script.
const LONGEST: usize = 7;

#[derive(Serialize)]
struct Script {
    start: &'static str,
    /// All commands run as one batch.
    batch: bool,
    steps: Vec<Step>,
}

#[derive(Serialize)]
struct Step {
    commands: Vec<String>,
    /// The response, or the code and message of the error.
    answer: String,
    /// Digest of the project afterwards, or empty when nothing changed.
    after: String,
    /// Digest of the project after the undo.
    undone: String,
    /// Every parameter value after a randomize. Logarithmic knobs go through `powf`, whose last bit
    /// depends on the maths library.
    values: Vec<f64>,
}

/// Writes the start projects, the files that commands name, and the scripts.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    let folder = fs::canonicalize(folder)?.join("scripts");
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    let packs = studio_library::packs::root();
    let packs = packs.map(|root| root.to_string_lossy().into_owned());
    fs::write(folder.join("packs"), packs.unwrap_or_default())?;
    let files = Files::write(&folder)?;
    let starts = [
        ("bench", bench(&files)?),
        ("new", Project::new_default()),
        (
            "night-drive",
            load_project(Path::new("assets/demo/night-drive.osp"))?.project,
        ),
        (
            "black-ice",
            load_project(Path::new("assets/demo/black-ice.osp"))?.project,
        ),
    ];
    for (name, project) in &starts {
        fs::write(
            folder.join(format!("{name}.json")),
            serde_json::to_vec(project)?,
        )?;
    }
    let schema = serde_json::to_value(command_schema())?;
    let mut maker = Maker {
        random: Random::new(0x1d87_2b41_a5c3_9e6f),
        schema: &schema,
        files: &files,
        facts: Facts::default(),
        op: String::new(),
        holder: String::new(),
    };
    let mut lines = Vec::with_capacity(SCRIPTS);
    let mut tally: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    for _ in 0..SCRIPTS {
        let (start, project) = &starts[match maker.random.below(20) {
            0 => 3,
            1 | 2 => 2,
            3..=6 => 1,
            _ => 0,
        }];
        let script = maker.script(start, project.clone(), &mut tally)?;
        lines.push(serde_json::to_string(&script)?);
    }
    fs::write(folder.join("scripts.jsonl"), lines.join("\n"))?;
    let counts: Vec<String> = tally
        .iter()
        .map(|(op, (worked, refused))| format!("{op} {worked} {refused}"))
        .collect();
    fs::write(folder.join("tally.txt"), counts.join("\n"))?;
    let commands = schema["oneOf"].as_array().map_or(0, Vec::len);
    if tally.len() < commands || tally.values().any(|(worked, _)| *worked == 0) {
        return Err("a command never worked in the random scripts, see tally.txt".into());
    }
    Ok(())
}

fn step(
    project: &Project,
    commands: Vec<String>,
    done: Result<studio_control::Applied, ControlError>,
) -> Result<Step, Box<dyn Error>> {
    let mut step = Step {
        commands,
        answer: String::new(),
        after: String::new(),
        undone: String::new(),
        values: Vec::new(),
    };
    match done {
        Ok(applied) => {
            step.answer = response_text(&applied.response)?;
            if let Some(undo) = applied.undo {
                step.after = digest(&serde_json::to_vec(project)?);
                if step.commands[0].contains("\"op\":\"randomize_processor\"") {
                    step.values = param_values(project);
                }
                let mut undone = project.clone();
                studio_core::apply(&mut undone, undo.inverse)
                    .map_err(|error| format!("undo of {:?}: {error}", step.commands))?;
                step.undone = format!("{} {}", undo.label.0, digest(&serde_json::to_vec(&undone)?));
            }
        }
        Err(error) => {
            step.answer = format!("{} {error}", serde_json::to_string(&error.code())?);
        }
    }
    Ok(step)
}

fn param_values(project: &Project) -> Vec<f64> {
    let configs = project.processors().map(|(_, config)| config);
    configs
        .flat_map(|config| &config.state.params)
        .map(|param| param.value)
        .collect()
}

fn response_text(response: &Response) -> Result<String, serde_json::Error> {
    serde_json::to_string(response)
}
