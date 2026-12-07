//! 自動バックアップ履歴コマンド（Phase 5）。

use std::path::PathBuf;

use tauri::command;

use crate::models::{ChapterMeta, HistoryEntry};
use crate::storage;

/// 指定章の履歴一覧を新しい順に返す。
#[command]
pub fn list_history(path: String, file_name: String) -> Result<Vec<HistoryEntry>, String> {
    let dir = PathBuf::from(&path);
    storage::list_history(&dir, &file_name).map_err(|e| e.to_string())
}

/// 履歴1件の内容を読み込む。
#[command]
pub fn read_history(path: String, history_id: String) -> Result<String, String> {
    let dir = PathBuf::from(&path);
    storage::read_history(&dir, &history_id).map_err(|e| e.to_string())
}

/// 履歴を章へ復元する。
#[command]
pub fn restore_history(
    path: String,
    file_name: String,
    history_id: String,
) -> Result<ChapterMeta, String> {
    let dir = PathBuf::from(&path);
    storage::restore_history(&dir, &file_name, &history_id).map_err(|e| e.to_string())
}