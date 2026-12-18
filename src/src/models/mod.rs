use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMeta {
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default = "default_schema_version")]
    pub schema_version: i32,
}

fn default_schema_version() -> i32 { 1 }

impl Default for ProjectMeta {
    fn default() -> Self {
        Self { title: String::new(), author: String::new(), created_at: String::new(), updated_at: String::new(), schema_version: 1 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterFile {
    pub file_name: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub appearance_chapters: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub chapter_file: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub story_time: String,
    #[serde(default)]
    pub characters: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    pub id: String,
    pub from_character: String,
    pub to_character: String,
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Foreshadowing {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// 未回収 / 回収済み
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub planted_chapter: String,
    #[serde(default)]
    pub resolved_chapter: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_status() -> String { "未回収".to_string() }

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlotData {
    #[serde(default)]
    pub characters: Vec<Character>,
    #[serde(default)]
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub relationships: Vec<Relationship>,
    #[serde(default)]
    pub foreshadowing: Vec<Foreshadowing>,
}

pub const IDEA_CATEGORIES: [&str; 5] = ["キャラ", "プロット", "設定", "セリフ", "世界観"];
pub const IDEA_STATUSES: [&str; 3] = ["未処理", "執筆中", "昇格済み"];
pub const CHARACTER_ROLES: [&str; 5] = ["主人公", "ヒロイン", "脇役", "敵役", "その他"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IdeaCard {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_idea_status")]
    pub status: String,
    #[serde(default)]
    pub created_at: String,
}

fn default_idea_status() -> String { "未処理".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub chapter_file: String,
    pub created_at: String,
    /// ファイル名 (.novel/history 配下)
    pub file_name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    #[serde(default)]
    pub last_project_path: String,
    #[serde(default)]
    pub last_quick_write_path: String,
    #[serde(default)]
    pub last_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportProfile {
    pub name: String,
    pub format: String,
    #[serde(default)]
    pub include_header: bool,
    #[serde(default)]
    pub keep_ruby: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// None = OS設定に従う
    #[serde(default)]
    pub dark: Option<bool>,
    #[serde(default)]
    pub theme: usize,
    #[serde(default = "default_scale_level")]
    pub scale_level: usize,
    #[serde(default)]
    pub window_preset: String,
    #[serde(default)]
    pub window_width: f64,
    #[serde(default)]
    pub window_height: f64,
    #[serde(default)]
    pub window_x: f64,
    #[serde(default)]
    pub window_y: f64,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default)]
    pub plot_enabled: bool,
    #[serde(default)]
    pub sync_folder: String,
    #[serde(default)]
    pub export_profiles: Vec<ExportProfile>,
    #[serde(default)]
    pub last_project_path: String,
    #[serde(default)]
    pub last_quick_write_path: String,
    #[serde(default)]
    pub last_mode: String,
    #[serde(default)]
    pub goal_chars: usize,
}

fn default_scale_level() -> usize { 5 }

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            dark: None,
            theme: 0,
            scale_level: 5,
            window_preset: "普通".to_string(),
            window_width: 1100.0,
            window_height: 800.0,
            window_x: 0.0,
            window_y: 0.0,
            window_maximized: false,
            plot_enabled: false,
            sync_folder: String::new(),
            export_profiles: Vec::new(),
            last_project_path: String::new(),
            last_quick_write_path: String::new(),
            last_mode: String::new(),
            goal_chars: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_meta_roundtrip_camel_case() {
        let m = ProjectMeta { title: "測試".to_string(), author: "著者".to_string(), created_at: "2026-01-01".into(), updated_at: "2026-01-02".into(), schema_version: 1 };
        let j = serde_json::to_string(&m).unwrap();
        assert!(j.contains("\"schemaVersion\":1"), "{j}");
        assert!(j.contains("\"createdAt\""), "{j}");
        let back: ProjectMeta = serde_json::from_str(&j).unwrap();
        assert_eq!(back, m);
    }

    #[test]
    fn defaults_for_missing_fields() {
        let c: Character = serde_json::from_str(r#"{"id":"1","name":"葵"}"#).unwrap();
        assert_eq!(c.role, "");
        assert!(c.tags.is_empty());
        let f: Foreshadowing = serde_json::from_str(r#"{"id":"1","title":"鍵"}"#).unwrap();
        assert_eq!(f.status, "未回収");
        let i: IdeaCard = serde_json::from_str(r#"{"id":"1","text":"x"}"#).unwrap();
        assert_eq!(i.status, "未処理");
        let s: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.scale_level, 5);
        assert_eq!(s.dark, None);
    }
}