//! プロジェクト作成・保存・読み込みコマンド。

use std::path::{Path, PathBuf};

use tauri::{Manager, command};

use crate::models::{Chapter, ChapterMeta, ProjectMeta, WorkspaceState};
use crate::storage;

/// プロジェクトを新規作成し、project.json と標準フォルダを作る。
#[command]
pub fn create_project(path: String, title: String, author: String) -> Result<ProjectMeta, String> {
    let dir = PathBuf::from(&path);
    let mut meta = ProjectMeta::default();
    if !title.trim().is_empty() {
        meta.title = title.trim().to_string();
    }
    meta.author = author.trim().to_string();
    storage::create_project_structure(&dir, &meta).map_err(|e| e.to_string())?;
    Ok(meta)
}

/// プロジェクトのメタデータを読み込む。
#[command]
pub fn open_project(path: String) -> Result<ProjectMeta, String> {
    let dir = PathBuf::from(&path);
    if !dir.is_dir() {
        return Err(format!("フォルダが存在しません: {}", path));
    }
    storage::read_project_meta(&dir).map_err(|e| e.to_string())
}

/// プロジェクトのメタデータを保存する。
#[command]
pub fn save_project_meta(
    path: String,
    title: String,
    author: String,
) -> Result<ProjectMeta, String> {
    let dir = PathBuf::from(&path);
    let mut meta = storage::read_project_meta(&dir).unwrap_or_default();
    if !title.trim().is_empty() {
        meta.title = title.trim().to_string();
    }
    meta.author = author.trim().to_string();
    touch_updated_at(&mut meta);
    storage::write_project_meta(&dir, &meta).map_err(|e| e.to_string())?;
    Ok(meta)
}

/// 章一覧を取得する（本文を含まないので高速）。
#[command]
pub fn list_chapters(path: String) -> Result<Vec<ChapterMeta>, String> {
    let dir = PathBuf::from(&path);
    storage::list_chapters(&dir).map_err(|e| e.to_string())
}

/// 章を読み込む。
#[command]
pub fn read_chapter(path: String, file_name: String) -> Result<Chapter, String> {
    let dir = PathBuf::from(&path);
    storage::read_chapter(&dir, &file_name).map_err(|e| e.to_string())
}

/// 章を保存する。
#[command]
pub fn save_chapter(
    path: String,
    file_name: String,
    content: String,
) -> Result<ChapterMeta, String> {
    let dir = PathBuf::from(&path);
    let meta = storage::write_chapter(&dir, &file_name, &content).map_err(|e| e.to_string())?;
    // プロジェクトの updated_at も更新
    if let Ok(mut project_meta) = storage::read_project_meta(&dir) {
        touch_updated_at(&mut project_meta);
        let _ = storage::write_project_meta(&dir, &project_meta);
    }
    Ok(meta)
}

/// 章を新規作成する（次の連番ファイル名を自動採番）。
#[command]
pub fn create_chapter(path: String, title: String) -> Result<Chapter, String> {
    let dir = PathBuf::from(&path);
    let chapters = storage::list_chapters(&dir).map_err(|e| e.to_string())?;
    let mut index = 1;
    for name in chapters.iter().map(|c| c.file_name.as_str()) {
        // 先頭の連番部分（例: 001）を取り出して最大値を追跡
        if let Some(n) = leading_number(name) {
            index = index.max(n + 1);
        }
    }
    let safe_title = sanitize_file_name(&title);
    let stem = if safe_title.is_empty() {
        String::from("chapter")
    } else {
        safe_title
    };
    let file_name = format!("{index:03}_{stem}.md");
    let content = if title.trim().is_empty() {
        String::new()
    } else {
        format!("# {title}\n\n")
    };
    let meta = storage::write_chapter(&dir, &file_name, &content).map_err(|e| e.to_string())?;
    Ok(Chapter { meta, content })
}

/// 章を削除する。
#[command]
pub fn delete_chapter(path: String, file_name: String) -> Result<(), String> {
    let dir = PathBuf::from(&path);
    storage::delete_chapter(&dir, &file_name).map_err(|e| e.to_string())
}

/// 単一の .md ファイルを Quick Write モードで開く（プロジェクト概念を介在させない）。
#[command]
pub fn open_single_file(path: String) -> Result<Chapter, String> {
    let file = PathBuf::from(&path);
    if !file.is_file() {
        return Err(format!("ファイルが存在しません: {}", path));
    }
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    if ext.as_deref() != Some("md") {
        return Err(String::from(".md ファイルのみ開けます"));
    }
    let content = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let file_name = file
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled.md")
        .to_string();
    let title = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled")
        .to_string();
    Ok(Chapter {
        meta: crate::models::ChapterMeta {
            file_name,
            title,
            char_count: count_chars(&content),
        },
        content,
    })
}

/// 単一の .md ファイルを保存する（Quick Write モード用）。
#[command]
pub fn save_single_file(path: String, content: String) -> Result<u64, String> {
    let file = PathBuf::from(&path);
    std::fs::write(&file, content).map_err(|e| e.to_string())?;
    let content = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    Ok(count_chars(&content))
}

/// 新規の .md ファイルを作成して開く（Quick Write 用）。
/// 既存の場合は上書きせずエラーを返す。
#[command]
pub fn create_single_file(path: String) -> Result<Chapter, String> {
    let file = PathBuf::from(&path);
    if file.exists() {
        return Err(format!("ファイルが既に存在します: {}", path));
    }
    std::fs::write(&file, "").map_err(|e| e.to_string())?;
    let file_name = file
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled.md")
        .to_string();
    let title = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled")
        .to_string();
    Ok(Chapter {
        meta: crate::models::ChapterMeta {
            file_name,
            title,
            char_count: 0,
        },
        content: String::new(),
    })
}

/// ワークスペース状態（最後に開いたプロジェクト等）を読み込む。
#[command]
pub fn get_workspace_state(app: tauri::AppHandle) -> WorkspaceState {
    let dir = app_config_dir(&app);
    crate::storage::read_workspace_state(&dir)
}

/// ワークスペース状態を保存する。
#[command]
pub fn set_workspace_state(app: tauri::AppHandle, state: WorkspaceState) -> Result<(), String> {
    let dir = app_config_dir(&app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::storage::write_workspace_state(&dir, &state).map_err(|e| e.to_string())
}

/// ファイル名（例: 001_chapter.md や 001.md）の先頭連番を取り出す。
fn leading_number(name: &str) -> Option<u32> {
    let digits: String = name.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}

/// ファイル名に使えない文字を置き換える。
fn sanitize_file_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if (c as u32) < 0x20 => '_',
            c => c,
        })
        .collect();
    // Windows の予約名を回避
    let upper = cleaned.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "LPT1"
    ) {
        return format!("_{cleaned}");
    }
    cleaned
}

/// updated_at を現在時刻に更新する。
fn touch_updated_at(meta: &mut ProjectMeta) {
    let fresh = ProjectMeta::default();
    meta.updated_at = fresh.created_at;
}

fn count_chars(content: &str) -> u64 {
    content.chars().filter(|c| !c.is_whitespace()).count() as u64
}

/// アプリ用設定ディレクトリを返す（workspace.json の保存先）。
fn app_config_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[allow(dead_code)]
fn ensure_parent(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::leading_number;

    #[test]
    fn test_leading_number() {
        assert_eq!(leading_number("001_first.md"), Some(1));
        assert_eq!(leading_number("002_second.md"), Some(2));
        assert_eq!(leading_number("042.md"), Some(42));
        assert_eq!(leading_number("chapter_one.md"), None);
        assert_eq!(leading_number(".md"), None);
    }
}
