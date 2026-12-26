use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub free_combat: bool,
    pub steal_any_car: bool,
    pub kill_essential: bool,
    pub kill_allies: bool,
    pub free_karma: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            free_combat: true,
            steal_any_car: true,
            kill_essential: false,
            kill_allies: false,
            free_karma: false,
        }
    }
}

const DEFAULT_INI: &str = "\
; Classic Mode for VISE (ported from fxceless/bbc-mods)
; 1 = enabled, 0 = disabled. Changes are picked up live every 2 seconds.

; Guns work everywhere (no-weapon areas, calm zones, protected non-story targets).
free_combat = 1

; Steal any vehicle including locked and neighborhood cars (vanilla break-in minigame).
steal_any_car = 1

; Keep 0 to protect protagonists, companions, and story NPCs.
kill_essential = 0

; Keep 0 to protect mission allies.
kill_allies = 0

; Prevent negative reputation/relationship changes (0 by default if you use no_honor.luau).
free_karma = 0
";

pub fn config_path(dir: &Path) -> PathBuf {
    dir.join("classic_mode_vise.ini")
}

pub fn load_or_create(dir: &Path) -> (Config, Option<SystemTime>) {
    let path = config_path(dir);
    if !path.exists() {
        let _ = fs::write(&path, DEFAULT_INI);
    }
    let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
    let cfg = fs::read_to_string(&path)
        .map(|s| parse(&s))
        .unwrap_or_default();
    (cfg, mtime)
}

pub fn load_if_changed(dir: &Path, last_mtime: &mut Option<SystemTime>) -> Option<Config> {
    let path = config_path(dir);
    let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok()?;
    if *last_mtime == Some(mtime) {
        return None;
    }
    let text = fs::read_to_string(&path).ok()?;
    *last_mtime = Some(mtime);
    Some(parse(&text))
}

fn parse_bool(val: &str) -> Option<bool> {
    match val.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse(text: &str) -> Config {
    let mut cfg = Config::default();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with('[')
        {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let Some(b) = parse_bool(v) else {
            continue;
        };
        match k.trim().to_ascii_lowercase().as_str() {
            "free_combat" => cfg.free_combat = b,
            "steal_any_car" => cfg.steal_any_car = b,
            "kill_essential" => cfg.kill_essential = b,
            "kill_allies" => cfg.kill_allies = b,
            "free_karma" => cfg.free_karma = b,
            _ => {}
        }
    }
    cfg
}
