//! プロジェクト/章/設定のファイル I/O（PLAN.md §3 file_store の Phase 0 サブセット）。

use std::fs;
use std::path::{Path, PathBuf};

use crate::models::{
    Chapter, ChapterMeta, IdeaCard, PlotData, PlotCharacter, PlotForeshadowing,
    PlotRelationship, PlotScene, ProjectMeta, WorkspaceState,
};

/// プロジェクトフォルダの標準レイアウトを作成する。
pub fn create_project_structure(dir: &Path, meta: &ProjectMeta) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    fs::create_dir_all(dir.join("chapters"))?;
    fs::create_dir_all(dir.join("characters"))?;
    fs::create_dir_all(dir.join("settings"))?;
    fs::create_dir_all(dir.join("ideas"))?;
    fs::create_dir_all(dir.join("plot"))?;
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

/// プロットデータ（Phase 2）を `plot/` 配下のJSONから読み込む。
/// ファイルが無い・壊れている場合は空のデータとして扱う。
pub fn read_plot_data(dir: &Path) -> PlotData {
    let plot_dir = dir.join("plot");
    PlotData {
        characters: read_json_vec(&plot_dir.join("characters.json")),
        scenes: read_json_vec(&plot_dir.join("scenes.json")),
        foreshadowings: read_json_vec(&plot_dir.join("foreshadowing.json")),
        relationships: read_json_vec(&plot_dir.join("relationships.json")),
    }
}

fn read_json_vec<T>(path: &Path) -> Vec<T>
where
    T: serde::de::DeserializeOwned,
{
    fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// プロットデータを `plot/` 配下のJSONへ保存する。
pub fn write_plot_data(dir: &Path, data: &PlotData) -> std::io::Result<()> {
    let plot_dir = dir.join("plot");
    fs::create_dir_all(&plot_dir)?;
    write_json(&plot_dir.join("characters.json"), &data.characters)?;
    write_json(&plot_dir.join("scenes.json"), &data.scenes)?;
    write_json(&plot_dir.join("foreshadowing.json"), &data.foreshadowings)?;
    write_json(&plot_dir.join("relationships.json"), &data.relationships)?;
    Ok(())
}

fn write_json<T>(path: &Path, value: &T) -> std::io::Result<()>
where
    T: serde::Serialize,
{
    let json = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    fs::write(path, json)
}

/// 章を指定順序に並び替え、連番ファイル名（001_...）を付け直す。
/// 一時名を挟んだ2段階リネームで衝突を避ける。
pub fn reorder_chapters(dir: &Path, ordered: &[String]) -> std::io::Result<Vec<ChapterMeta>> {
    let chapters_dir = dir.join("chapters");
    for name in ordered {
        if name.contains('\\') || name.contains('/') || name.contains("..") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "不正なファイル名です",
            ));
        }
        if !chapters_dir.join(name).is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("章ファイルが存在しません: {name}"),
            ));
        }
    }

    let finals: Vec<String> = ordered
        .iter()
        .enumerate()
        .map(|(i, name)| format!("{:03}_{}.md", i + 1, title_part_from_file_name(name)))
        .collect();

    // 第1段階: 一時名へ
    let mut temps: Vec<String> = Vec::with_capacity(ordered.len());
    for (i, name) in ordered.iter().enumerate() {
        let temp = format!(".tmp-reorder-{i}.md");
        if chapters_dir.join(&temp).exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "並び替え用の一時ファイルが既に存在します",
            ));
        }
        fs::rename(chapters_dir.join(name), chapters_dir.join(&temp))?;
        temps.push(temp);
    }
    // 第2段階: 最終名へ
    for (temp, fin) in temps.iter().zip(finals.iter()) {
        fs::rename(chapters_dir.join(temp), chapters_dir.join(fin))?;
    }

    list_chapters(dir)
}

/// `001_prologue.md` から連番を除いた部分（`prologue`）を取り出す。
fn title_part_from_file_name(file_name: &str) -> String {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("chapter");
    let digits: String = stem.chars().take_while(|c| c.is_ascii_digit()).collect();
    let rest = if digits.is_empty() {
        stem
    } else {
        stem[digits.len()..].strip_prefix('_').unwrap_or(&stem[digits.len()..])
    };
    if rest.is_empty() {
        String::from("chapter")
    } else {
        rest.to_string()
    }
}
/// アイデアカード（Phase 3）を読み込む。無ければ空の一覧を返す。
pub fn read_ideas(dir: &Path) -> Vec<IdeaCard> {
    read_json_vec(&dir.join("ideas").join("brainstorm.json"))
}

/// アイデアカードを保存する。
pub fn write_ideas(dir: &Path, ideas: &[IdeaCard]) -> std::io::Result<()> {
    let ideas_dir = dir.join("ideas");
    fs::create_dir_all(&ideas_dir)?;
    write_json(&ideas_dir.join("brainstorm.json"), &ideas)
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

    #[test]
    fn test_plot_data_roundtrip() {
        let dir = temp_dir("plot");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();

        // 初期状態は空
        let empty = read_plot_data(&dir);
        assert!(empty.characters.is_empty());
        assert!(empty.scenes.is_empty());

        let data = PlotData {
            characters: vec![PlotCharacter {
                id: "c1".into(),
                name: "主人公".into(),
                role: "主人公".into(),
                description: String::new(),
                appearance_chapters: vec!["001_first.md".into()],
                tags: vec!["main".into()],
            }],
            scenes: vec![PlotScene {
                id: "s1".into(),
                title: "導入".into(),
                chapter_file: Some("001_first.md".into()),
                summary: "始まり".into(),
                character_ids: vec!["c1".into()],
                location: String::new(),
                timeframe: String::new(),
            }],
            foreshadowings: vec![PlotForeshadowing {
                id: "f1".into(),
                title: "鍵".into(),
                description: String::new(),
                status: "unresolved".into(),
                chapter_planted: Some("001_first.md".into()),
                chapter_resolved: None,
                tags: Vec::new(),
            }],
            relationships: vec![PlotRelationship {
                id: "r1".into(),
                from_id: "c1".into(),
                to_id: "c1".into(),
                label: "自己".into(),
                description: String::new(),
            }],
        };
        write_plot_data(&dir, &data).unwrap();

        let loaded = read_plot_data(&dir);
        assert_eq!(loaded.characters.len(), 1);
        assert_eq!(loaded.characters[0].name, "主人公");
        assert_eq!(loaded.scenes[0].chapter_file.as_deref(), Some("001_first.md"));
        assert_eq!(loaded.foreshadowings[0].status, "unresolved");
        assert_eq!(loaded.relationships[0].label, "自己");
    }

    #[test]
    fn test_ideas_roundtrip() {
        let dir = temp_dir("ideas");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();
        assert!(read_ideas(&dir).is_empty());

        let ideas = vec![IdeaCard {
            id: "i1".into(),
            content: "月でパン屋を開く".into(),
            category: "設定".into(),
            tags: vec!["SF".into()],
            status: "new".into(),
        }];
        write_ideas(&dir, &ideas).unwrap();
        let loaded = read_ideas(&dir);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].content, "月でパン屋を開く");
        assert_eq!(loaded[0].category, "設定");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_reorder_chapters() {
        let dir = temp_dir("reorder");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();
        write_chapter(&dir, "002_second.md", "second").unwrap();
        write_chapter(&dir, "001_first.md", "first").unwrap();

        let list = reorder_chapters(
            &dir,
            &["002_second.md".into(), "001_first.md".into()],
        )
        .unwrap();
        assert_eq!(list[0].file_name, "001_second.md");
        assert_eq!(list[1].file_name, "002_first.md");
        assert_eq!(read_chapter(&dir, "001_second.md").unwrap().content, "second");
        assert_eq!(read_chapter(&dir, "002_first.md").unwrap().content, "first");

        fs::remove_dir_all(&dir).unwrap();
    }
}
