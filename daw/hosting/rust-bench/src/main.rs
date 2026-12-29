//! What `hosting.proof` measures and prints, through the Rust hosts, for `compare.py`.
//!
//! Takes the same `facts`, `bench` and `sandbox` with targets, and the same `catalog`. The binary is also
//! the helper of its own sandbox and the scanner of its own scans.

mod facts;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use studio_host_common::PluginDescriptor;
use studio_hosting::{
    CatalogEntry, PluginCatalog, Sandbox, ScanMode, registry_with_plugins, request_realtime,
    run_sandbox_helper, run_scan_child, scan,
};
use studio_plugin::{
    Event, EventKind, NoteEvent, ProcessBlock, ProcessSetup, Processor, ProcessorConfig,
    ProcessorInstance, TransportInfo,
};

const SETUP: ProcessSetup = ProcessSetup {
    sample_rate: 48_000,
    max_block_frames: FRAMES,
};
const FRAMES: usize = 128;
const BLOCKS: usize = 3000;
const WARM_UP: usize = 200;
const INPUT: f32 = 0.25;

/// Counts allocations of the calling thread, as `std.perf.heap_allocs` does in Blood.
struct Counting;

thread_local!(static ALLOCS: Cell<u64> = const { Cell::new(0) });

// SAFETY: every call goes to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller's contract.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Some(code) = run_sandbox_helper(&args).or_else(|| run_scan_child(&args)) {
        return code;
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((command, targets)) if command == "bench" => {
            targets.iter().try_for_each(|target| bench(target))
        }
        Some((command, targets)) if command == "facts" => {
            targets.iter().try_for_each(|target| facts::show(target))
        }
        Some((command, targets)) if command == "sandbox" => {
            targets.iter().try_for_each(|target| bench_sandbox(target))
        }
        Some((command, rest)) if command == "catalog" => {
            print_catalog(rest.first().is_some_and(|word| word == "cached"))
        }
        _ => Err("usage: rust-bench facts|bench|sandbox TARGET... | catalog [cached]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn open(
    plugin: PluginDescriptor,
    sandbox: Option<&Sandbox>,
) -> Result<ProcessorInstance, Box<dyn Error>> {
    let config = ProcessorConfig::new(plugin.processor_id());
    let catalog = PluginCatalog {
        entries: vec![CatalogEntry {
            format: plugin.format,
            path: PathBuf::new(),
            modified: 0,
            result: Ok(vec![plugin]),
        }],
    };
    Ok(registry_with_plugins(&catalog, sandbox).instantiate(&config, &SETUP)?)
}

fn print_catalog(cached: bool) -> Result<(), Box<dyn Error>> {
    let mode = if cached {
        ScanMode::CacheOnly
    } else {
        ScanMode::Child {
            exe: std::env::current_exe()?,
            force: true,
        }
    };
    for plugin in scan(&mode).plugins() {
        println!("{}", serde_json::to_string(plugin)?);
    }
    Ok(())
}

fn bench(target: &str) -> Result<(), Box<dyn Error>> {
    let mut plugin = open(descriptor(target)?, None)?;
    let times = measure(plugin.processor.as_mut(), false);
    report("in process", &times);
    Ok(())
}

/// Both sides run with the scheduling an audio device gives its thread.
fn bench_sandbox(target: &str) -> Result<(), Box<dyn Error>> {
    let sandbox = Sandbox {
        helper: std::env::current_exe()?,
        by_default: true,
    };
    let mut plugin = open(descriptor(target)?, Some(&sandbox))?;
    request_realtime(period().as_nanos() as u64);
    for (paced, mode) in [(false, "back to back"), (true, "paced")] {
        let times = measure(plugin.processor.as_mut(), paced);
        report(mode, &times);
    }
    Ok(())
}

fn descriptor(target: &str) -> Result<PluginDescriptor, Box<dyn Error>> {
    let first = descriptors(target)?.into_iter().next();
    first.ok_or_else(|| format!("no plugin in {target}").into())
}

fn descriptors(target: &str) -> Result<Vec<PluginDescriptor>, Box<dyn Error>> {
    let path = Path::new(target);
    Ok(
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("clap") => studio_host_clap::scan_file(path).map_err(|error| error.reason)?,
            Some("vst3") => studio_host_vst3::scan_file(path).map_err(|error| error.reason)?,
            _ => studio_host_au::list_plugins()
                .into_iter()
                .filter(|plugin| plugin.format_id == target)
                .collect(),
        },
    )
}

struct Times {
    sorted: Vec<u128>,
    allocs: u64,
    missed: usize,
}

fn period() -> Duration {
    Duration::from_secs_f64(FRAMES as f64 / f64::from(SETUP.sample_rate))
}

fn measure(processor: &mut dyn Processor, paced: bool) -> Times {
    let input = vec![INPUT; FRAMES];
    let (mut left, mut right) = (vec![0.0; FRAMES], vec![0.0; FRAMES]);
    let note = [Event {
        offset: 0,
        kind: EventKind::NoteOn(NoteEvent {
            key: 69,
            velocity: 0.8,
            channel: 0,
            note_id: None,
            glide: Default::default(),
            fine_pitch: 0.0,
        }),
    }];
    let mut times = Times {
        sorted: Vec::with_capacity(BLOCKS),
        allocs: 0,
        missed: 0,
    };
    let mut due = Instant::now();
    for index in 0..WARM_UP + BLOCKS {
        due += period();
        if paced {
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
        let mut block = ProcessBlock {
            frames: FRAMES,
            inputs: [&input, &input],
            outputs: [&mut left, &mut right],
            sidechain: None,
            events: if index == 0 { &note } else { &[] },
            transport: TransportInfo {
                playing: true,
                tempo: 120.0,
                position_beats: 0.0,
                beats_per_bar: 4,
            },
        };
        let before = ALLOCS.with(Cell::get);
        let started = Instant::now();
        processor.process(&mut block);
        let took = started.elapsed().as_nanos();
        if index >= WARM_UP {
            times.allocs += ALLOCS.with(Cell::get) - before;
            times.sorted.push(took);
            times.missed += usize::from(left.iter().all(|sample| *sample == 0.0));
        }
    }
    times.sorted.sort_unstable();
    times
}

fn report(mode: &str, times: &Times) {
    println!(
        "| {mode} | {} | {} | {} | {} | {} | {} |",
        times.sorted.iter().sum::<u128>() / BLOCKS as u128,
        times.sorted[BLOCKS / 2],
        times.sorted[BLOCKS * 99 / 100],
        times.sorted[BLOCKS - 1],
        times.allocs,
        times.missed,
    );
}
