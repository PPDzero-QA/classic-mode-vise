use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static LOG_FILE: OnceLock<Mutex<Option<File>>> = OnceLock::new();
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn init(dir: &Path) {
    let path = dir.join("classic_mode_vise.log");
    let _ = LOG_PATH.set(path.clone());
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)
        .ok();
    let _ = LOG_FILE.set(Mutex::new(file));
}

pub fn write_line(level: &str, msg: &str) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Some(m) = LOG_FILE.get()
        && let Ok(mut guard) = m.lock()
        && let Some(file) = guard.as_mut()
    {
        let _ = writeln!(file, "[{secs}] [{level}] {msg}");
        let _ = file.flush();
    }
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::log::write_line("INFO", &format!($($arg)*));
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::log::write_line("WARN", &format!($($arg)*));
    };
}
