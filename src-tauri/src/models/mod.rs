//! データモデル定義（PLAN.md §4 主要エンティティの Phase 0 サブセット）。

use serde::{Deserialize, Serialize};

/// プロジェクトのメタデータ（project.json）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMeta {
    /// スキーマ識別子（将来のマイグレーション用）
    pub schema_version: u32,
    /// プロジェクト名
    pub title: String,
    /// 著者名
    pub author: String,
    /// 作成日時（ISO 8601 / UTC）
    pub created_at: String,
    /// 更新日時（ISO 8601 / UTC）
    pub updated_at: String,
}

impl Default for ProjectMeta {
    fn default() -> Self {
        let now = iso8601_now();
        Self {
            schema_version: 1,
            title: String::from("無題のプロジェクト"),
            author: String::new(),
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

/// 章（chapters/*.md）のメタデータ。本文は含まない。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterMeta {
    /// ファイル名（例: 001_prologue.md）
    pub file_name: String,
    /// 章タイトル
    pub title: String,
    /// 文字数（保存時に Rust 側で計算する）
    pub char_count: u64,
}

impl Default for ChapterMeta {
    fn default() -> Self {
        Self {
            file_name: String::new(),
            title: String::from("無題"),
            char_count: 0,
        }
    }
}

/// 章 + 本文をまとめた読み書き用 DTO。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub meta: ChapterMeta,
    /// 本文（Markdown）
    pub content: String,
}

/// アプリ全体のワークスペース状態（セッション復帰用）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    /// 最後に開いたプロジェクトのパス（Quick Write 単一ファイル時は None）
    pub last_project_path: Option<String>,
    /// Quick Write 用の単一ファイルパス
    pub quick_write_path: Option<String>,
}

/// キャラクター（Phase 2: プロット管理）。`plot/characters.json` に保存する。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlotCharacter {
    pub id: String,
    pub name: String,
    /// 役割（主人公 / 脇役 / 敵役 など自由文字列）
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub description: String,
    /// 登場する章ファイル名の一覧
    #[serde(default)]
    pub appearance_chapters: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// シーンカード（Phase 2）。`plot/scenes.json` に保存する。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlotScene {
    pub id: String,
    pub title: String,
    /// 紐づく章ファイル名（任意）
    #[serde(default)]
    pub chapter_file: Option<String>,
    #[serde(default)]
    pub summary: String,
    /// 登場キャラクターIDの一覧
    #[serde(default)]
    pub character_ids: Vec<String>,
    #[serde(default)]
    pub location: String,
    /// 物語内時間（自由文字列）
    #[serde(default)]
    pub timeframe: String,
}

/// 伏線（Phase 2）。`plot/foreshadowing.json` に保存する。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlotForeshadowing {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// 状態: "unresolved"（未回収）/ "resolved"（回収済み）
    #[serde(default)]
    pub status: String,
    /// 伏線を張った章ファイル名（任意）
    #[serde(default)]
    pub chapter_planted: Option<String>,
    /// 回収した章ファイル名（任意）
    #[serde(default)]
    pub chapter_resolved: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// キャラクター間の関係（Phase 2: 相関図）。`plot/relationships.json` に保存する。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlotRelationship {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub description: String,
}

/// プロット関連データをまとめた DTO。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlotData {
    #[serde(default)]
    pub characters: Vec<PlotCharacter>,
    #[serde(default)]
    pub scenes: Vec<PlotScene>,
    #[serde(default)]
    pub foreshadowings: Vec<PlotForeshadowing>,
    #[serde(default)]
    pub relationships: Vec<PlotRelationship>,
}

/// アイデアカード（Phase 3）。`ideas/brainstorm.json` に保存する。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IdeaCard {
    pub id: String,
    pub content: String,
    /// カテゴリ（キャラ / プロット / 設定 / セリフ / 世界観 など）
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// 状態: "new"（未処理）/ "writing"（執筆中）/ "promoted"（昇格済み）
    #[serde(default)]
    pub status: String,
}

/// 自動バックアップ履歴の1件（Phase 5）。実体は `.novel/history/` 配下のファイル。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    /// 履歴ファイル名（例: 2026-12-07T12-00-00.000Z_001_first.md）
    pub id: String,
    /// 対象の章ファイル名
    pub file_name: String,
    /// 保存日時（ISO 8601）
    pub created_at: String,
    /// サイズ（バイト）
    pub size: u64,
}

/// EPUB の章データ（Phase 4）。タイトルとMarkdown本文を持つ。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EpubChapter {
    pub title: String,
    pub content: String,
}

/// UTC現在時刻を ISO 8601 形式（ミリ秒精度）で返す。
pub(crate) fn iso8601_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();
    let millis = now.subsec_millis();

    // Unix epoch -> civil date (Howard Hinnant のアルゴリズム)
    let days = (secs / 86_400) as i64;
    let rem = (secs % 86_400) as i64;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mth <= 2 { y + 1 } else { y };

    format!("{y:04}-{mth:02}-{d:02}T{h:02}:{m:02}:{s:02}.{millis:03}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iso8601_now_format() {
        let ts = iso8601_now();
        // 2026-12-03T12:34:56.789Z 形式であること
        assert_eq!(ts.len(), 24);
        assert!(ts.ends_with('Z'));
        assert_eq!(&ts[4..5], "-");
        assert_eq!(&ts[7..8], "-");
        assert_eq!(&ts[10..11], "T");
    }

    #[test]
    fn test_project_meta_default() {
        let meta = ProjectMeta::default();
        assert_eq!(meta.schema_version, 1);
        assert!(!meta.title.is_empty());
    }
}
