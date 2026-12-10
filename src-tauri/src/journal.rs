//! Lecture des lignes utiles de Client.txt. Pas d'accès au processus du jeu.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub zone_id: String,
    #[serde(default)]
    pub zone_name: String,
    #[serde(default)]
    pub area_level: u32,
    #[serde(default)]
    pub character_name: String,
    #[serde(default)]
    pub levels: BTreeMap<String, u32>,
    #[serde(skip)]
    pub file_offset: u64,
    #[serde(skip)]
    pub log_path: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CampaignView {
    pub zone_name: String,
    pub zone_id: String,
    pub level: Option<u32>,
}

impl Progress {
    pub fn view(&self) -> CampaignView {
        CampaignView {
            zone_name: self.zone_name.clone(),
            zone_id: self.zone_id.clone(),
            level: self.levels.get(&self.character_name).copied(),
        }
    }

    pub fn ingest(&mut self, text: &str) -> bool {
        let before = self.view();
        for line in text.lines() {
            self.ingest_line(line);
        }
        self.view() != before
    }

    fn ingest_line(&mut self, line: &str) {
        if let Some((area_level, id)) = area_generated(line) {
            if self.zone_id != id {
                self.zone_id = id;
                self.zone_name.clear();
            }
            self.area_level = area_level;
            return;
        }
        if let Some(name) = display_name(line) {
            if is_zone_name(&name) && !self.zone_id.is_empty() {
                self.zone_name = name;
            }
            return;
        }
        if let Some((name, level)) = level_up(line) {
            self.levels.insert(name.clone(), level);
            self.character_name = name;
            return;
        }
        if let Some(name) = slain(line) {
            self.character_name = name;
        }
    }
}

fn area_generated(line: &str) -> Option<(u32, String)> {
    let rest = line.split_once("Generating level ")?.1;
    let (level, rest) = rest.split_once(" area \"")?;
    let level = level.parse().ok()?;
    let id = rest.split_once('"')?.0;
    if id.is_empty() {
        return None;
    }
    Some((level, id.to_string()))
}

fn display_name(line: &str) -> Option<String> {
    if let Some(rest) = line.split_once("[SCENE] Set Source [") {
        let name = rest.1.split_once(']')?.0.trim();
        return Some(name.to_string());
    }
    if let Some(rest) = line.split_once("[LOADING SCREEN] (") {
        let name = rest.1.split_once(')')?.0.trim();
        return Some(name.to_string());
    }
    None
}

fn is_zone_name(name: &str) -> bool {
    if name.is_empty() || name == "(null)" || name == "(unknown)" {
        return false;
    }
    if name == "Atlas" || name == "Interlude" {
        return false;
    }
    if let Some(number) = name.strip_prefix("Act ") {
        return number.is_empty() || !number.chars().all(|c| c.is_ascii_digit());
    }
    true
}

fn level_up(line: &str) -> Option<(String, u32)> {
    let (head, level) = line.rsplit_once(" is now level ")?;
    let level = level.trim().parse().ok()?;
    if level == 0 {
        return None;
    }
    let (head, _class) = head.rsplit_once(" (")?;
    let name = head.rsplit(": ").next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some((name.to_string(), level))
}

fn slain(line: &str) -> Option<String> {
    let head = line.strip_suffix(" has been slain.")?;
    let name = head.rsplit(": ").next()?.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_name_follows_id_and_survives_same_area() {
        let mut progress = Progress::default();
        let changed = progress.ingest(
            "Generating level 2 area \"G1_2\" with seed 10\n\
             [SCENE] Set Source [The Grelwood]\n\
             [LOADING SCREEN] (The Grelwood) Duration = 1.0 seconds\n\
             Generating level 2 area \"G1_2\" with seed 10\n",
        );
        assert!(changed);
        assert_eq!(progress.zone_id, "G1_2");
        assert_eq!(progress.zone_name, "The Grelwood");
        assert_eq!(progress.area_level, 2);
    }

    #[test]
    fn new_area_clears_the_previous_name() {
        let mut progress = Progress::default();
        progress.ingest("Generating level 1 area \"G1_1\" with seed 1\n[SCENE] Set Source [Clearfell]\n");
        progress.ingest("Generating level 2 area \"G1_2\" with seed 2\n");
        assert_eq!(progress.zone_id, "G1_2");
        assert!(progress.zone_name.is_empty());
    }

    #[test]
    fn menu_scenes_are_not_zones() {
        let mut progress = Progress::default();
        progress.ingest(
            "Generating level 1 area \"G1_1\" with seed 1\n\
             [SCENE] Set Source [Clearfell]\n\
             [SCENE] Set Source [Act 1]\n\
             [SCENE] Set Source [(unknown)]\n\
             [SCENE] Set Source [Atlas]\n",
        );
        assert_eq!(progress.zone_name, "Clearfell");
    }

    #[test]
    fn level_follows_the_character_last_seen() {
        let mut progress = Progress::default();
        progress.ingest(": Mira (Witch) is now level 12\n: Mira has been slain.\n");
        assert_eq!(progress.view().level, Some(12));
        progress.ingest(": Other has been slain.\n");
        assert_eq!(progress.character_name, "Other");
        assert_eq!(progress.view().level, None);
        progress.ingest(": Other (Monk) is now level 3\n");
        assert_eq!(progress.view().level, Some(3));
    }
}
