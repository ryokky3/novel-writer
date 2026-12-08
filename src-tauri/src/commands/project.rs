//! プロジェクト作成・保存・読み込みコマンド。

use std::path::PathBuf;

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
    storage::save_chapter_in_project(&dir, &file_name, &content).map_err(|e| e.to_string())
}

/// 章を新規作成する（次の連番ファイル名を自動採番）。
#[command]
pub fn create_chapter(path: String, title: String) -> Result<Chapter, String> {
    let dir = PathBuf::from(&path);
    storage::create_chapter_in_project(&dir, &title).map_err(|e| e.to_string())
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
    storage::open_single_file(&file).map_err(|e| e.to_string())
}

/// 単一の .md ファイルを保存する（Quick Write モード用）。
#[command]
pub fn save_single_file(path: String, content: String) -> Result<u64, String> {
    let file = PathBuf::from(&path);
    storage::save_single_file_content(&file, &content).map_err(|e| e.to_string())
}

/// 新規の .md ファイルを作成して開く（Quick Write 用）。
/// 既存の場合は上書きせずエラーを返す。
#[command]
pub fn create_single_file(path: String) -> Result<Chapter, String> {
    let file = PathBuf::from(&path);
    storage::create_single_file_at(&file).map_err(|e| e.to_string())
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

/// updated_at を現在時刻に更新する。
fn touch_updated_at(meta: &mut ProjectMeta) {
    let fresh = ProjectMeta::default();
    meta.updated_at = fresh.created_at;
}

/// アプリ用設定ディレクトリを返す（workspace.json の保存先）。
fn app_config_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use crate::storage::leading_number;

    #[test]
    fn test_leading_number() {
        assert_eq!(leading_number("001_first.md"), Some(1));
        assert_eq!(leading_number("002_second.md"), Some(2));
        assert_eq!(leading_number("042.md"), Some(42));
        assert_eq!(leading_number("chapter_one.md"), None);
        assert_eq!(leading_number(".md"), None);
    }
}
