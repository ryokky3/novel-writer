//! アイデアボード用コマンド（Phase 3）。

use std::path::PathBuf;

use tauri::command;

use crate::models::IdeaCard;
use crate::storage;

/// アイデアカード一覧を読み込む。無ければ空。
#[command]
pub fn get_ideas(path: String) -> Result<Vec<IdeaCard>, String> {
    let dir = PathBuf::from(&path);
    Ok(storage::read_ideas(&dir))
}

/// アイデアカード一覧を保存する。
#[command]
pub fn save_ideas(path: String, ideas: Vec<IdeaCard>) -> Result<(), String> {
    let dir = PathBuf::from(&path);
    storage::write_ideas(&dir, &ideas).map_err(|e| e.to_string())
}