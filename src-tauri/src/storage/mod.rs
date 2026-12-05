//! プロジェクト/章/設定のファイル I/O（PLAN.md §3 file_store の Phase 0 サブセット）。

use std::fs;
use std::path::{Path, PathBuf};

use crate::models::{Chapter, ChapterMeta, ProjectMeta, WorkspaceState};

/// プロジェクトフォルダの標準レイアウトを作成する。
pub fn create_project_structure(dir: &Path, meta: &ProjectMeta) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    fs::create_dir_all(dir.join("chapters"))?;
    fs::create_dir_all(dir.join("characters"))?;
    fs::create_dir_all(dir.join("settings"))?;
    fs::create_dir_all(dir.join("ideas"))?;
    write_project_meta(dir, meta)?;
    Ok(dir.to_path_buf())
}

/// project.json を書き込む。
pub fn write_project_meta(dir: &Path, meta: &ProjectMeta) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(meta).map_err(std::io::Error::other)?;
    fs::write(dir.join("project.json"), json)
}

/// project.json を読み込む。
pub fn read_project_meta(dir: &Path) -> std::io::Result<ProjectMeta> {
    let json = fs::read_to_string(dir.join("project.json"))?;
    serde_json::from_str(&json).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// 章一覧（chapters/*.md をファイル名順）を取得する。本文は読まない。
pub fn list_chapters(dir: &Path) -> std::io::Result<Vec<ChapterMeta>> {
    let chapters_dir = dir.join("chapters");
    if !chapters_dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<ChapterMeta> = Vec::new();
    for entry in fs::read_dir(&chapters_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        if ext.as_deref() != Some("md") {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let content = fs::read_to_string(&path)?;
        let title = extract_title(&content).unwrap_or_else(|| title_from_file_name(&file_name));
        entries.push(ChapterMeta {
            file_name,
            title,
            char_count: count_chars(&content),
        });
    }
    entries.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    Ok(entries)
}

/// 章を読み込む。
pub fn read_chapter(dir: &Path, file_name: &str) -> std::io::Result<Chapter> {
    // パストラバーサル防止: ファイル名にパス区切りや ".." を含めない
    if file_name.contains('\\') || file_name.contains('/') || file_name.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "不正なファイル名です",
        ));
    }
    let path = dir.join("chapters").join(file_name);
    let content = fs::read_to_string(&path)?;
    let title = extract_title(&content).unwrap_or_else(|| title_from_file_name(file_name));
    Ok(Chapter {
        meta: ChapterMeta {
            file_name: file_name.to_string(),
            title,
            char_count: count_chars(&content),
        },
        content,
    })
}

/// 章を保存する。
pub fn write_chapter(dir: &Path, file_name: &str, content: &str) -> std::io::Result<ChapterMeta> {
    if file_name.contains('\\') || file_name.contains('/') || file_name.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "不正なファイル名です",
        ));
    }
    let path = dir.join("chapters").join(file_name);
    fs::write(path, content)?;
    let title = extract_title(content).unwrap_or_else(|| title_from_file_name(file_name));
    Ok(ChapterMeta {
        file_name: file_name.to_string(),
        title,
        char_count: count_chars(content),
    })
}

/// 章を削除する。
pub fn delete_chapter(dir: &Path, file_name: &str) -> std::io::Result<()> {
    if file_name.contains('\\') || file_name.contains('/') || file_name.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "不正なファイル名です",
        ));
    }
    fs::remove_file(dir.join("chapters").join(file_name))
}

/// ワークスペース状態を読み込む。
pub fn read_workspace_state(dir: &Path) -> WorkspaceState {
    fs::read_to_string(dir.join("workspace.json"))
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// ワークスペース状態を保存する。
pub fn write_workspace_state(dir: &Path, state: &WorkspaceState) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(state).map_err(std::io::Error::other)?;
    fs::write(dir.join("workspace.json"), json)
}

/// Markdown 本文から最初の `# 見出し` をタイトルとして抽出する。
fn extract_title(content: &str) -> Option<String> {
    content.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("# ")
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    })
}

/// ファイル名（001_prologue.md）からタイトルっぽい文字列を作る。
fn title_from_file_name(file_name: &str) -> String {
    Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name)
        .to_string()
}

/// 文字数をカウントする（Unicode スカラー値単位、改行を除く）。
fn count_chars(content: &str) -> u64 {
    content.chars().filter(|c| !c.is_whitespace()).count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("novel-writer-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn test_create_and_list_chapters() {
        let dir = temp_dir("create-list");
        let meta = ProjectMeta::default();
        create_project_structure(&dir, &meta).unwrap();

        write_chapter(&dir, "002_second.md", "# 2章\n本文").unwrap();
        write_chapter(&dir, "001_first.md", "見出しなし").unwrap();

        let list = list_chapters(&dir).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].file_name, "001_first.md");
        // 見出しがなければファイル名からタイトルを生成
        assert_eq!(list[0].title, "001_first");
        assert_eq!(list[1].title, "2章");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_path_traversal_rejected() {
        let dir = temp_dir("traversal");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();
        assert!(read_chapter(&dir, "..\\secret.md").is_err());
        assert!(read_chapter(&dir, "a/b.md").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_workspace_state_roundtrip() {
        let dir = temp_dir("ws");
        fs::create_dir_all(&dir).unwrap();
        let state = WorkspaceState {
            last_project_path: Some(String::from("C:/tmp/MyNovel")),
            quick_write_path: None,
        };
        write_workspace_state(&dir, &state).unwrap();
        let loaded = read_workspace_state(&dir);
        assert_eq!(
            loaded.last_project_path,
            Some(String::from("C:/tmp/MyNovel"))
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
