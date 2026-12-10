//! Guide chargé pour la session. Les images restent des adresses, pas des fichiers locaux.

use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Default)]
pub struct Guide {
    sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ViewBlock {
    pub kind: String,
    pub text: String,
    pub items: Vec<String>,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Page {
    pub title: String,
    pub blocks: Vec<ViewBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SlideView {
    pub image: Option<String>,
    pub label: Option<String>,
    pub text: String,
    pub index: usize,
    pub count: usize,
    pub missing: bool,
    pub blocks: Vec<ViewBlock>,
    pub general: Vec<Page>,
}

#[derive(Debug, Deserialize)]
struct FileBody {
    #[serde(default)]
    sections: Vec<Section>,
}

#[derive(Debug, Clone, Deserialize)]
struct Section {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    slides: Vec<Slide>,
    #[serde(default)]
    blocks: Vec<Block>,
}

#[derive(Debug, Clone, Deserialize)]
struct Slide {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    image: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Block {
    #[serde(rename = "type")]
    block_type: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    items: Vec<String>,
    #[serde(default)]
    url: String,
    #[serde(default)]
    role: String,
}

impl Guide {
    pub fn parse(files: &[String]) -> Result<Self, String> {
        let mut sections = Vec::new();
        let mut kept = 0;
        for file in files {
            match serde_json::from_str::<FileBody>(file) {
                Ok(body) => {
                    kept += 1;
                    sections.extend(body.sections);
                }
                Err(error) => eprintln!("guide illisible : {error}"),
            }
        }
        if kept == 0 {
            return Err("aucun fichier de guide lisible".to_string());
        }
        Ok(Self { sections })
    }

    pub fn slide_count(&self, zone_name: &str, zone_id: &str) -> usize {
        self.hit(zone_name, zone_id)
            .map(|(section, _index)| section.slides.len())
            .unwrap_or(0)
    }

    pub fn matched_index(&self, zone_name: &str, zone_id: &str) -> usize {
        self.hit(zone_name, zone_id)
            .map(|hit| hit.1)
            .unwrap_or(0)
    }

    pub fn face(&self, zone_name: &str, zone_id: &str, index: usize) -> SlideView {
        let general = self.general_pages();
        let Some((section, matched)) = self.hit(zone_name, zone_id) else {
            return SlideView {
                image: None,
                label: None,
                text: String::new(),
                index: 0,
                count: 0,
                missing: true,
                blocks: Vec::new(),
                general,
            };
        };
        let count = section.slides.len();
        let index = if count == 0 {
            0
        } else if index < count {
            index
        } else {
            matched.min(count - 1)
        };
        let slide = section.slides.get(index);
        let mut view = section.view(slide);
        view.index = index;
        view.count = count;
        view.missing = false;
        view.general = general;
        view
    }

    fn hit(&self, zone_name: &str, zone_id: &str) -> Option<(&Section, usize)> {
        let zones = self.sections.iter().filter(|section| section.kind == "zone");
        if !zone_id.is_empty() {
            for section in zones.clone() {
                if let Some(index) = section
                    .slides
                    .iter()
                    .position(|slide| slide.id.as_deref() == Some(zone_id))
                {
                    return Some((section, index));
                }
            }
        }
        if zone_name.is_empty() {
            return None;
        }
        for section in zones.clone() {
            if let Some(index) = section
                .slides
                .iter()
                .position(|slide| slide.name.as_deref() == Some(zone_name))
            {
                return Some((section, index));
            }
        }
        for section in zones {
            if section.names.iter().any(|name| name == zone_name) {
                return Some((section, 0));
            }
        }
        None
    }

    fn general_pages(&self) -> Vec<Page> {
        self.sections
            .iter()
            .filter(|section| section.kind == "general")
            .map(|section| Page {
                title: section.title.clone(),
                blocks: visible_blocks(&section.blocks),
            })
            .collect()
    }
}

pub fn shift(index: usize, delta: i32, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (index as i32 + delta).rem_euclid(count as i32) as usize
}

impl Section {
    fn view(&self, slide: Option<&Slide>) -> SlideView {
        let image = slide.and_then(|slide| {
            slide
                .image
                .as_ref()
                .filter(|url| !url.is_empty())
                .cloned()
        });
        let label = slide.and_then(|slide| {
            slide
                .label
                .as_ref()
                .filter(|label| !label.is_empty())
                .cloned()
        });
        SlideView {
            image,
            label,
            text: plain_text(&self.blocks),
            index: 0,
            count: self.slides.len(),
            missing: false,
            blocks: visible_blocks(&self.blocks),
            general: Vec::new(),
        }
    }
}

fn visible_blocks(blocks: &[Block]) -> Vec<ViewBlock> {
    blocks
        .iter()
        .filter_map(|block| match block.block_type.as_str() {
            "paragraph" | "heading" if !block.text.is_empty() => Some(ViewBlock {
                kind: block.block_type.clone(),
                text: block.text.clone(),
                items: Vec::new(),
                url: String::new(),
            }),
            "list" if block.items.iter().any(|item| !item.is_empty()) => Some(ViewBlock {
                kind: "list".to_string(),
                text: String::new(),
                items: block
                    .items
                    .iter()
                    .filter(|item| !item.is_empty())
                    .cloned()
                    .collect(),
                url: String::new(),
            }),
            "image"
                if !block.url.is_empty()
                    && block.role != "layout"
                    && block.role != "title" =>
            {
                Some(ViewBlock {
                    kind: "image".to_string(),
                    text: String::new(),
                    items: Vec::new(),
                    url: block.url.clone(),
                })
            }
            _ => None,
        })
        .collect()
}

fn plain_text(blocks: &[Block]) -> String {
    let mut lines = Vec::new();
    for block in blocks {
        match block.block_type.as_str() {
            "paragraph" | "heading" if !block.text.is_empty() => lines.push(block.text.clone()),
            "list" => lines.extend(block.items.iter().filter(|item| !item.is_empty()).cloned()),
            _ => {}
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Guide {
        Guide::parse(&[r#"{
            "sections": [
                {"kind": "general", "title": "Légende", "blocks": [{"type": "paragraph", "text": "Nord en haut"}]},
                {"kind": "zone", "names": ["Clearfell"], "slides": [
                    {"name": "Clearfell", "image": "https://cdn.example/a.png"},
                    {"name": "Clearfell", "image": "https://cdn.example/b.png"}
                ], "blocks": [{"type": "paragraph", "text": "Boss au nord"}]},
                {"kind": "zone", "names": ["Mastodon Badlands", "The Bone Pits"], "slides": [
                    {"name": "Mastodon Badlands", "label": "Mastodon Badlands", "image": "https://cdn.example/bad.png"},
                    {"name": "The Bone Pits", "id": "G2_5_2", "label": "The Bone Pits", "image": "https://cdn.example/pits.png"}
                ], "blocks": [{"type": "list", "items": ["défenses", "défenses est"]}]},
                {"kind": "zone", "names": ["Dreadnought", "Dreadnought Vanguard"], "slides": [
                    {"name": "Dreadnought", "id": "G2_12", "label": "Dreadnought", "image": "https://cdn.example/d.png"},
                    {"name": "Dreadnought Vanguard", "label": "Dreadnought Vanguard"}
                ], "blocks": [{"type": "paragraph", "text": "Un seul schéma"}]}
            ]
        }"#.to_string()])
        .unwrap()
    }

    #[test]
    fn id_beats_a_different_name() {
        let guide = sample();
        let index = guide.matched_index("Mastodon Badlands", "G2_5_2");
        let view = guide.face("Mastodon Badlands", "G2_5_2", index);
        assert_eq!(view.image.as_deref(), Some("https://cdn.example/pits.png"));
        assert_eq!(view.label.as_deref(), Some("The Bone Pits"));
    }

    #[test]
    fn name_selects_the_matching_slide() {
        let view = sample().face("The Bone Pits", "", 99);
        assert_eq!(view.image.as_deref(), Some("https://cdn.example/pits.png"));
    }

    #[test]
    fn missing_image_keeps_the_text() {
        let guide = sample();
        let index = guide.matched_index("Dreadnought Vanguard", "");
        let view = guide.face("Dreadnought Vanguard", "", index);
        assert_eq!(view.image, None);
        assert_eq!(view.text, "Un seul schéma");
        assert_eq!(view.label.as_deref(), Some("Dreadnought Vanguard"));
    }

    #[test]
    fn unknown_zone_is_empty() {
        let view = sample().face("Kingsmarch", "", 0);
        assert_eq!(view.image, None);
        assert_eq!(view.text, "");
        assert!(view.missing);
    }

    #[test]
    fn arrows_wrap_and_a_zone_change_picks_the_matching_slide() {
        let guide = sample();
        assert_eq!(guide.matched_index("The Bone Pits", ""), 1);
        assert_eq!(shift(1, 1, 2), 0);
        assert_eq!(shift(0, -1, 2), 1);
        let view = guide.face("Clearfell", "", 1);
        assert_eq!(view.index, 1);
        assert_eq!(view.count, 2);
        assert_eq!(view.image.as_deref(), Some("https://cdn.example/b.png"));
    }
}
