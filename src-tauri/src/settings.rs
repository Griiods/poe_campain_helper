//! Opacité du fond, et le dernier lieu / niveau lus dans le journal.

use crate::journal::Progress;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_OPACITY: f64 = 0.2;
pub const MIN_OPACITY: f64 = 0.05;
pub const MAX_OPACITY: f64 = 0.8;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct FileBody {
    opacity: f64,
    #[serde(default)]
    progress: Progress,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    guide_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    square: Option<Frame>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notes: Option<Frame>,
    #[serde(default, skip_serializing_if = "is_false")]
    notes_open: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

pub struct Saved {
    pub opacity: f64,
    pub progress: Progress,
    pub guide_dir: Option<PathBuf>,
    pub square: Option<Frame>,
    pub notes: Option<Frame>,
    pub notes_open: bool,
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

pub fn load() -> Saved {
    let path = match settings_path() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return Saved::empty();
        }
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_file(&text, &path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Saved::empty(),
        Err(error) => {
            eprintln!("lecture {} : {error}", path.display());
            Saved::empty()
        }
    }
}

pub fn store(
    opacity: f64,
    progress: &Progress,
    guide_dir: Option<&Path>,
    square: Option<&Frame>,
    notes: Option<&Frame>,
    notes_open: bool,
) -> Result<(), String> {
    let path = settings_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("création de {} : {error}", parent.display()))?;
    }
    let guide_dir = guide_dir.and_then(|dir| {
        let value = dir.to_string_lossy().into_owned();
        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    });
    let body = serde_json::to_string_pretty(&FileBody {
        opacity: clamp_opacity(opacity),
        progress: progress.clone(),
        guide_dir,
        square: square.cloned().and_then(sane_frame),
        notes: notes.cloned().and_then(sane_frame),
        notes_open,
    })
    .map_err(|error| format!("sérialisation des réglages : {error}"))?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, body)
        .map_err(|error| format!("écriture de {} : {error}", temporary.display()))?;
    std::fs::rename(&temporary, &path)
        .map_err(|error| format!("renommage vers {} : {error}", path.display()))?;
    Ok(())
}

fn parse_file(text: &str, path: &Path) -> Saved {
    match serde_json::from_str::<FileBody>(text) {
        Ok(body) => Saved {
            opacity: clamp_opacity(body.opacity),
            progress: body.progress,
            guide_dir: body.guide_dir.and_then(guide_dir_from),
            square: body.square.and_then(sane_frame),
            notes: body.notes.and_then(sane_frame),
            notes_open: body.notes_open,
        },
        Err(error) => {
            eprintln!("analyse de {} : {error}", path.display());
            Saved::empty()
        }
    }
}

fn sane_frame(frame: Frame) -> Option<Frame> {
    if (80..=8000).contains(&frame.width) && (80..=8000).contains(&frame.height) {
        Some(frame)
    } else {
        None
    }
}

fn guide_dir_from(value: String) -> Option<PathBuf> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed))
    }
}

impl Saved {
    fn empty() -> Self {
        Self {
            opacity: DEFAULT_OPACITY,
            progress: Progress::default(),
            guide_dir: None,
            square: None,
            notes: None,
            notes_open: false,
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
        assert_eq!(parse_file(r#"{"opacity": 1.4}"#, path).opacity, MAX_OPACITY);
        assert_eq!(parse_file("{}", path).opacity, DEFAULT_OPACITY);
    }

    #[test]
    fn opacity_file_without_progress_still_loads() {
        let path = Path::new("settings.json");
        let saved = parse_file(r#"{"opacity": 0.18}"#, path);
        assert_eq!(saved.opacity, 0.18);
        assert!(saved.progress.zone_name.is_empty());
        assert!(saved.progress.levels.is_empty());
        assert!(saved.guide_dir.is_none());
    }

    #[test]
    fn guide_dir_is_kept_and_blank_is_absent() {
        let path = Path::new("settings.json");
        let saved = parse_file(r#"{"opacity": 0.55, "guide_dir": "C:/guides"}"#, path);
        assert_eq!(saved.guide_dir.unwrap(), PathBuf::from("C:/guides"));
        assert!(parse_file(r#"{"opacity": 0.55, "guide_dir": "  "}"#, path)
            .guide_dir
            .is_none());
    }

    #[test]
    fn saved_position_and_guide_stay_together() {
        let path = Path::new("settings.json");
        let saved = parse_file(
            r#"{"opacity":0.55,"guide_dir":"C:/guides","square":{"x":1992,"y":-12,"width":580,"height":431},"notes":{"x":1182,"y":4,"width":568,"height":379}}"#,
            path,
        );
        assert_eq!(saved.guide_dir.unwrap(), PathBuf::from("C:/guides"));
        assert_eq!(
            saved.square.unwrap(),
            Frame {
                x: 1992,
                y: -12,
                width: 580,
                height: 431
            }
        );
        assert!(saved.notes.is_some());
    }

    #[test]
    fn layout_is_kept_and_a_tiny_frame_is_dropped() {
        let path = Path::new("settings.json");
        let saved = parse_file(
            r#"{"opacity":0.55,"notes_open":true,"square":{"x":10,"y":20,"width":400,"height":400},"notes":{"x":1,"y":2,"width":10,"height":10}}"#,
            path,
        );
        assert!(saved.notes_open);
        assert_eq!(
            saved.square.unwrap(),
            Frame {
                x: 10,
                y: 20,
                width: 400,
                height: 400
            }
        );
        assert!(saved.notes.is_none());
    }
}
