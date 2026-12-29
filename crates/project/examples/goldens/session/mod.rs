//! Sessions without a window: requests one after another, the line that answers each, the project
//! after it and the files it leaves, for the Blood code to repeat.
//!
//! Both programs work in the same folder with the same files in it, one after the other, because a
//! slicer keeps the path of its sound inside a blob. The requests and answers say `@@` for that
//! folder, and `##` for the settings folder.

mod stories;
mod wild;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};
use studio_control::{
    Outcome, Query, RequestId, RequestPayload, ResponseEnvelope, Session, encode_line, query,
};
use studio_core::Project;
use studio_plugin::Registry;
use studio_project::{load_project, save_project};
use studio_utils::paths::config_dir;

use crate::control::{Files, bench};
use crate::media;
use crate::project::digest;

const FOLDER: &str = "@@";
const SETTINGS: &str = "##";
/// Steps in a velocity of 1 that the digest tells apart. The velocity of a heard note can differ in
/// its last digit.
const VELOCITY_STEPS: f32 = 10_000.0;
/// Fewest runs of each timed part, and the time it gets.
const RUNS: u32 = 3;
const TIME_PER_PART: Duration = Duration::from_millis(1_500);

/// Requests to one session.
#[derive(Serialize)]
struct Story {
    name: &'static str,
    steps: Vec<Step>,
}

#[derive(Serialize)]
struct Step {
    request: String,
    /// The line that goes back to the client.
    answer: String,
    /// Digest of the project afterwards.
    after: String,
}

/// Runs a story and writes it down.
struct Teller {
    session: Session,
    folder: String,
    settings: String,
    steps: Vec<Step>,
}

impl Teller {
    fn new(folder: &Path) -> Self {
        let registry = Arc::new(Registry::with_builtins());
        Self {
            session: Session::new(registry).with_templates_dir(folder.join("templates")),
            folder: folder.display().to_string(),
            settings: config_dir()
                .map_or_else(|_| SETTINGS.into(), |dir| dir.display().to_string()),
            steps: Vec::new(),
        }
    }

    /// Sends a request and gives the response, or null when it was refused.
    fn ask(&mut self, request: Value) -> Result<Value, Box<dyn Error>> {
        let request = request.to_string();
        let sent = request
            .replace(FOLDER, &self.folder)
            .replace(SETTINGS, &self.settings);
        let result = match serde_json::from_str::<RequestPayload>(&sent) {
            Ok(payload) => self.session.handle(payload),
            Err(error) => Err(error.into()),
        };
        let envelope = ResponseEnvelope::new(RequestId(self.steps.len() as u64), result);
        let line = self.placeless(&encode_line(&envelope)?);
        let mut project = self.session.project().clone();
        project.meta.created_unix_secs = 0;
        round_velocities(&mut project);
        let project = self.placeless(&serde_json::to_string(&project)?);
        self.steps.push(Step {
            request,
            answer: line,
            after: digest(project.as_bytes()),
        });
        match envelope.result {
            Outcome::Ok(response) => Ok(serde_json::to_value(response)?),
            Outcome::Error(_) => Ok(Value::Null),
        }
    }

    /// Sends a request that must work.
    fn must(&mut self, request: Value) -> Result<Value, Box<dyn Error>> {
        let shown = request.to_string();
        let answer = self.ask(request)?;
        if answer.is_null() {
            let refusal = self.steps.last().map(|step| step.answer.clone());
            return Err(format!("{shown} was refused: {}", refusal.unwrap_or_default()).into());
        }
        Ok(answer)
    }

    fn command(&mut self, command: Value) -> Result<Value, Box<dyn Error>> {
        self.must(json!({"command": command}))
    }

    fn session(&mut self, command: Value) -> Result<Value, Box<dyn Error>> {
        self.must(json!({"session": command}))
    }

    /// Sends a session request that may be refused.
    fn attempt(&mut self, command: Value) -> Result<Value, Box<dyn Error>> {
        self.ask(json!({"session": command}))
    }

    fn placeless(&self, text: &str) -> String {
        text.replace(&self.folder, FOLDER)
            .replace(&self.settings, SETTINGS)
    }

    fn project(&self) -> &Project {
        self.session.project()
    }
}

type Tale = fn(&mut Teller) -> Result<(), Box<dyn Error>>;

const TALES: [(&str, Tale); 14] = [
    ("start", stories::start),
    ("processors", stories::processors),
    ("bench", stories::bench),
    ("night-drive", stories::night_drive),
    ("black-ice", stories::black_ice),
    ("renders", stories::renders),
    ("bounces", stories::bounces),
    ("resample", stories::resample),
    ("files", stories::files),
    ("isolation", stories::isolation),
    ("wild-chops", wild::chops),
    ("wild-notes", wild::notes),
    ("wild-edits", wild::edits),
    ("wild-pitch", wild::pitch),
];

/// Tells every story. `rust` keeps the files that Rust wrote, and `work` holds the files that Rust
/// started with, in the same place.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)?;
    let folder = fs::canonicalize(folder)?;
    let packs = studio_library::packs::root();
    let packs = packs.map(|root| root.to_string_lossy().into_owned());
    fs::write(folder.join("packs"), packs.unwrap_or_default())?;
    let mut told = Vec::new();
    for (name, tale) in TALES {
        let place = folder.join("work").join(name);
        fs::create_dir_all(&place)?;
        write_inputs(&place)?;
        let fresh = folder.join("fresh").join(name);
        copy_inputs(&place, &fresh)?;
        for stems in stories::STEM_FOLDERS {
            fs::create_dir(place.join(stems))?;
            fs::create_dir(fresh.join(stems))?;
        }
        let mut teller = Teller::new(&place);
        tale(&mut teller).map_err(|error| format!("{name}: {error}"))?;
        teller.session(json!({"op": "save", "path": "@@/end.osp"}))?;
        fs::create_dir_all(folder.join("rust"))?;
        fs::rename(&place, folder.join("rust").join(name))?;
        fs::rename(&fresh, &place)?;
        told.push(serde_json::to_string(&Story {
            name,
            steps: teller.steps,
        })?);
    }
    fs::remove_dir(folder.join("fresh"))?;
    fs::write(folder.join("stories.jsonl"), told.join("\n"))?;
    Ok(())
}

/// The sounds, songs and projects that requests name.
fn write_inputs(folder: &Path) -> Result<(), Box<dyn Error>> {
    let files = Files::write(folder)?;
    save_project(&bench(&files)?, &folder.join("bench.osp"))?;
    for (name, audio) in [("voice.wav", media::voice()), ("loop.wav", media::signal())] {
        write_float(&folder.join(name), audio.sample_rate, &audio.planes)?;
    }
    write_float(&folder.join("silent.wav"), 44_100, &[vec![0.0; 22_050]])?;
    for name in ["night-drive.osp", "black-ice.osp"] {
        fs::copy(Path::new("assets/demo").join(name), folder.join(name))?;
    }
    fs::write(folder.join("broken.osp"), "{\"format_version\": 4")?;
    fs::write(folder.join("later.osp"), "{\"format_version\": 4000}")?;
    fs::write(folder.join("tiny.flp"), tiny_flp()?)?;
    fs::write(folder.join("broken.flp"), "FLhd")?;
    Ok(())
}

fn write_float(path: &Path, rate: u32, planes: &[Vec<f32>]) -> Result<(), Box<dyn Error>> {
    let spec = hound::WavSpec {
        channels: u16::try_from(planes.len())?,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for frame in 0..planes[0].len() {
        for plane in planes {
            writer.write_sample(plane[frame])?;
        }
    }
    writer.finalize()?;
    Ok(())
}

/// An FL Studio 9 project at 120 BPM, with one sampler channel and one note.
fn tiny_flp() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut events = Vec::new();
    for (id, value) in [(199_u8, "9.0.0"), (192, "Kick")] {
        events.extend([id, u8::try_from(value.len() + 1)?]);
        events.extend(value.as_bytes());
        events.push(0);
        if id == 199 {
            events.extend([66, 120, 0, 64, 0, 0, 21, 0]);
        }
    }
    events.extend([65, 1, 0, 224, 24, 0, 0, 0, 0, 0, 0x40, 0, 0, 96, 0, 0, 0]);
    events.extend([60, 0, 0, 0, 120, 0, 64, 0, 64, 100, 128, 128]);
    let mut file = b"FLhd\x06\0\0\0\0\0\x01\0\x60\0FLdt".to_vec();
    file.extend(u32::try_from(events.len())?.to_le_bytes());
    file.extend(events);
    Ok(file)
}

fn copy_inputs(from: &Path, to: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        fs::copy(entry.path(), to.join(entry.file_name()))?;
    }
    Ok(())
}

fn round_velocities(project: &mut Project) {
    let lanes = project
        .patterns
        .iter_mut()
        .flat_map(|pattern| &mut pattern.lanes);
    for note in lanes.flat_map(|lane| &mut lane.notes) {
        note.velocity = (note.velocity * VELOCITY_STEPS).round() / VELOCITY_STEPS;
    }
}

/// Prints how long a snapshot of `black-ice`, the parameters of every processor, a render and a
/// chop take, for `daw/parity` to print next to its own.
pub fn print_speed(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let folder = fs::canonicalize(folder)?;
    write_float(&folder.join("voice.wav"), 48_000, &media::voice().planes)?;
    let big = load_project(Path::new("assets/demo/black-ice.osp"))?.project;
    fast("snapshot of black-ice", || {
        query(&big, Query::Snapshot).map(drop)
    })?;
    fast("snapshot of black-ice as a line", || {
        let answer = query(&big, Query::Snapshot);
        encode_line(&ResponseEnvelope::new(RequestId(1), answer)).map(drop)
    })?;
    let mut session = Session::new(Arc::new(Registry::with_builtins()));
    let mut run = |name: &str, requests: &[Value]| -> Result<(), Box<dyn Error>> {
        let payloads: Vec<RequestPayload> = requests
            .iter()
            .map(|request| serde_json::from_value(request.clone()))
            .collect::<Result<_, _>>()?;
        fast(name, || {
            for payload in &payloads {
                let answer = Ok(session.handle(payload.clone())?);
                std::hint::black_box(encode_line(&ResponseEnvelope::new(RequestId(1), answer))?);
            }
            Ok::<_, studio_control::ControlError>(())
        })
    };
    run(
        "list of processors",
        &[json!({"catalog": {"query": "processors"}})],
    )?;
    let params: Vec<Value> = stories::BUILTINS
        .iter()
        .filter(|id| !stories::NEEDS_FILES.contains(id))
        .map(|id| json!({"catalog": {"query": "processor_params", "processor": id}}))
        .collect();
    run("parameters of every processor", &params)?;
    let voice = json!({"from": "file", "path": folder.join("voice.wav")});
    let analyze = json!({"session": {"op": "analyze_audio", "source": voice}});
    run("analysis of a voice", &[analyze])?;
    let demo = PathBuf::from("assets/demo/night-drive.osp").canonicalize()?;
    let out = folder.join("rust.wav");
    let open = json!({"session": {"op": "open", "path": demo}});
    let render = json!({"session": {"op": "render", "path": out}});
    run("open and render night-drive", &[open, render])
}

/// Prints the fastest of several runs in milliseconds.
fn fast<E: Error + 'static>(
    name: &str,
    mut work: impl FnMut() -> Result<(), E>,
) -> Result<(), Box<dyn Error>> {
    let begin = Instant::now();
    let (mut best, mut runs) = (f64::INFINITY, 0);
    while runs < RUNS || begin.elapsed() < TIME_PER_PART {
        let start = Instant::now();
        work()?;
        best = best.min(start.elapsed().as_secs_f64() * 1_000.0);
        runs += 1;
    }
    println!("{name}, {best:.4} ms");
    Ok(())
}
