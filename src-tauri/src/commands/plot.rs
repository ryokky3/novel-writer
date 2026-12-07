//! プロット管理コマンド（Phase 2）。

use std::path::PathBuf;

use tauri::command;

use crate::models::{ChapterMeta, PlotData};
use crate::storage;

/// プロットデータ（キャラ/シーン/伏線/関係）を読み込む。無ければ空。
#[command]
pub fn get_plot_data(path: String) -> Result<PlotData, String> {
    let dir = PathBuf::from(&path);
    Ok(storage::read_plot_data(&dir))
}

/// プロットデータを保存する。
#[command]
pub fn save_plot_data(path: String, data: PlotData) -> Result<(), String> {
    let dir = PathBuf::from(&path);
    storage::write_plot_data(&dir, &data).map_err(|e| e.to_string())
}

/// 章を指定順序に並び替えて連番を付け直し、新しい章一覧を返す。
#[command]
pub fn reorder_chapters(
    path: String,
    file_names: Vec<String>,
) -> Result<Vec<ChapterMeta>, String> {
    let dir = PathBuf::from(&path);
    storage::reorder_chapters(&dir, &file_names).map_err(|e| e.to_string())
}