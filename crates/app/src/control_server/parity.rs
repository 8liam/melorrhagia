//! Plays the request script of `daw/parity.sh live` and writes the answers
//! down, for comparison with those of the Blood port.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use gpui::TestAppContext;

use super::tests::{init, serve_until, start};

/// The folder of the script. Without it there is nothing to do.
const FOLDER_ENV: &str = "MELORRHAGIA_LIVE_PARITY";
const SCRIPT: &str = "script.jsonl";
const ANSWERS: &str = "rust.jsonl";
/// The files the script works on.
const WORK: &str = "work";
/// How script and answers name the work folder and the settings folder.
const WORK_MARK: &str = "@@";
const SETTINGS_MARK: &str = "##";

#[gpui::test]
fn the_script_of_the_blood_port_is_answered(cx: &mut TestAppContext) {
    let Some(folder) = std::env::var_os(FOLDER_ENV).map(PathBuf::from) else {
        return;
    };
    init(cx);
    cx.update(crate::audio::init_without_devices);
    let settings = studio_utils::paths::isolate_config_dir();
    // macOS reaches its temporary folder through a link, and some answers
    // have the path behind it, which contains the other one.
    let real_settings = settings.canonicalize().unwrap();
    let marks = [
        (WORK_MARK, folder.join(WORK).display().to_string()),
        (SETTINGS_MARK, real_settings.display().to_string()),
        (SETTINGS_MARK, settings.display().to_string()),
    ];
    let script = std::fs::read_to_string(folder.join(SCRIPT)).unwrap();
    let (_dir, server, queue) = start();
    let mut writer = UnixStream::connect(&server.path).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut answers = String::new();
    for line in script.lines() {
        let here = marks.iter().fold(line.to_owned(), |line, (mark, path)| {
            line.replace(mark, path)
        });
        writer.write_all(format!("{here}\n").as_bytes()).unwrap();
        let (done, replies) = mpsc::channel();
        let reading = thread::spawn(move || {
            let mut answer = String::new();
            reader.read_line(&mut answer).unwrap();
            done.send(answer).unwrap();
            reader
        });
        let answer = serve_until(&replies, &queue, cx);
        reader = reading.join().unwrap();
        answers += &marks
            .iter()
            .fold(answer, |answer, (mark, path)| answer.replace(path, mark));
        cx.run_until_parked();
    }
    std::fs::write(folder.join(ANSWERS), answers).unwrap();
}
