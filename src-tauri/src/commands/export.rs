//! エクスポート用コマンド（Phase 4）。

use std::path::PathBuf;

use tauri::command;

use crate::models::EpubChapter;
use crate::storage;

/// EPUBファイルを書き出す。
#[command]
pub fn export_epub(
    path: String,
    title: String,
    author: String,
    chapters: Vec<EpubChapter>,
) -> Result<(), String> {
    let file = PathBuf::from(&path);
    storage::write_epub(&file, &title, &author, &chapters).map_err(|e| e.to_string())
}