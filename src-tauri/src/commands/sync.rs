//! フォルダ同期コマンド（Phase 5。Dropbox/Google Drive等の同期フォルダへコピーする方式）。

use std::path::PathBuf;

use tauri::command;

use crate::storage;

/// 同期先が新しいファイル（競合候補）の相対パス一覧を返す。
#[command]
pub fn get_sync_conflicts(
    source_path: String,
    target_path: String,
) -> Result<Vec<String>, String> {
    let source = PathBuf::from(&source_path);
    let target = PathBuf::from(&target_path);
    storage::list_sync_conflicts(&source, &target).map_err(|e| e.to_string())
}

/// プロジェクトを同期先フォルダへコピーする。コピーしたファイル数を返す。
#[command]
pub fn sync_to_folder(source_path: String, target_path: String) -> Result<usize, String> {
    let source = PathBuf::from(&source_path);
    let target = PathBuf::from(&target_path);
    storage::sync_to_folder(&source, &target).map_err(|e| e.to_string())
}

/// 同期先から指定ファイルを取り込む（同期先優先の解決用）。取り込んだファイル数を返す。
#[command]
pub fn import_from_sync_folder(
    source_path: String,
    target_path: String,
    rel_paths: Vec<String>,
) -> Result<usize, String> {
    let source = PathBuf::from(&source_path);
    let target = PathBuf::from(&target_path);
    storage::import_from_folder(&source, &target, &rel_paths).map_err(|e| e.to_string())
}