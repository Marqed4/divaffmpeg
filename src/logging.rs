//! Session log. One file per run in %LOCALAPPDATA%\DivaFFMPEG\log so the app works when
//! installed under Program Files (not writable) and regardless of the launch directory.
//! ffmpeg jobs append to the same file via the path returned by `init`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use chrono::Utc;

static LOG_FILE: OnceLock<PathBuf> = OnceLock::new();

fn log_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("DivaFFMPEG").join("log")
}

/// Creates this session's log file and returns its path. Failures are swallowed: logging
/// must never stop the app from starting. Calling twice returns the same path.
pub fn init() -> PathBuf {
    LOG_FILE
        .get_or_init(|| {
            let dir = log_dir();
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(format!("DivaFFMPEG-{}.log", Utc::now().format("%Y-%m-%d_%H-%M-%S")));
            let _ = OpenOptions::new().append(true).create(true).open(&path);
            path
        })
        .clone()
}

fn write_line(level: &str, msg: &str) {
    let Some(path) = LOG_FILE.get() else { return };
    if let Ok(mut f) = OpenOptions::new().append(true).create(true).open(path) {
        let _ = writeln!(f, "[{}] {level}: {msg}", Utc::now().format("%H:%M:%S"));
    }
}

pub fn info(msg: &str) {
    write_line("INFO", msg);
}

pub fn error(msg: &str) {
    write_line("ERROR", msg);
}

/// Last line of the session.
pub fn finish(msg: &str) {
    write_line("INFO", &format!("session end: {msg}"));
}
