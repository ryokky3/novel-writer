//! プロジェクト/章/設定のファイル I/O（PLAN.md §3 file_store の Phase 0 サブセット）。

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::models::{
    Chapter, ChapterMeta, EpubChapter, HistoryEntry, IdeaCard, PlotData, ProjectMeta,
    WorkspaceState,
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
    // 上書き前に現在の内容を履歴へ退避する（自動バックアップ）
    if path.exists() {
        if let Ok(current) = fs::read_to_string(&path) {
            if current != content && !current.is_empty() {
                let _ = write_history_snapshot(dir, file_name, &current);
            }
        }
    }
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

/// XML特殊文字をエスケープする（EPUBのOPF/XHTML用）。
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xhtml_document(title: &str, body_html: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"ja\" lang=\"ja\"><head><title>{}</title></head><body>{}</body></html>",
        xml_escape(title),
        body_html
    )
}

/// MarkdownをXHTMLフラグメントへ変換する。
fn markdown_to_xhtml(markdown: &str) -> String {
    let parser = pulldown_cmark::Parser::new(markdown);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    html
}

/// EPUBファイルを書き出す（Phase 4）。
/// mimetype を先頭に無圧縮で格納するEPUB3形式の最小構成。
pub fn write_epub(
    path: &Path,
    title: &str,
    author: &str,
    chapters: &[EpubChapter],
) -> std::io::Result<()> {
    let file = fs::File::create(path)?;
    let mut zip = zip::ZipWriter::new(file);

    let stored = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/epub+zip")?;

    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("META-INF/container.xml", deflated)?;
    zip.write_all(
        b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )?;

    // ナビゲーション（目次）
    let mut nav_body = String::from("<nav epub:type=\"toc\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><h1>目次</h1><ol>");
    for (i, chapter) in chapters.iter().enumerate() {
        nav_body.push_str(&format!(
            "<li><a href=\"chapter{}.xhtml\">{}</a></li>",
            i + 1,
            xml_escape(&chapter.title)
        ));
    }
    nav_body.push_str("</ol></nav>");
    zip.start_file("OEBPS/nav.xhtml", deflated)?;
    zip.write_all(xhtml_document("目次", &nav_body).as_bytes())?;

    // タイトルページ
    let mut title_body = format!("<h1>{}</h1>", xml_escape(title));
    if !author.trim().is_empty() {
        title_body.push_str(&format!("<p>{}</p>", xml_escape(author)));
    }
    zip.start_file("OEBPS/title.xhtml", deflated)?;
    zip.write_all(xhtml_document(title, &title_body).as_bytes())?;

    // 章ごとのXHTML
    for (i, chapter) in chapters.iter().enumerate() {
        let mut body = markdown_to_xhtml(&chapter.content);
        let first_line = chapter.content.lines().map(|l| l.trim()).find(|l| !l.is_empty());
        if !first_line.unwrap_or("").starts_with('#') {
            body = format!("<h1>{}</h1>\n{}", xml_escape(&chapter.title), body);
        }
        zip.start_file(format!("OEBPS/chapter{}.xhtml", i + 1), deflated)?;
        zip.write_all(xhtml_document(&chapter.title, &body).as_bytes())?;
    }

    // パッケージ文書（OPF）
    let identifier = format!(
        "urn:novel-writer:{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let mut manifest = String::from(
        "<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>",
    );
    manifest.push_str("<item id=\"title-page\" href=\"title.xhtml\" media-type=\"application/xhtml+xml\"/>");
    for i in 0..chapters.len() {
        manifest.push_str(&format!(
            "<item id=\"chap{}\" href=\"chapter{}.xhtml\" media-type=\"application/xhtml+xml\"/>",
            i + 1,
            i + 1
        ));
    }
    let mut spine = String::from("<itemref idref=\"title-page\"/>");
    for i in 0..chapters.len() {
        spine.push_str(&format!("<itemref idref=\"chap{}\"/>", i + 1));
    }
    spine.push_str("<itemref idref=\"nav\"/>");

    let creator = if author.trim().is_empty() {
        String::new()
    } else {
        format!("<dc:creator>{}</dc:creator>", xml_escape(author))
    };
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\"ja\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"book-id\">{}</dc:identifier><dc:title>{}</dc:title>{}<dc:language>ja</dc:language><meta property=\"dcterms:modified\">{}</meta></metadata><manifest>{}</manifest><spine>{}</spine></package>",
        xml_escape(&identifier),
        xml_escape(title),
        creator,
        crate::models::iso8601_now(),
        manifest,
        spine
    );
    zip.start_file("OEBPS/content.opf", deflated)?;
    zip.write_all(opf.as_bytes())?;

    zip.finish()?;
    Ok(())
}
/// 章の現在内容を履歴（`.novel/history/`）へ保存する。同一章は最大20世代保持する。
fn write_history_snapshot(dir: &Path, file_name: &str, content: &str) -> std::io::Result<()> {
    let history_dir = dir.join(".novel").join("history");
    fs::create_dir_all(&history_dir)?;
    let stamp = crate::models::iso8601_now().replace(':', "-");
    let entry_name = format!("{stamp}_{file_name}");
    let entry_path = history_dir.join(&entry_name);
    if entry_path.exists() {
        return Ok(());
    }
    fs::write(&entry_path, content)?;

    // 世代数制限: 古い順に削除する
    let suffix = format!("_{file_name}");
    let mut entries: Vec<String> = Vec::new();
    for entry in fs::read_dir(&history_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.path().is_file() && name.ends_with(&suffix) {
            entries.push(name);
        }
    }
    entries.sort();
    while entries.len() > 20 {
        let oldest = entries.remove(0);
        let _ = fs::remove_file(history_dir.join(oldest));
    }
    Ok(())
}

/// 指定章の履歴一覧を新しい順に返す。
pub fn list_history(dir: &Path, file_name: &str) -> std::io::Result<Vec<HistoryEntry>> {
    let history_dir = dir.join(".novel").join("history");
    if !history_dir.exists() {
        return Ok(Vec::new());
    }
    let suffix = format!("_{file_name}");
    let mut entries = Vec::new();
    for entry in fs::read_dir(&history_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if !name.ends_with(&suffix) {
            continue;
        }
        let stamp = name.split('_').next().unwrap_or_default();
        // "2026-12-07T12-00-00.000Z" の '-' 区切り時刻を ':' へ戻す（日付部の '-' は維持）
        let created_at = restore_timestamp(stamp);
        entries.push(HistoryEntry {
            size: entry.metadata().map(|m| m.len()).unwrap_or(0),
            id: name,
            file_name: file_name.to_string(),
            created_at,
        });
    }
    entries.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(entries)
}

fn restore_timestamp(stamp: &str) -> String {
    // 日付(YYYY-MM-DD)と時刻(hh-mm-ss.mmmZ)を分けて、時刻側の '-' を ':' へ戻す
    match stamp.split_once('T') {
        Some((date, time)) => format!("{date}T{}", time.replace('-', ":")),
        None => stamp.to_string(),
    }
}

/// 履歴1件の内容を読み込む。
pub fn read_history(dir: &Path, history_id: &str) -> std::io::Result<String> {
    if history_id.contains('\\') || history_id.contains('/') || history_id.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "不正な履歴IDです",
        ));
    }
    fs::read_to_string(dir.join(".novel").join("history").join(history_id))
}

/// 履歴を章へ復元する。復元前の現在内容も履歴に保存される。
pub fn restore_history(
    dir: &Path,
    file_name: &str,
    history_id: &str,
) -> std::io::Result<ChapterMeta> {
    let content = read_history(dir, history_id)?;
    write_chapter(dir, file_name, &content)
}

/// プロジェクト内ファイル（`.novel/` を除く）の相対パス一覧を集める。
fn collect_project_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        if dir == root && name == ".novel" {
            continue;
        }
        if path.is_dir() {
            collect_project_files(root, &path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn relative_slash_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"))
}

/// 同期先が新しい（内容が異なり、同期先の更新時刻が新しい）ファイルの一覧を返す。
pub fn list_sync_conflicts(source: &Path, target: &Path) -> std::io::Result<Vec<String>> {
    let mut files = Vec::new();
    collect_project_files(source, source, &mut files)?;
    let mut conflicts = Vec::new();
    for src_path in files {
        let rel = match src_path.strip_prefix(source) {
            Ok(r) => r.to_path_buf(),
            Err(_) => continue,
        };
        let dst_path = target.join(&rel);
        if !dst_path.is_file() {
            continue;
        }
        let src_bytes = fs::read(&src_path)?;
        let dst_bytes = fs::read(&dst_path)?;
        if src_bytes == dst_bytes {
            continue;
        }
        let src_mtime = fs::metadata(&src_path).and_then(|m| m.modified()).ok();
        let dst_mtime = fs::metadata(&dst_path).and_then(|m| m.modified()).ok();
        if let (Some(s), Some(d)) = (src_mtime, dst_mtime) {
            if d > s {
                conflicts.push(relative_slash_path(source, &src_path));
            }
        }
    }
    conflicts.sort();
    Ok(conflicts)
}

/// プロジェクトを同期先フォルダへコピーする（`.novel/` は除外）。コピーしたファイル数を返す。
pub fn sync_to_folder(source: &Path, target: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(target)?;
    let source_canon = fs::canonicalize(source)?;
    let target_canon = fs::canonicalize(target)?;
    if target_canon.starts_with(&source_canon) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "同期先フォルダがプロジェクト内部にあります",
        ));
    }
    let mut files = Vec::new();
    collect_project_files(source, source, &mut files)?;
    let mut count = 0;
    for src_path in files {
        let rel = src_path.strip_prefix(source).map_err(std::io::Error::other)?;
        let dst_path = target.join(rel);
        if let Some(parent) = dst_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src_path, &dst_path)?;
        count += 1;
    }
    Ok(count)
}

/// 同期先フォルダから指定ファイルを取り込む（同期先優先の解決用）。
pub fn import_from_folder(
    source: &Path,
    target: &Path,
    rel_paths: &[String],
) -> std::io::Result<usize> {
    let mut count = 0;
    for rel in rel_paths {
        let normalized = rel.replace('\\', "/");
        if normalized.starts_with('/')
            || normalized.split('/').any(|seg| seg == ".." || seg.is_empty())
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "不正なファイルパスです",
            ));
        }
        let src_path = target.join(&normalized);
        if !src_path.is_file() {
            continue;
        }
        let dst_path = source.join(&normalized);
        if let Some(parent) = dst_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src_path, &dst_path)?;
        count += 1;
    }
    Ok(count)
}
/// 章を新規作成する（次の連番ファイル名を自動採番）。FLTK アプリと共用する。
pub fn create_chapter_in_project(dir: &Path, title: &str) -> std::io::Result<Chapter> {
    let chapters = list_chapters(dir)?;
    let mut index = 1;
    for name in chapters.iter().map(|c| c.file_name.as_str()) {
        // 先頭の連番部分（例: 001）を取り出して最大値を追跡
        if let Some(n) = leading_number(name) {
            index = index.max(n + 1);
        }
    }
    let safe_title = sanitize_file_name(title);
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
    let meta = write_chapter(dir, &file_name, &content)?;
    Ok(Chapter { meta, content })
}

/// 章を保存し、プロジェクトの updated_at も更新する。FLTK アプリと共用する。
pub fn save_chapter_in_project(
    dir: &Path,
    file_name: &str,
    content: &str,
) -> std::io::Result<ChapterMeta> {
    let meta = write_chapter(dir, file_name, content)?;
    if let Ok(mut project_meta) = read_project_meta(dir) {
        project_meta.updated_at = crate::models::iso8601_now();
        let _ = write_project_meta(dir, &project_meta);
    }
    Ok(meta)
}

/// 単一の .md ファイルを Quick Write モードで開く（プロジェクト概念を介在させない）。
pub fn open_single_file(path: &Path) -> std::io::Result<Chapter> {
    if !path.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("ファイルが存在しません: {}", path.display()),
        ));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    if ext.as_deref() != Some("md") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            ".md ファイルのみ開けます",
        ));
    }
    let content = fs::read_to_string(path)?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled.md")
        .to_string();
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled")
        .to_string();
    Ok(Chapter {
        meta: ChapterMeta {
            file_name,
            title,
            char_count: count_chars(&content),
        },
        content,
    })
}

/// 単一の .md ファイルを保存する（Quick Write モード用）。空白類を除く文字数を返す。
pub fn save_single_file_content(path: &Path, content: &str) -> std::io::Result<u64> {
    fs::write(path, content)?;
    Ok(count_chars(content))
}

/// 新規の .md ファイルを作成して開く（Quick Write 用）。
/// 既存の場合はエラーを返す。
pub fn create_single_file_at(path: &Path) -> std::io::Result<Chapter> {
    if path.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("ファイルが既に存在します: {}", path.display()),
        ));
    }
    fs::write(path, "")?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled.md")
        .to_string();
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled")
        .to_string();
    Ok(Chapter {
        meta: ChapterMeta {
            file_name,
            title,
            char_count: 0,
        },
        content: String::new(),
    })
}

/// ファイル名（例: 001_chapter.md や 001.md）の先頭連番を取り出す。
pub(crate) fn leading_number(name: &str) -> Option<u32> {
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
pub fn count_chars(content: &str) -> u64 {
    content.chars().filter(|c| !c.is_whitespace()).count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PlotCharacter, PlotForeshadowing, PlotRelationship, PlotScene};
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
    fn test_write_epub() {
        use std::io::Read;
        let dir = temp_dir("epub");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("book.epub");
        let chapters = vec![EpubChapter {
            title: "第一章".into(),
            content: "# 第一章\n\n本文**太字**です。".into(),
        }];
        write_epub(&path, "テスト小説 & 冒険", "作者", &chapters).unwrap();

        let file = fs::File::open(&path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        // mimetype が先頭で無圧縮であること
        assert_eq!(archive.by_name("mimetype").unwrap().name(), "mimetype");
        let mut mime = String::new();
        archive.by_name("mimetype").unwrap().read_to_string(&mut mime).unwrap();
        assert_eq!(mime, "application/epub+zip");

        let mut opf = String::new();
        archive.by_name("OEBPS/content.opf").unwrap().read_to_string(&mut opf).unwrap();
        assert!(opf.contains("テスト小説 &amp; 冒険"));

        let mut chapter = String::new();
        archive.by_name("OEBPS/chapter1.xhtml").unwrap().read_to_string(&mut chapter).unwrap();
        assert!(chapter.contains("第一章"));
        assert!(chapter.contains("<strong>"));

        fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn test_history_snapshot_and_restore() {
        let dir = temp_dir("history");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();
        write_chapter(&dir, "001_a.md", "v1").unwrap();
        write_chapter(&dir, "001_a.md", "v2").unwrap();

        let history = list_history(&dir, "001_a.md").unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(read_history(&dir, &history[0].id).unwrap(), "v1");

        let meta = restore_history(&dir, "001_a.md", &history[0].id).unwrap();
        assert_eq!(meta.file_name, "001_a.md");
        assert_eq!(read_chapter(&dir, "001_a.md").unwrap().content, "v1");
        // 復元前の v2 も履歴に残る
        assert_eq!(list_history(&dir, "001_a.md").unwrap().len(), 2);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_sync_folder() {
        let src = temp_dir("sync-src");
        let dst = temp_dir("sync-dst");
        create_project_structure(&src, &ProjectMeta::default()).unwrap();
        fs::create_dir_all(&dst).unwrap();
        write_chapter(&src, "001_a.md", "local").unwrap();

        let count = sync_to_folder(&src, &dst).unwrap();
        assert!(count >= 1);
        assert_eq!(
            fs::read_to_string(dst.join("chapters").join("001_a.md")).unwrap(),
            "local"
        );

        // 同期先を変更（少し待って更新時刻を新しくする）
        std::thread::sleep(std::time::Duration::from_millis(50));
        fs::write(dst.join("chapters").join("001_a.md"), "remote").unwrap();
        let conflicts = list_sync_conflicts(&src, &dst).unwrap();
        assert_eq!(conflicts, vec!["chapters/001_a.md".to_string()]);

        let imported = import_from_folder(&src, &dst, &conflicts).unwrap();
        assert_eq!(imported, 1);
        assert_eq!(read_chapter(&src, "001_a.md").unwrap().content, "remote");
        // 内容が一致したので競合は解消される
        assert!(list_sync_conflicts(&src, &dst).unwrap().is_empty());

        // プロジェクト内部への同期は拒否される
        assert!(sync_to_folder(&src, &src.join("inside")).is_err());

        fs::remove_dir_all(&src).unwrap();
        fs::remove_dir_all(&dst).unwrap();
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

    #[test]
    fn test_create_chapter_in_project_roundtrip() {
        let dir = temp_dir("fltk-create-chapter");
        create_project_structure(&dir, &ProjectMeta::default()).unwrap();

        let chapter = create_chapter_in_project(&dir, "新しい章").unwrap();
        assert!(chapter.meta.file_name.ends_with(".md"));
        assert_eq!(chapter.content, "# 新しい章\n\n");

        let body = "# 新しい章\n\n本文です。";
        let meta = save_chapter_in_project(&dir, &chapter.meta.file_name, body).unwrap();
        assert_eq!(meta.char_count, count_chars(body));
        assert_eq!(
            read_chapter(&dir, &chapter.meta.file_name).unwrap().content,
            body
        );
        // 保存で project.json が読める状態を保つ（updated_at ほ更新）
        let _ = read_project_meta(&dir).unwrap();

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_single_file_roundtrip_and_guards() {
        let dir = temp_dir("fltk-single");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("quick.md");

        create_single_file_at(&path).unwrap();
        // 既存ファイルは上書きしない
        assert!(create_single_file_at(&path).is_err());

        let body = "単一ファイル本文";
        let count = save_single_file_content(&path, body).unwrap();
        assert_eq!(count, count_chars(body));

        let opened = open_single_file(&path).unwrap();
        assert_eq!(opened.content, body);
        assert_eq!(opened.meta.title, "quick");

        // .md 以外は開けない
        let txt = dir.join("memo.txt");
        fs::write(&txt, "text").unwrap();
        assert!(open_single_file(&txt).is_err());

        fs::remove_dir_all(&dir).unwrap();
    }
}
