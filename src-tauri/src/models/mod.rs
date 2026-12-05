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

/// UTC現在時刻を ISO 8601 形式（ミリ秒精度）で返す。
fn iso8601_now() -> String {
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
