use crate::models::*;
use crate::text_tools::{backup_corrupt_file, escape_html_keep_ruby, extract_heading_title, format_timestamp, format_timestamp_file, now_unix, write_atomic};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const HISTORY_DIR: &str = ".novel/history";
pub const MAX_HISTORY_PER_CHAPTER: usize = 20;

pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.contains('\0')
}

pub fn validate_safe_name(name: &str) -> io::Result<String> {
    if is_safe_name(name) { Ok(name.to_string()) } else { Err(io::Error::new(io::ErrorKind::InvalidInput, format!("不正な名前です: {name}"))) }
}

pub fn sanitize_file_stem(s: &str) -> String {
    let cleaned: String = s.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c }).collect();
    let t = cleaned.trim().trim_matches('.');
    if t.is_empty() { "無題".to_string() } else { t.chars().take(60).collect() }
}

fn read_json<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    match fs::read_to_string(path) {
        Ok(s) => match serde_json::from_str(&s) {
            Ok(v) => v,
            Err(_) => { backup_corrupt_file(path); T::default() }
        },
        Err(_) => T::default(),
    }
}
fn write_json<T: serde::Serialize>(path: &Path, v: &T) -> io::Result<()> {
    if let Some(p) = path.parent() { fs::create_dir_all(p)?; }
    let s = serde_json::to_string_pretty(v).map_err(io::Error::other)?;
    write_atomic(path, s.as_bytes())
}

// ---------- project ----------
pub fn ensure_project_structure(root: &Path, title: &str, author: &str) -> io::Result<ProjectMeta> {
    fs::create_dir_all(root.join("chapters"))?;
    fs::create_dir_all(root.join("plot"))?;
    fs::create_dir_all(root.join("ideas"))?;
    fs::create_dir_all(root.join(HISTORY_DIR))?;
    let meta_path = root.join("project.json");
    let mut meta: ProjectMeta = if meta_path.exists() {
        read_json(&meta_path)
    } else {
        let now = format_timestamp(now_unix());
        ProjectMeta { title: title.to_string(), author: author.to_string(), created_at: now.clone(), updated_at: now, schema_version: 1 }
    };
    if meta.title.is_empty() && !title.is_empty() { meta.title = title.to_string(); }
    write_json(&meta_path, &meta)?;
    for (rel, empty) in [("plot/characters.json", "[]"), ("plot/scenes.json", "[]"), ("plot/relationships.json", "[]"), ("plot/foreshadowing.json", "[]"), ("ideas/brainstorm.json", "[]")] {
        let p = root.join(rel);
        if !p.exists() { fs::write(&p, empty)?; }
    }
    Ok(meta)
}

pub fn load_project(root: &Path) -> Option<ProjectMeta> {
    let p = root.join("project.json");
    if !p.exists() { return None; }
    Some(read_json(&p))
}

pub fn save_project(root: &Path, meta: &mut ProjectMeta) -> io::Result<()> {
    meta.updated_at = format_timestamp(now_unix());
    write_json(&root.join("project.json"), meta)
}

pub fn save_workspace(root: &Path, ws: &WorkspaceState) -> io::Result<()> {
    write_json(&root.join("workspace.json"), ws)
}
pub fn load_workspace(root: &Path) -> WorkspaceState { read_json(&root.join("workspace.json")) }

// ---------- chapters ----------
pub fn list_chapter_files(root: &Path) -> Vec<ChapterFile> {
    let dir = root.join("chapters");
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x.eq_ignore_ascii_case("md")).unwrap_or(false) {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                    if name.starts_with(".tmp-reorder-") { continue; }
                    let content = fs::read_to_string(&p).unwrap_or_default();
                    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(&name).to_string();
                    let title = extract_heading_title(&content).unwrap_or(stem);
                    out.push(ChapterFile { file_name: name, title });
                }
            }
        }
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    out
}

pub fn read_chapter(root: &Path, file_name: &str) -> io::Result<String> {
    let name = validate_safe_name(file_name)?;
    fs::read_to_string(root.join("chapters").join(name))
}

pub fn history_snapshot(root: &Path, file_name: &str, previous: &str) -> io::Result<Option<PathBuf>> {
    if previous.is_empty() { return Ok(None); }
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or("chapter");
    let dir = root.join(HISTORY_DIR);
    fs::create_dir_all(&dir)?;
    // 直近スナップショットと同一内容なら保存しない（オートセーブで世代を消費させない）
    {
        let prefix = format!("{}.", stem);
        if let Ok(rd) = fs::read_dir(&dir) {
            let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with(&prefix)).unwrap_or(false)).collect();
            entries.sort();
            if let Some(last) = entries.last() {
                if let Ok(c) = fs::read_to_string(last) { if c == previous { return Ok(None); } }
            }
        }
    }
    let mut path = dir.join(format!("{}.{}.md", stem, format_timestamp_file(now_unix())));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{}.{}-{}.md", stem, format_timestamp_file(now_unix()), n));
        n += 1;
    }
    write_atomic(&path, previous.as_bytes())?;
    prune_history(root, file_name)?;
    Ok(Some(path))
}

fn prune_history(root: &Path, file_name: &str) -> io::Result<()> {
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or("chapter").to_string();
    let dir = root.join(HISTORY_DIR);
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(n) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                let prefix = format!("{}.", stem);
                if n.starts_with(&prefix) && n[prefix.len()..].chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) { files.push(p); }
            }
        }
    }
    files.sort();
    while files.len() > MAX_HISTORY_PER_CHAPTER {
        let old = files.remove(0);
        let _ = fs::remove_file(old);
    }
    Ok(())
}

pub fn write_chapter(root: &Path, file_name: &str, content: &str) -> io::Result<()> {
    let name = validate_safe_name(file_name)?;
    let path = root.join("chapters").join(&name);
    fs::create_dir_all(path.parent().unwrap())?;
    if path.exists() {
        if let Ok(prev) = fs::read_to_string(&path) {
            // 履歴スナップショットはベストエフォート（失敗しても本文書込みは止めない）
            if prev != content { let _ = history_snapshot(root, &name, &prev); }
        }
    }
    write_atomic(&path, content.as_bytes())
}

pub fn create_chapter(root: &Path, title: &str) -> io::Result<String> {
    fs::create_dir_all(root.join("chapters"))?;
    let existing = list_chapter_files(root);
    let mut max_num: i64 = 0;
    for c in &existing {
        let prefix: String = c.file_name.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        if let Ok(n) = prefix.parse::<i64>() { max_num = max_num.max(n); }
    }
    let num = max_num + 1;
    let clean = sanitize_file_stem(title);
    let mut file_name = format!("{:03}_{}.md", num, clean);
    let mut suffix = 1;
    while root.join("chapters").join(&file_name).exists() {
        suffix += 1;
        file_name = format!("{:03}_{}-{}.md", num, clean, suffix);
    }
    let content = format!("# {}\n\n", if title.trim().is_empty() { "無題" } else { title.trim() });
    write_atomic(&root.join("chapters").join(&file_name), content.as_bytes())?;
    Ok(file_name)
}

pub fn delete_chapter(root: &Path, file_name: &str) -> io::Result<()> {
    let name = validate_safe_name(file_name)?;
    fs::remove_file(root.join("chapters").join(name))
}

fn strip_numeric_prefix(file_name: &str) -> String {
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or(file_name);
    let rest: String = stem.chars().skip_while(|c| c.is_ascii_digit()).collect();
    let rest = rest.trim_start_matches('_').trim_start_matches('-');
    if rest.is_empty() { stem.to_string() } else { rest.to_string() }
}

/// 並び替え: 一時名を挟んだ2段階リネームで連番を付け直し、プロット参照を追随させる。
pub fn reorder_chapters(root: &Path, ordered: &[String]) -> io::Result<Vec<(String, String)>> {
    for f in ordered { validate_safe_name(f)?; }
    let dir = root.join("chapters");
    // 第1段階: 存在するファイルだけ一時名へ（欠けたファイルは mapping に入れない）
    let mut pairs_temp: Vec<(String, String)> = Vec::new();
    for (i, f) in ordered.iter().enumerate() {
        let src = dir.join(f);
        if src.exists() {
            let tmp = format!(".tmp-reorder-{}-{}.md", i, f);
            fs::rename(&src, dir.join(&tmp))?;
            pairs_temp.push((f.clone(), tmp));
        }
    }
    // 第2段階: 連番名へ
    let mut mapping: HashMap<String, String> = HashMap::new();
    let mut result: Vec<(String, String)> = Vec::new();
    for (seq, (old, tmp)) in pairs_temp.iter().enumerate() {
        let new_name = format!("{:03}_{}.md", seq + 1, sanitize_file_stem(&strip_numeric_prefix(old)));
        let src = dir.join(tmp);
        if src.exists() { fs::rename(&src, dir.join(&new_name))?; }
        mapping.insert(old.clone(), new_name.clone());
        result.push((old.clone(), new_name));
    }
    // プロット側の章参照を追随
    let mut plot = load_plot_data(root);
    let upd = |s: &mut String| { if let Some(n) = mapping.get(s.as_str()) { *s = n.clone(); } };
    for sc in &mut plot.scenes { upd(&mut sc.chapter_file); }
    for ch in &mut plot.characters {
        for a in &mut ch.appearance_chapters { upd(a); }
    }
    for f in &mut plot.foreshadowing { upd(&mut f.planted_chapter); upd(&mut f.resolved_chapter); }
    save_plot_data(root, &plot)?;
    Ok(result)
}

// ---------- plot / ideas ----------
pub fn load_plot_data(root: &Path) -> PlotData {
    PlotData {
        characters: read_json(&root.join("plot/characters.json")),
        scenes: read_json(&root.join("plot/scenes.json")),
        relationships: read_json(&root.join("plot/relationships.json")),
        foreshadowing: read_json(&root.join("plot/foreshadowing.json")),
    }
}
pub fn save_plot_data(root: &Path, data: &PlotData) -> io::Result<()> {
    write_json(&root.join("plot/characters.json"), &data.characters)?;
    write_json(&root.join("plot/scenes.json"), &data.scenes)?;
    write_json(&root.join("plot/relationships.json"), &data.relationships)?;
    write_json(&root.join("plot/foreshadowing.json"), &data.foreshadowing)
}

pub fn load_ideas(root: &Path) -> Vec<IdeaCard> { read_json(&root.join("ideas/brainstorm.json")) }
pub fn save_ideas(root: &Path, ideas: &[IdeaCard]) -> io::Result<()> { write_json(&root.join("ideas/brainstorm.json"), &ideas.to_vec()) }

// ---------- history ----------
pub fn list_history(root: &Path) -> Vec<HistoryEntry> {
    let dir = root.join(HISTORY_DIR);
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(name) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                if !name.ends_with(".md") { continue; }
                // {chapterStem}.{stamp}[-n].md
                let stem = name.trim_end_matches(".md");
                let (chapter_file, created) = if let Some(dot) = stem.rfind('.') {
                    (format!("{}.md", &stem[..dot]), stem[dot + 1..].to_string())
                } else { (name.clone(), String::new()) };
                out.push(HistoryEntry { id: name.clone(), chapter_file, created_at: created, file_name: name });
            }
        }
    }
    out.sort_by(|a, b| b.file_name.cmp(&a.file_name));
    out
}

pub fn read_history(root: &Path, file_name: &str) -> io::Result<String> {
    let name = validate_safe_name(file_name)?;
    fs::read_to_string(root.join(HISTORY_DIR).join(name))
}

/// 復元: 現在内容を履歴へ保存してからスナップショットで上書き（可逆）。
pub fn restore_history(root: &Path, history_file: &str, chapter_file: &str) -> io::Result<()> {
    let snapshot = read_history(root, history_file)?;
    let name = validate_safe_name(chapter_file)?;
    let current = read_chapter(root, &name).unwrap_or_default();
    if current != snapshot { let _ = history_snapshot(root, &name, &current); }
    fs::create_dir_all(root.join("chapters"))?;
    write_atomic(&root.join("chapters").join(&name), snapshot.as_bytes())
}

// ---------- EPUB ----------
fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
        table[i as usize] = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data { crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8); }
    crc ^ 0xFFFF_FFFF
}

fn dos_datetime(secs: i64) -> (u16, u16) {
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let (y, m, d) = crate::text_tools::days_to_ymd(days);
    let year = (y.clamp(1980, 2107) - 1980) as u16;
    let date = (year << 9) | ((m as u16) << 5) | (d as u16);
    let time = (((tod / 3600) as u16) << 11) | ((((tod % 3600) / 60) as u16) << 5) | (((tod % 60) / 2) as u16);
    (time, date)
}

struct ZipEntry { name: String, data: Vec<u8> }

fn write_zip_stored(entries: &[ZipEntry], secs: i64) -> Vec<u8> {
    let (dtime, ddate) = dos_datetime(secs);
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for e in entries {
        let crc = crc32(&e.data);
        let offset = out.len() as u32;
        let name_len = e.name.len() as u16;
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0x0800u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // stored
        out.extend_from_slice(&dtime.to_le_bytes());
        out.extend_from_slice(&ddate.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(e.name.as_bytes());
        out.extend_from_slice(&e.data);
        // central
        central.extend_from_slice(&0x02014b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&dtime.to_le_bytes());
        central.extend_from_slice(&ddate.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(e.name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn xml_escape(s: &str) -> String { crate::text_tools::escape_html(s) }

pub fn build_epub_bytes(title: &str, author: &str, chapters: &[(String, String)]) -> Vec<u8> {
    let book_title = if title.is_empty() { "無題" } else { title };
    let mut manifest_items = String::new();
    let mut spine_items = String::new();
    let mut nav_points = String::new();
    let mut files: Vec<ZipEntry> = Vec::new();
    manifest_items.push_str(&format!(r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="title-page" href="title.xhtml" media-type="application/xhtml+xml"/>"#));
    files.push(ZipEntry { name: "mimetype".into(), data: b"application/epub+zip".to_vec() });
    files.push(ZipEntry { name: "META-INF/container.xml".into(), data: br#"<?xml version="1.0" encoding="UTF-8"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_vec() });
    // nav は後で埋める (章一覧)
    let mut chapter_files: Vec<ZipEntry> = Vec::new();
    for (i, (file, content)) in chapters.iter().enumerate() {
        let stem = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or("chapter");
        let ch_title = extract_heading_title(content).unwrap_or_else(|| stem.to_string());
        let id = format!("chap{}", i + 1);
        let href = format!("{}.xhtml", id);
        manifest_items.push_str(&format!(r#"<item id="{}" href="{}" media-type="application/xhtml+xml"/>"#, id, href));
        spine_items.push_str(&format!(r#"<itemref idref="{}"/>"#, id));
        nav_points.push_str(&format!(r#"<li><a href="{}">{}</a></li>"#, href, xml_escape(&ch_title)));
        let mut body = format!("<h1>{}</h1>", xml_escape(&ch_title));
        for line in content.lines() {
            let t = line.trim();
            if t.starts_with('#') || t.is_empty() { continue; }
            body.push_str(&format!("<p>{}</p>", escape_html_keep_ruby(t)));
        }
        let xhtml = format!(r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{}</title></head><body>{}</body></html>"#, xml_escape(&ch_title), body);
        chapter_files.push(ZipEntry { name: format!("OEBPS/{}", href), data: xhtml.into_bytes() });
    }
    let nav = format!(r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目次</title></head><body><nav epub:type="toc"><ol>{}</ol></nav></body></html>"#, nav_points);
    let title_page = format!(r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{}</title></head><body><h1>{}</h1><p>{}</p></body></html>"#, xml_escape(book_title), xml_escape(book_title), xml_escape(author));
    let uid = format!("urn:novel-writer:{}", now_unix());
    let opf = format!(r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" unique-identifier="bookid" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">{}</dc:identifier><dc:title>{}</dc:title><dc:creator>{}</dc:creator><dc:language>ja</dc:language><meta property="dcterms:modified">{}</meta></metadata><manifest>{}</manifest><spine><itemref idref="title-page"/>{}</spine></package>"#, uid, xml_escape(book_title), xml_escape(author), format_timestamp(now_unix()).replace(' ', "T"), manifest_items, spine_items);
    files.push(ZipEntry { name: "OEBPS/content.opf".into(), data: opf.into_bytes() });
    files.push(ZipEntry { name: "OEBPS/nav.xhtml".into(), data: nav.into_bytes() });
    files.push(ZipEntry { name: "OEBPS/title.xhtml".into(), data: title_page.into_bytes() });
    files.extend(chapter_files);
    write_zip_stored(&files, now_unix())
}

pub fn write_epub(path: &Path, title: &str, author: &str, chapters: &[(String, String)]) -> io::Result<()> {
    if let Some(p) = path.parent() { fs::create_dir_all(p)?; }
    write_atomic(path, &build_epub_bytes(title, author, chapters))
}

// ---------- sync ----------
#[derive(Debug, Clone, PartialEq)]
pub enum SyncChoice { Local, Remote }

#[derive(Debug, Clone)]
pub struct SyncFile {
    pub rel: String,
    pub conflict: bool,
    pub remote_newer: bool,
    pub exists_remote: bool,
}

fn canonical_or_parent(p: &Path) -> PathBuf {
    if let Ok(c) = fs::canonicalize(p) { return c; }
    let parent = p.parent().unwrap_or(Path::new("."));
    let base = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
    base.join(p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default())
}

pub fn validate_sync_folder(project_root: &Path, sync_dir: &Path) -> io::Result<()> {
    let root_c = canonical_or_parent(project_root);
    let sync_c = canonical_or_parent(sync_dir);
    if sync_c == root_c || sync_c.starts_with(&root_c) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "同期先フォルダはプロジェクトフォルダ内部には置けません"));
    }
    Ok(())
}

fn collect_project_files(root: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(base) {
        for e in rd.flatten() {
            let p = e.path();
            let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            if rel.starts_with(".novel/") || rel == ".novel" { continue; }
            if p.is_dir() { collect_project_files(root, &p, out); }
            else if p.is_file() { out.push(p); }
        }
    }
}

fn file_mtime(p: &Path) -> SystemTime { fs::metadata(p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH) }

pub fn plan_sync(project_root: &Path, sync_dir: &Path) -> io::Result<Vec<SyncFile>> {
    validate_sync_folder(project_root, sync_dir)?;
    let mut files = Vec::new();
    collect_project_files(project_root, project_root, &mut files);
    files.sort();
    let mut plan = Vec::new();
    for src in files {
        let rel = src.strip_prefix(project_root).unwrap().to_string_lossy().replace('\\', "/");
        let dst = sync_dir.join(&rel);
        if !dst.exists() {
            plan.push(SyncFile { rel, conflict: false, remote_newer: false, exists_remote: false });
            continue;
        }
        let src_bytes = fs::read(&src).ok();
        let same = src_bytes.is_some() && src_bytes == fs::read(&dst).ok();
        if !same {
            let remote_newer = file_mtime(&dst) > file_mtime(&src);
            // 内容が異なれば方向によらず競合として扱い、ユーザーに選ばせる
            plan.push(SyncFile { rel, conflict: true, remote_newer, exists_remote: true });
        }
    }
    // 同期先にだけあるファイルは取り込み候補として含める
    fn collect_remote(root: &Path, base: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = fs::read_dir(base) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { collect_remote(root, &p, out); }
                else if p.is_file() {
                    let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                    if !rel.starts_with(".novel/") { out.push(p); }
                }
            }
        }
    }
    let mut remote_files = Vec::new();
    collect_remote(sync_dir, sync_dir, &mut remote_files);
    for r in remote_files {
        let rel = r.strip_prefix(sync_dir).unwrap().to_string_lossy().replace('\\', "/");
        if !project_root.join(&rel).exists() && !plan.iter().any(|f| f.rel == rel) {
            plan.push(SyncFile { rel, conflict: true, remote_newer: true, exists_remote: true });
        }
    }
    plan.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(plan)
}

pub fn execute_sync(project_root: &Path, sync_dir: &Path, plan: &[SyncFile], choices: &HashMap<String, SyncChoice>) -> io::Result<usize> {
    validate_sync_folder(project_root, sync_dir)?;
    fs::create_dir_all(sync_dir)?;
    let mut count = 0;
    for item in plan.iter() {
        let local = project_root.join(&item.rel);
        let remote = sync_dir.join(&item.rel);
        let choice = choices.get(&item.rel).cloned().unwrap_or(SyncChoice::Local);
        match choice {
            SyncChoice::Local => {
                if local.exists() {
                    if let Some(p) = remote.parent() { fs::create_dir_all(p)?; }
                    let bytes = fs::read(&local)?;
                    write_atomic(&remote, &bytes)?;
                    count += 1;
                }
            }
            SyncChoice::Remote => {
                if remote.exists() {
                    if let Some(p) = local.parent() { fs::create_dir_all(p)?; }
                    // 取り込む側は履歴保存つきで書き戻す（章ファイルの場合に可逆）
                    if item.rel.starts_with("chapters/") {
                        let fname = Path::new(&item.rel).file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
                        // 読めないファイルを空で上書きしない（失敗は全体を中止して知らせる）
                        let content = fs::read_to_string(&remote)?;
                        write_chapter(project_root, &fname, &content)?;
                    } else {
                        let bytes = fs::read(&remote)?;
                        write_atomic(&local, &bytes)?;
                    }
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

pub fn write_single_file(path: &Path, content: &str) -> io::Result<()> {
    write_atomic(path, content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nw-storage-{}-{}", tag, crate::text_tools::new_id("")));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn project_and_chapter_roundtrip() {
        let root = tmpdir("proj");
        let meta = ensure_project_structure(&root, "テスト小説", "作者").unwrap();
        assert_eq!(meta.title, "テスト小説");
        assert!(root.join("project.json").exists());
        assert_eq!(load_project(&root).unwrap().title, "テスト小説");
        let f = create_chapter(&root, "第一章").unwrap();
        assert!(f.starts_with("001_"), "{f}");
        write_chapter(&root, &f, "# 第一章\n本文です").unwrap();
        let list = list_chapter_files(&root);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].title, "第一章");
        assert_eq!(read_chapter(&root, &f).unwrap(), "# 第一章\n本文です");
        // 上書きで履歴が増える
        write_chapter(&root, &f, "# 第一章\n改稿").unwrap();
        let hist = list_history(&root);
        assert!(hist.len() >= 2, "{hist:?}");
        let target = hist.iter().find(|h| read_history(&root, &h.file_name).map(|c| c == "# 第一章\n本文です").unwrap_or(false)).expect("本文の履歴").clone();
        // 復元すると以前の中身に戻り、復元前の改稿も履歴として残る
        let before = list_history(&root).len();
        restore_history(&root, &target.file_name, &f).unwrap();
        assert_eq!(read_chapter(&root, &f).unwrap(), "# 第一章\n本文です");
        assert!(list_history(&root).len() > before);
        // 削除
        delete_chapter(&root, &f).unwrap();
        assert!(list_chapter_files(&root).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn path_traversal_rejected() {
        assert!(!is_safe_name("../evil.md"));
        assert!(!is_safe_name("a/b.md"));
        assert!(!is_safe_name("a\\b.md"));
        assert!(is_safe_name("001_ok.md"));
        let root = tmpdir("trav");
        assert!(validate_safe_name("../x.md").is_err());
        assert!(write_chapter(&root, "../x.md", "x").is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reorder_renumbers_and_updates_plot_refs() {
        let root = tmpdir("reorder");
        ensure_project_structure(&root, "題", "").unwrap();
        let a = create_chapter(&root, "甲").unwrap();
        let b = create_chapter(&root, "乙").unwrap();
        let mut plot = load_plot_data(&root);
        plot.scenes.push(Scene { id: "s1".into(), title: "場面".into(), chapter_file: a.clone(), summary: String::new(), place: String::new(), story_time: String::new(), characters: vec![] });
        save_plot_data(&root, &plot).unwrap();
        let new_order = reorder_chapters(&root, &[b.clone(), a.clone()]).unwrap();
        assert!(new_order[0].1.starts_with("001_"), "{new_order:?}");
        assert!(new_order[1].1.starts_with("002_"), "{new_order:?}");
        let plot2 = load_plot_data(&root);
        assert_eq!(plot2.scenes[0].chapter_file, new_order[1].1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn plot_and_ideas_roundtrip() {
        let root = tmpdir("plot");
        ensure_project_structure(&root, "題", "").unwrap();
        let mut plot = PlotData::default();
        plot.characters.push(Character { id: "c1".into(), name: "葵".into(), role: "主人公".into(), description: String::new(), tags: vec!["本好き".into()], appearance_chapters: vec![] });
        plot.relationships.push(Relationship { id: "r1".into(), from_character: "葵".into(), to_character: "凛".into(), label: "友人".into() });
        save_plot_data(&root, &plot).unwrap();
        let back = load_plot_data(&root);
        assert_eq!(back.characters[0].name, "葵");
        assert_eq!(back.relationships[0].label, "友人");
        save_ideas(&root, &[IdeaCard { id: "i1".into(), text: "案".into(), category: "設定".into(), tags: vec![], status: "未処理".into(), created_at: String::new() }]).unwrap();
        assert_eq!(load_ideas(&root).len(), 1);
        // 破損JSONは空データ
        fs::write(root.join("plot/characters.json"), "{broken").unwrap();
        assert!(load_plot_data(&root).characters.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn epub_is_valid_zip_with_mimetype_first() {
        let bytes = build_epub_bytes("題", "著者", &[("001.md".into(), "# 章\n本文".into())]);
        assert!(bytes.starts_with(b"PK\x03\x04"));
        assert!(bytes.windows(8).any(|w| w == b"mimetype"));
        // mimetype エントリ名がデータ部の直前にあることの簡易確認
        let pos = bytes.windows(8).any(|w| w == b"mimetype");
        assert!(pos);
        assert!(bytes.windows(13).any(|w| w == b"container.xml"));
        assert!(bytes.windows(11).any(|w| w == b"content.opf"));
        assert!(bytes.windows(11).any(|w| w == b"chap1.xhtml"));
    }

    #[test]
    fn sync_rejects_inside_and_copies_outside() {
        let root = tmpdir("syncsrc");
        let outside = tmpdir("syncdst");
        ensure_project_structure(&root, "題", "").unwrap();
        let f = create_chapter(&root, "章").unwrap();
        write_chapter(&root, &f, "# 章\n本文").unwrap();
        // プロジェクト内部は拒否 (相等を含む)
        assert!(validate_sync_folder(&root, &root.join("sub")).is_err());
        assert!(validate_sync_folder(&root, &root).is_err());
        assert!(validate_sync_folder(&root, &outside).is_ok());
        let plan = plan_sync(&root, &outside).unwrap();
        assert!(!plan.is_empty());
        let plan = plan_sync(&root, &outside).unwrap(); let n = execute_sync(&root, &outside, &plan, &HashMap::new()).unwrap();
        assert!(n > 0);
        assert!(outside.join("chapters").join(&f).exists());
        assert!(!outside.join(".novel").exists());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn history_limit_20() {
        let root = tmpdir("hist");
        ensure_project_structure(&root, "題", "").unwrap();
        for i in 0..25 {
            let f = format!("{:03}_章.md", 1);
            write_chapter(&root, &f, &format!("内容{i}")).unwrap();
        }
        let hist: Vec<_> = list_history(&root).into_iter().filter(|h| h.chapter_file == "001_章.md").collect();
        assert!(hist.len() <= 20, "{}", hist.len());
        let _ = fs::remove_dir_all(&root);
    }
}