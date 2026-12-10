//! Opacité du fond, et le dernier lieu / niveau lus dans le journal.

use crate::journal::Progress;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_OPACITY: f64 = 0.2;
pub const MIN_OPACITY: f64 = 0.05;
pub const MAX_OPACITY: f64 = 0.8;

#[derive(Debug, Serialize, Deserialize)]
struct FileBody {
    opacity: f64,
    #[serde(default)]
    progress: Progress,
}

pub fn clamp_opacity(value: f64) -> f64 {
    if !value.is_finite() {
        return DEFAULT_OPACITY;
    }
    value.clamp(MIN_OPACITY, MAX_OPACITY)
}

pub fn settings_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .map_err(|_| "APPDATA est absent, le réglage d'opacité ne peut pas être écrit".to_string())?;
    Ok(PathBuf::from(base)
        .join("poe_campain_helper")
        .join("settings.json"))
}

pub fn load() -> (f64, Progress) {
    let path = match settings_path() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return (DEFAULT_OPACITY, Progress::default());
        }
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_file(&text, &path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            (DEFAULT_OPACITY, Progress::default())
        }
        Err(error) => {
            eprintln!("lecture {} : {error}", path.display());
            (DEFAULT_OPACITY, Progress::default())
        }
    }
}

pub fn store(opacity: f64, progress: &Progress) -> Result<(), String> {
    let path = settings_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("création de {} : {error}", parent.display()))?;
    }
    let body = serde_json::to_string_pretty(&FileBody {
        opacity: clamp_opacity(opacity),
        progress: progress.clone(),
    })
    .map_err(|error| format!("sérialisation des réglages : {error}"))?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, body)
        .map_err(|error| format!("écriture de {} : {error}", temporary.display()))?;
    std::fs::rename(&temporary, &path)
        .map_err(|error| format!("renommage vers {} : {error}", path.display()))?;
    Ok(())
}

fn parse_file(text: &str, path: &Path) -> (f64, Progress) {
    match serde_json::from_str::<FileBody>(text) {
        Ok(body) => (clamp_opacity(body.opacity), body.progress),
        Err(error) => {
            eprintln!("analyse de {} : {error}", path.display());
            (DEFAULT_OPACITY, Progress::default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_replaces_non_finite() {
        assert_eq!(clamp_opacity(0.2), 0.2);
        assert_eq!(clamp_opacity(0.01), MIN_OPACITY);
        assert_eq!(clamp_opacity(0.95), MAX_OPACITY);
        assert_eq!(clamp_opacity(f64::NAN), DEFAULT_OPACITY);
    }

    #[test]
    fn parse_clamps_stored_value() {
        let path = Path::new("settings.json");
        assert_eq!(parse_file(r#"{"opacity": 1.4}"#, path).0, MAX_OPACITY);
        assert_eq!(parse_file("{}", path).0, DEFAULT_OPACITY);
    }

    #[test]
    fn opacity_file_without_progress_still_loads() {
        let path = Path::new("settings.json");
        let (opacity, progress) = parse_file(r#"{"opacity": 0.18}"#, path);
        assert_eq!(opacity, 0.18);
        assert!(progress.zone_name.is_empty());
        assert!(progress.levels.is_empty());
    }
}
