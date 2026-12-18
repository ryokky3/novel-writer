use crate::models::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------- basics ----------
pub fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}
pub fn now_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
static ID_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn new_id(prefix: &str) -> String {
    let n = ID_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{}{}-{}", prefix, now_millis(), n)
}

/// Civil date (proleptic Gregorian) from days since 1970-01-01 (Howard Hinnant algorithm).
pub fn days_to_ymd(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn format_timestamp(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let (y, m, d) = days_to_ymd(days);
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, tod / 3600, (tod % 3600) / 60, tod % 60)
}
pub fn format_timestamp_file(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let (y, m, d) = days_to_ymd(days);
    format!("{:04}{:02}{:02}{:02}{:02}{:02}", y, m, d, tod / 3600, (tod % 3600) / 60, tod % 60)
}

/// 空白類を除くUnicodeスカラー数。
pub fn count_chars(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

pub fn sanitize_text(text: &str) -> String {
    text.chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect()
}

/// 先頭の `# 見出し` をタイトルとして取り出す。無ければNone。
pub fn extract_heading_title(text: &str) -> Option<String> {
    for line in text.lines() {
        let t = line.trim().trim_start_matches('\u{feff}');
        if t.is_empty() { continue; }
        if let Some(rest) = t.strip_prefix("# ") {
            let s = rest.trim().to_string();
            if !s.is_empty() { return Some(s); }
        } else if let Some(rest) = t.strip_prefix('#') {
            let s = rest.trim().to_string();
            if !s.is_empty() { return Some(s); }
        }
        return None;
    }
    None
}

pub fn split_tags(s: &str) -> Vec<String> {
    s.split(|c: char| c == '、' || c == ',' || c == '，').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}
pub fn join_tags(tags: &[String]) -> String { tags.join("、") }

// ---------- display scale / window presets ----------
pub const SCALE_LEVELS: [f64; 11] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];
pub const DEFAULT_SCALE_LEVEL: usize = 5;

/// テーマ名（0=和紙 1=墨 2=紺 3=森 4=桜）。UIの色はテーマ×ダーク/ライトで決まる。
pub const THEME_NAMES: [&str; 5] = ["和紙", "墨", "紺", "森", "桜"];

pub fn theme_name(theme: usize) -> &'static str {
    THEME_NAMES[theme.min(THEME_NAMES.len() - 1)]
}

pub fn scale_at(level: usize) -> f64 { SCALE_LEVELS[level.min(SCALE_LEVELS.len() - 1)] }
pub fn scale_level_up(level: usize) -> usize { (level.min(SCALE_LEVELS.len() - 1) + 1).min(SCALE_LEVELS.len() - 1) }
pub fn scale_level_down(level: usize) -> usize { level.saturating_sub(1) }
pub fn scale_percent(level: usize) -> u32 { (scale_at(level) * 100.0).round() as u32 }
pub fn editor_font_size(level: usize) -> f32 { (14.0 * scale_at(level)) as f32 }

pub const WINDOW_PRESETS: [(&str, f64, f64); 3] = [("小さめ", 800.0, 600.0), ("普通", 1100.0, 800.0), ("大きめ", 1400.0, 950.0)];

pub fn window_preset(name: &str) -> Option<(f64, f64)> {
    WINDOW_PRESETS.iter().find(|(n, _, _)| *n == name).map(|(_, w, h)| (*w, *h))
}

/// サイズがプリセットに合えばその名前、合わなければ「カスタム」。
pub fn preset_name_for_size(w: f64, h: f64) -> String {
    for (n, pw, ph) in WINDOW_PRESETS {
        if (w - pw).abs() < 1.5 && (h - ph).abs() < 1.5 { return n.to_string(); }
    }
    "カスタム".to_string()
}

/// 表示プリセット: ウィンドウサイズではなく表示倍率（ブラウザのズーム相当）を指す。
/// 小さめ=90% / 普通=100% / 大きめ=110%（SCALE_LEVELS のインデックス）。
pub const DISPLAY_PRESETS: [(&str, usize); 3] = [("小さめ", 4), ("普通", 5), ("大きめ", 6)];

pub fn display_preset(name: &str) -> Option<usize> {
    DISPLAY_PRESETS.iter().find(|(n, _)| *n == name).map(|(_, l)| *l)
}

/// 倍率レベルがプリセットに合えばその名前、合わなければ「カスタム」。
pub fn preset_name_for_scale(level: usize) -> String {
    for (n, l) in DISPLAY_PRESETS {
        if l == level { return n.to_string(); }
    }
    "カスタム".to_string()
}

/// 設定を保存すべき「タイトルバーが掴める」重なり判定: 幅80px以上・高さ40px以上。
pub fn position_overlaps(a_x: f64, a_y: f64, a_w: f64, _a_h: f64, monitors: &[(f64, f64, f64, f64)]) -> bool {
    monitors.iter().any(|&(mx, my, mw, mh)| {
        let ox = (a_x + a_w).min(mx + mw) - a_x.max(mx);
        let oy = (a_y + 40.0).min(my + mh) - a_y.max(my);
        ox >= 80.0 && oy >= 40.0
    })
}

// ---------- settings file ----------
pub fn app_config_dir() -> PathBuf {
    if cfg!(windows) {
        if let Ok(v) = std::env::var("APPDATA") {
            if !v.is_empty() { return PathBuf::from(v).join("NovelWriterSlint"); }
        }
        if let Ok(v) = std::env::var("USERPROFILE") {
            return PathBuf::from(v).join("AppData").join("Roaming").join("NovelWriterSlint");
        }
    } else if cfg!(target_os = "macos") {
        if let Ok(v) = std::env::var("HOME") {
            return PathBuf::from(v).join("Library").join("Application Support").join("NovelWriterSlint");
        }
    } else {
        if let Ok(v) = std::env::var("XDG_CONFIG_HOME") {
            if !v.is_empty() { return PathBuf::from(v).join("NovelWriterSlint"); }
        }
        if let Ok(v) = std::env::var("HOME") {
            return PathBuf::from(v).join(".config").join("NovelWriterSlint");
        }
    }
    PathBuf::from(".novel-writer")
}

pub fn settings_path() -> PathBuf { app_config_dir().join("settings.json") }

/// 一時ファイルに書いて rename する原子的な書込み（途中失敗で元ファイルを壊さない）。
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(p) = path.parent() { if !p.as_os_str().is_empty() { std::fs::create_dir_all(p)?; } }
    let tmp = path.with_extension(format!("nw-tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => { let _ = std::fs::remove_file(&tmp); Err(e) }
    }
}

/// 破損JSONの控えを残す（次回保存での黙殺上書きを防ぐ）。
pub fn backup_corrupt_file(path: &Path) {
    let bak = path.with_extension("corrupt.bak");
    let _ = std::fs::copy(path, &bak);
}

pub fn load_settings_at(path: &Path) -> AppSettings {
    match std::fs::read_to_string(path) {
        Ok(s) => match serde_json::from_str(&s) {
            Ok(v) => v,
            Err(_) => { backup_corrupt_file(path); AppSettings::default() }
        },
        Err(_) => AppSettings::default(),
    }
}
pub fn load_settings() -> AppSettings { load_settings_at(&settings_path()) }

pub fn save_settings_at(path: &Path, settings: &AppSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let s = serde_json::to_string_pretty(settings).unwrap_or_else(|_| "{}".into());
    write_atomic(path, s.as_bytes())
}
pub fn save_settings(settings: &AppSettings) { let _ = save_settings_at(&settings_path(), settings); }

/// OSのダーク設定 (Windows レジストリを reg.exe 経由で読み、失敗時は false)。
pub fn os_prefers_dark() -> bool {
    if cfg!(windows) {
        if let Ok(out) = std::process::Command::new("reg")
            .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "/v", "AppsUseLightTheme"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for tok in text.split_whitespace() {
                if tok == "0x0" { return true; }
                if tok == "0x1" { return false; }
            }
        }
        false
    } else {
        std::env::var("COLORFGBG").map(|v| v.ends_with(";0")).unwrap_or(false)
    }
}

pub fn resolve_dark(settings: &AppSettings) -> bool {
    settings.dark.unwrap_or_else(os_prefers_dark)
}

// ---------- ruby ----------
fn is_word_char(c: char) -> bool {
    !c.is_whitespace() && !"、。,.!?！？「」『』（）()[]【】・:：;；\"'".contains(c)
}

/// カーソル位置の単語範囲 (char index 単位)。
pub fn word_range_at(text: &str, cursor_char: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let cur = cursor_char.min(chars.len());
    let mut start = cur;
    while start > 0 && is_word_char(chars[start - 1]) { start -= 1; }
    let mut end = cur;
    while end < chars.len() && is_word_char(chars[end]) { end += 1; }
    (start, end)
}

/// sel が空ならカーソル周辺単語に、ルビを付けて返す。対象が無ければ原文。
pub fn apply_ruby(text: &str, sel_start_char: usize, sel_end_char: usize, cursor_char: usize, ruby: &str) -> String {
    if ruby.trim().is_empty() { return text.to_string(); }
    let (mut s, mut e) = if sel_end_char > sel_start_char { (sel_start_char, sel_end_char) } else { word_range_at(text, cursor_char) };
    let total = text.chars().count();
    s = s.min(total); e = e.min(total);
    if s >= e { return text.to_string(); }
    let chars: Vec<char> = text.chars().collect();
    let base: String = chars[s..e].iter().collect();
    let mut out = String::new();
    out.extend(&chars[..s]);
    out.push_str(&format!("<ruby>{}<rt>{}</rt></ruby>", base, ruby.trim()));
    out.extend(&chars[e..]);
    out
}

// ---------- heading line ----------
/// 指定行 (0-based) を見出し化 / 段落化する。level 0=段落, 1..=3。
pub fn set_line_heading(text: &str, line_index: usize, level: usize) -> String {
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    if lines.is_empty() { lines.push(String::new()); }
    let idx = line_index.min(lines.len() - 1);
    let stripped = lines[idx].trim_start_matches('#').trim_start().to_string();
    lines[idx] = if level == 0 { stripped } else { format!("{} {}", "#".repeat(level.min(3)), stripped) };
    let sep = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = lines.join(sep);
    if text.ends_with('\n') { out.push('\n'); }
    out
}

pub fn char_index_from_byte(text: &str, byte: usize) -> usize {
    let mut count = 0;
    for (i, _) in text.char_indices() {
        if i >= byte { break; }
        count += 1;
    }
    count
}

pub fn line_index_at(text: &str, cursor_char: usize) -> usize {
    text.chars().take(cursor_char).filter(|c| *c == '\n').count()
}

// ---------- search ----------
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub file_name: String,
    pub title: String,
    pub line: usize, // 1-based
    pub excerpt: String,
    pub matched: String,
    /// 本文（content）先頭からのバイトオフセット（原本基準）
    pub offset: usize,
    pub end_offset: usize,
}

fn lower1(c: char) -> char { c.to_lowercase().next().unwrap_or(c) }

fn find_char_ci(haystack: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() || from > haystack.len() - needle.len() { return None; }
    (from..=haystack.len() - needle.len()).find(|&s| (0..needle.len()).all(|k| lower1(haystack[s + k]) == lower1(needle[k])))
}

pub fn search_chapters(chapters: &[(String, String, String)], query: &str) -> Vec<SearchHit> {
    // (file, title, content)
    let mut hits = Vec::new();
    if query.is_empty() { return hits; }
    let needle: Vec<char> = query.chars().collect();
    for (file, title, content) in chapters {
        let mut line_start_byte = 0usize;
        for (i, raw) in content.split_inclusive('\n').enumerate() {
            let line = raw.trim_end_matches(['\r', '\n']);
            let chars: Vec<char> = line.chars().collect();
            let mut from = 0usize;
            while let Some(pos) = find_char_ci(&chars, &needle, from) {
                let a = pos.saturating_sub(30);
                let b = (pos + needle.len() + 30).min(chars.len());
                let excerpt: String = chars[a..b].iter().collect();
                let matched: String = chars[pos..(pos + needle.len()).min(chars.len())].iter().collect();
                let byte_in_line: usize = chars[..pos].iter().map(|c| c.len_utf8()).sum();
                let byte_end_in_line: usize = chars[..(pos + needle.len()).min(chars.len())].iter().map(|c| c.len_utf8()).sum();
                hits.push(SearchHit { file_name: file.clone(), title: title.clone(), line: i + 1, excerpt, matched, offset: line_start_byte + byte_in_line, end_offset: line_start_byte + byte_end_in_line });
                if hits.len() >= 200 { return hits; }
                from = pos + 1;
                if from > chars.len() { break; }
            }
            line_start_byte += raw.len();
        }
    }
    hits
}

/// 先頭一致の byte offset と char offset。
pub fn find_first(content: &str, query: &str) -> Option<(usize, usize)> {
    if query.is_empty() { return None; }
    let chars: Vec<char> = content.chars().collect();
    let needle: Vec<char> = query.chars().collect();
    let pos = find_char_ci(&chars, &needle, 0)?;
    let byte: usize = chars[..pos].iter().map(|c| c.len_utf8()).sum();
    Some((byte, pos))
}

// ---------- export ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat { Pixiv, Writening, Aozora, Epub, Pdf, Markdown, Plain }

impl ExportFormat {
    pub fn from_name(name: &str) -> Self {
        match name {
            "Pixiv" => Self::Pixiv,
            "Writening" => Self::Writening,
            "青空文庫" => Self::Aozora,
            "EPUB" => Self::Epub,
            "PDF（HTML）" => Self::Pdf,
            "プレーンテキスト" => Self::Plain,
            _ => Self::Markdown,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pixiv => "Pixiv",
            Self::Writening => "Writening",
            Self::Aozora => "青空文庫",
            Self::Epub => "EPUB",
            Self::Pdf => "PDF（HTML）",
            Self::Markdown => "Markdown",
            Self::Plain => "プレーンテキスト",
        }
    }
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Pixiv | Self::Aozora | Self::Plain => "txt",
            Self::Epub => "epub",
            Self::Pdf => "html",
            _ => "md",
        }
    }
    pub const ALL: [ExportFormat; 7] = [Self::Pixiv, Self::Writening, Self::Aozora, Self::Epub, Self::Pdf, Self::Markdown, Self::Plain];
}

struct RubySeg { base: String, ruby: Option<String> }

fn parse_ruby_segments(s: &str) -> Vec<RubySeg> {
    let mut segs = Vec::new();
    let mut rest = s;
    loop {
        if let Some(start) = rest.find("<ruby>") {
            if start > 0 { segs.push(RubySeg { base: rest[..start].to_string(), ruby: None }); }
            let after = &rest[start + 6..];
            if let Some(rt_pos) = after.find("<rt>") {
                let base = after[..rt_pos].to_string();
                let after_rt = &after[rt_pos + 4..];
                let ruby = after_rt.split("</rt>").next().unwrap_or("").to_string();
                let tail = after_rt.split("</rt>").nth(1).unwrap_or("");
                let tail = tail.strip_prefix("</ruby>").unwrap_or(tail);
                segs.push(RubySeg { base, ruby: Some(ruby) });
                rest = tail;
                continue;
            }
        }
        // 基底《ルビ》形式も拾う
        if let Some(open) = rest.find('《') {
            if let Some(close_rel) = rest[open + '《'.len_utf8()..].find('》') {
                let close = open + '《'.len_utf8() + close_rel;
                let mut bstart = open;
                let chars: Vec<(usize, char)> = rest[..open].char_indices().collect();
                for (idx, ch) in chars.iter().rev() {
                    if "｜|　 ".contains(*ch) { bstart = *idx + ch.len_utf8(); break; }
                    if *idx == 0 { bstart = 0; }
                }
                if bstart < open {
                    if bstart > 0 { segs.push(RubySeg { base: rest[..bstart].to_string(), ruby: None }); }
                    segs.push(RubySeg { base: rest[bstart..open].to_string(), ruby: Some(rest[open + '《'.len_utf8()..close].to_string()) });
                    rest = &rest[close + '》'.len_utf8()..];
                    continue;
                }
            }
        }
        if !rest.is_empty() { segs.push(RubySeg { base: rest.to_string(), ruby: None }); }
        break;
    }
    segs
}

fn ruby_join(s: &str, f: &dyn Fn(&str, &str) -> String, keep_base_only: bool) -> String {
    let mut out = String::new();
    for seg in parse_ruby_segments(s) {
        match seg.ruby {
            Some(r) if !keep_base_only => out.push_str(&f(&seg.base, &r)),
            _ => out.push_str(&seg.base),
        }
    }
    out
}

fn link_parts(s: &str) -> Option<(String, String, usize, usize)> {
    // [text](url) -> (text, url, start, end)
    let start = s.find('[')?;
    let mid = s[start..].find("](")? + start;
    let end_rel = s[mid..].find(')')? + mid;
    Some((s[start + 1..mid].to_string(), s[mid + 2..end_rel].to_string(), start, end_rel + 1))
}

fn image_parts(s: &str) -> Option<(String, String, usize, usize)> {
    let start = s.find("![")?;
    let mid = s[start..].find("](")? + start;
    let end_rel = s[mid..].find(')')? + mid;
    Some((s[start + 2..mid].to_string(), s[mid + 2..end_rel].to_string(), start, end_rel + 1))
}

/// Pixiv用インライン変換（ルビ・太字・斜体・画像・リンク）。
pub fn to_pixiv_inline(s: &str) -> String {
    let mut t = ruby_join(s, &|b, r| format!("[[rb:{} > {}]]", b, r), false);
    // 画像
    while let Some((alt, url, a, b)) = image_parts(&t) {
        let id_part: String = url.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>().chars().rev().collect();
        let repl = if !id_part.is_empty() && url.chars().all(|c| c.is_ascii_digit() || c == '/') || !id_part.is_empty() && url.trim_matches(|c: char| c.is_ascii_digit() || c == '/').is_empty() {
            format!("[pixivimage:{}]", id_part)
        } else if !id_part.is_empty() && (url.starts_with("http") || url.starts_with('/')) {
            format!("[pixivimage:{}]", id_part)
        } else {
            format!("[pixivimage:{}]", if alt.is_empty() { url.clone() } else { alt }).replace("[pixivimage:", "[pixivimage:")
        };
        // 数値IDが取れない画像は変換せず終了（原文を残したまま次へ進めないと無限ループする）
        if id_part.is_empty() { break; }
        t = format!("{}{}{}", &t[..a], repl, &t[b..]);
    }
    while let Some((text, url, a, b)) = link_parts(&t) {
        let repl = if text.is_empty() || text == url { format!("[[jumpuri:{}]]", url) } else { format!("[[jumpuri:{}]]{}", url, text) };
        t = format!("{}{}{}", &t[..a], repl, &t[b..]);
    }
    // 太字 **x** -> [b:x]
    t = replace_between(&t, "**", "[b:", "]");
    t = replace_between(&t, "__", "[b:", "]");
    t = replace_between(&t, "*", "[i:", "]");
    t = replace_between(&t, "_", "[i:", "]");
    t
}

fn replace_between(s: &str, marker: &str, open: &str, close: &str) -> String {
    let mut out = s.to_string();
    loop {
        let Some(a) = out.find(marker) else { break };
        let Some(b_rel) = out[a + marker.len()..].find(marker) else { break };
        let b = a + marker.len() + b_rel;
        let inner = out[a + marker.len()..b].to_string();
        out = format!("{}{}{}{}{}", &out[..a], open, inner, close, &out[b + marker.len()..]);
    }
    out
}

pub fn to_writening(s: &str, keep_ruby: bool) -> String {
    let mut t = if keep_ruby {
        ruby_join(s, &|b, r| format!("{}《{}》", b, r), false)
    } else {
        ruby_join(s, &|b, _| b.to_string(), true)
    };
    while let Some((text, url, a, b)) = link_parts(&t) {
        let repl = if text == url { url.clone() } else { format!("{} ({})", text, url) };
        t = format!("{}{}{}", &t[..a], repl, &t[b..]);
    }
    t = replace_between(&t, "**", "[strong]", "[/strong]");
    t = replace_between(&t, "__", "[strong]", "[/strong]");
    t = replace_between(&t, "*", "", "");
    t = replace_between(&t, "_", "", "");
    t
}

pub fn to_aozora(s: &str) -> String {
    let mut t = ruby_join(s, &|b, r| format!("｜{}《{}》", b, r), false);
    while let Some((text, url, a, b)) = link_parts(&t) {
        let repl = if text == url { url.clone() } else { format!("{} ({})", text, url) };
        t = format!("{}{}{}", &t[..a], repl, &t[b..]);
    }
    while let Some((_alt, _url, a, b)) = image_parts(&t) {
        t = format!("{}{}{}", &t[..a], "", &t[b..]);
    }
    // 太字は傍点相当の太字注記、斜体は除去
    t = replace_between(&t, "**", "｜", "《太字》");
    t = replace_between(&t, "__", "｜", "《太字》");
    t = replace_between(&t, "*", "", "");
    t = replace_between(&t, "_", "", "");
    t
}

pub fn to_plain_text(s: &str) -> String {
    let mut t = ruby_join(s, &|b, _| b.to_string(), true);
    while let Some((text, _url, a, b)) = link_parts(&t) {
        t = format!("{}{}{}", &t[..a], text, &t[b..]);
    }
    while let Some((alt, _url, a, b)) = image_parts(&t) {
        let repl = alt.clone();
        t = format!("{}{}{}", &t[..a], repl, &t[b..]);
    }
    t.replace("**", "").replace("__", "").replace('*', "").replace('_', "")
}

fn chapter_title_and_body(content: &str, fallback: &str) -> (String, Vec<String>) {
    let mut title: Option<String> = None;
    let mut body = Vec::new();
    for line in content.lines() {
        let t = line.trim();
        if title.is_none() && t.starts_with('#') {
            let s = t.trim_start_matches('#').trim().to_string();
            if !s.is_empty() { title = Some(s); continue; }
        }
        body.push(line.to_string());
    }
    (title.unwrap_or_else(|| fallback.to_string()), body)
}

/// chapters: (file_name, content)
pub fn build_export_text(format: ExportFormat, include_header: bool, keep_ruby: bool, project_title: &str, author: &str, chapters: &[(String, String)]) -> String {
    let mut out: Vec<String> = Vec::new();
    if include_header && !project_title.is_empty() {
        match format {
            ExportFormat::Markdown => { out.push(format!("# {}", project_title)); if !author.is_empty() { out.push(format!("著者: {}", author)); } out.push(String::new()); }
            ExportFormat::Aozora => { out.push(format!("［＃大見出し］{}", project_title)); if !author.is_empty() { out.push(author.to_string()); } out.push(String::new()); }
            _ => { out.push(project_title.to_string()); if !author.is_empty() { out.push(author.to_string()); } out.push(String::new()); }
        }
    }
    for (idx, (file, content)) in chapters.iter().enumerate() {
        let fallback = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or(file.as_str());
        let (title, body_lines) = chapter_title_and_body(content, fallback);
        if idx > 0 {
            match format {
                ExportFormat::Pixiv => out.push("[newpage]".to_string()),
                ExportFormat::Markdown => out.push("---".to_string()),
                ExportFormat::Aozora => out.push("* * *".to_string()),
                _ => {}
            }
        }
        // 章タイトル行
        match format {
            ExportFormat::Pixiv => out.push(format!("[chapter:{}]", title)),
            ExportFormat::Writening => out.push(format!("[head]{}[/head]", title)),
            ExportFormat::Aozora => out.push(format!("［＃大見出し］{}", title)),
            ExportFormat::Markdown => out.push(format!("# {}", title)),
            ExportFormat::Plain => out.push(title.clone()),
            ExportFormat::Pdf | ExportFormat::Epub => out.push(format!("# {}", title)),
        }
        for line in body_lines {
            let trimmed = line.trim_start();
            if trimmed.starts_with("### ") {
                let h = trimmed[4..].trim();
                out.push(match format {
                    ExportFormat::Aozora => format!("［＃小見出し］{}", to_aozora(h)),
                    ExportFormat::Writening => format!("[head]{}[/head]", to_writening(h, keep_ruby)),
                    ExportFormat::Pixiv => to_pixiv_inline(h),
                    ExportFormat::Plain => to_plain_text(h),
                    _ => line.clone(),
                });
            } else if trimmed.starts_with("## ") {
                let h = trimmed[3..].trim();
                out.push(match format {
                    ExportFormat::Aozora => format!("［＃中見出し］{}", to_aozora(h)),
                    ExportFormat::Writening => format!("[head]{}[/head]", to_writening(h, keep_ruby)),
                    ExportFormat::Pixiv => to_pixiv_inline(h),
                    ExportFormat::Plain => to_plain_text(h),
                    _ => line.clone(),
                });
            } else if trimmed.starts_with("# ") {
                continue; // 章タイトルとして処理済み
            } else if trimmed == "---" || trimmed == "***" {
                out.push(match format { ExportFormat::Aozora => "* * *".to_string(), ExportFormat::Markdown => "---".to_string(), _ => String::new() });
            } else if let Some(rest) = trimmed.strip_prefix("> ") {
                out.push(match format {
                    ExportFormat::Writening => format!("[blockquote]{}[/blockquote]", to_writening(rest, keep_ruby)),
                    ExportFormat::Aozora => format!("　{}", to_aozora(rest)),
                    ExportFormat::Pixiv => to_pixiv_inline(rest),
                    ExportFormat::Plain => to_plain_text(rest),
                    _ => line.clone(),
                });
            } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                let rest = &trimmed[2..];
                out.push(match format {
                    ExportFormat::Aozora => format!("・{}", to_aozora(rest)),
                    ExportFormat::Writening => to_writening(rest, keep_ruby),
                    ExportFormat::Pixiv => to_pixiv_inline(rest),
                    ExportFormat::Plain => format!("・{}", to_plain_text(rest)),
                    _ => line.clone(),
                });
            } else {
                out.push(match format {
                    ExportFormat::Pixiv => to_pixiv_inline(trimmed),
                    ExportFormat::Writening => to_writening(trimmed, keep_ruby),
                    ExportFormat::Aozora => to_aozora(trimmed),
                    ExportFormat::Plain => to_plain_text(trimmed),
                    _ => line.clone(),
                });
            }
        }
        out.push(String::new());
    }
    out.join("\n")
}

pub fn escape_html_keep_ruby(s: &str) -> String {
    escape_html(s)
        .replace("&lt;ruby&gt;", "<ruby>")
        .replace("&lt;/ruby&gt;", "</ruby>")
        .replace("&lt;rt&gt;", "<rt>")
        .replace("&lt;/rt&gt;", "</rt>")
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn build_pdf_html(project_title: &str, author: &str, chapters: &[(String, String)]) -> String {
    let mut body = String::new();
    if !project_title.is_empty() {
        body.push_str(&format!("<h1>{}</h1>", escape_html(project_title)));
        if !author.is_empty() { body.push_str(&format!("<p class=\"author\">{}</p>", escape_html(author))); }
    }
    for (file, content) in chapters {
        let fallback = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or(file.as_str());
        let (title, lines) = chapter_title_and_body(content, fallback);
        body.push_str(&format!("<h2>{}</h2>", escape_html(&title)));
        for line in lines {
            let t = line.trim();
            if t.is_empty() { continue; }
            if let Some(h) = t.strip_prefix("### ") { body.push_str(&format!("<h4>{}</h4>", escape_html(h))); }
            else if let Some(h) = t.strip_prefix("## ") { body.push_str(&format!("<h3>{}</h3>", escape_html(h))); }
            else { body.push_str(&format!("<p>{}</p>", escape_html_keep_ruby(t))); }
        }
    }
    format!("<!doctype html><html lang=\"ja\"><head><meta charset=\"utf-8\"><style>@page{{margin:20mm}} body{{font-family:serif;line-height:1.9}} h1,h2{{text-align:center}} p{{text-indent:1em}} @media print{{body{{}}}}</style><title>{}</title></head><body>{}</body></html>", escape_html(project_title), body)
}

/// 縦書きプレビュー用: 1字ずつ改行し段落を空行で区切る（Slint代替実装）。
pub fn to_vertical_preview(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let t = line.trim_start_matches('#').trim();
        if t.is_empty() { out.push('\n'); continue; }
        for c in t.chars() { out.push(c); out.push('\n'); }
        out.push('\n');
    }
    out
}

// ---------- ideas ----------
pub fn filter_ideas<'a>(ideas: &'a [IdeaCard], category: &str, status: &str, tag: &str, keyword: &str) -> Vec<&'a IdeaCard> {
    ideas.iter().filter(|i| {
        (category.is_empty() || category == "すべて" || i.category == category)
        && (status.is_empty() || status == "すべて" || i.status == status)
        && (tag.is_empty() || i.tags.iter().any(|t| t == tag))
        && (keyword.is_empty() || i.text.contains(keyword))
    }).collect()
}

const PROMPT_TEMPLATES: [&str; 6] = [
    "もし{topic}が秘密の力を持っていたら？",
    "もし{topic}と主人公が入れ替わったら？",
    "もし{topic}が100年後の世界にタイムトラベルしたら？",
    "もし{topic}が誰にも言えない約束を守らなければならなくなったら？",
    "もし{topic}の世界に突然、知らないルールが現れたら？",
    "もし{topic}が最後の鍵を握っていたら？",
];
const PROMPT_TOPICS: [&str; 8] = ["魔法学園の生徒", "古い時計塔", "雨の日の駅前", "兄妹", "海辺の小さな喫茶店", "記憶を売る店", "星降る夜の天文台", "最後の図書館員"];

/// 決定的な簡易乱数（seed駆動）でプロンプトを1つ作る。
pub fn random_prompt(seed: u64) -> String {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = move || { s = s.wrapping_mul(2862933555777941757).wrapping_add(3037000493); (s >> 33) as usize };
    let t = PROMPT_TEMPLATES[next() % PROMPT_TEMPLATES.len()];
    let topic = PROMPT_TOPICS[next() % PROMPT_TOPICS.len()];
    t.replace("{topic}", topic)
}

pub fn promote_title(text: &str) -> String {
    let first = text.lines().next().unwrap_or("").trim();
    first.chars().take(20).collect()
}

pub fn promote_content(text: &str) -> String {
    let title = promote_title(text);
    if title.is_empty() { format!("# 無題\n\n{}", text) } else { format!("# {}\n\n{}", title, text) }
}

// ---------- reverse generation (plot) ----------
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterCandidate {
    pub name: String,
    pub count: usize,
    pub chapters: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForeshadowCandidate {
    pub text: String,
    pub chapter_file: String,
    pub kind: String, // 疑問文 / 繰り返し語
}

fn is_katakana(c: char) -> bool { ('\u{30a1}'..='\u{30fa}').contains(&c) || c == 'ー' }
fn is_kanji(c: char) -> bool { ('\u{4e00}'..='\u{9fff}').contains(&c) }

const STOP_WORDS: [&str; 12] = ["これ", "それ", "あれ", "どれ", "私", "僕", "俺", "彼", "彼女", "自分", "誰", "何"];

fn push_candidate(map: &mut HashMap<String, CharacterCandidate>, name: &str, reason: &str, chapter: &str) {
    let name = name.trim().trim_matches(|c: char| "「」『』、。,.!?！？()（） ".contains(c));
    if name.chars().count() < 2 || name.chars().count() > 12 || STOP_WORDS.contains(&name) { return; }
    if name.chars().any(|c| !is_kanji(c) && !is_katakana(c) && !('\u{3041}'..='\u{30ff}').contains(&c)) { return; }
    let e = map.entry(name.to_string()).or_insert_with(|| CharacterCandidate { name: name.to_string(), count: 0, chapters: Vec::new(), reason: reason.to_string() });
    e.count += 1;
    if !e.chapters.contains(&chapter.to_string()) { e.chapters.push(chapter.to_string()); }
}

pub fn generate_character_candidates(chapters: &[(String, String)]) -> Vec<CharacterCandidate> {
    let mut map: HashMap<String, CharacterCandidate> = HashMap::new();
    for (file, content) in chapters {
        // カタカナ語の頻出
        let mut run = String::new();
        let flush = |run: &mut String, map: &mut HashMap<String, CharacterCandidate>, file: &str| {
            if run.chars().count() >= 2 { push_candidate(map, &run.clone(), "カタカナ語の頻出", file); }
            run.clear();
        };
        for c in content.chars() {
            if is_katakana(c) { run.push(c); } else { flush(&mut run, &mut map, file); }
        }
        flush(&mut run, &mut map, file);
        // Xは / Xが + 動詞相当のパターン、会話言及 「」の前後
        for line in content.lines() {
            let chars: Vec<char> = line.chars().collect();
            for i in 0..chars.len() {
                if chars[i] == 'は' || chars[i] == 'が' {
                    if i >= 2 {
                        // 直前の語（句読点・引用符・空白まで）を候補に
                        let mut s = i;
                        while s > 0 && !"、。,.!?！？「」『』 \n\t".contains(chars[s - 1]) { s -= 1; }
                        let cand: String = chars[s..i].iter().collect();
                        // 動詞っぽいひらがな連続だけの語を除外気味に: 3字以上は保持
                        if cand.chars().count() >= 2 { push_candidate(&mut map, &cand, "主語パターン", file); }
                    }
                }
                if chars[i] == '」' {
                    // 会話の後の「とXは」
                    if i + 1 < chars.len() && chars[i + 1] == 'と' {
                        let mut e = i + 2;
                        let mut s = e;
                        while s < chars.len() && !"、。,.!?！？\n ".contains(chars[s]) { s += 1; }
                        let cand: String = chars[e..s].iter().collect();
                        let cand = cand.trim_end_matches(|c: char| "はがにをとへで".contains(c));
                        if cand.chars().count() >= 2 { push_candidate(&mut map, cand, "会話言及パターン", file); }
                        e = s; let _ = e;
                    }
                }
            }
        }
    }
    let mut out: Vec<CharacterCandidate> = map.into_values().filter(|c| c.count >= 2).collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    out.truncate(30);
    out
}

pub fn generate_scenes_for_unregistered(chapters: &[(String, String)], existing: &[Scene]) -> Vec<Scene> {
    let mut out = Vec::new();
    for (file, content) in chapters {
        if existing.iter().any(|s| &s.chapter_file == file) { continue; }
        let lines: Vec<&str> = content.lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        let summary_src = lines.iter().take(2).cloned().collect::<Vec<_>>().join(" ");
        let summary: String = summary_src.chars().take(140).collect();
        let title = extract_heading_title(content).unwrap_or_else(|| {
            Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or(file.as_str()).to_string()
        });
        out.push(Scene { id: new_id("scene-"), title, chapter_file: file.clone(), summary, place: String::new(), story_time: String::new(), characters: Vec::new() });
    }
    out
}

pub fn generate_foreshadow_candidates(chapters: &[(String, String)]) -> Vec<ForeshadowCandidate> {
    let mut out = Vec::new();
    // 疑問文
    for (file, content) in chapters {
        for piece in content.split(|c: char| c == '。' || c == '\n') {
            let t = piece.trim();
            if t.ends_with('？') || t.ends_with('?') {
                if out.len() < 8 { out.push(ForeshadowCandidate { text: t.to_string(), chapter_file: file.clone(), kind: "疑問文".into() }); }
            }
        }
        if out.len() >= 8 { break; }
    }
    // 繰り返し現れる漢字語 (2字以上, 3回以上)
    let mut counts: HashMap<String, (usize, String)> = HashMap::new();
    for (file, content) in chapters {
        let mut run = String::new();
        let flush = |run: &mut String, counts: &mut HashMap<String, (usize, String)>, file: &str| {
            // 2字の部分語も数えるため全サブストリングは重い: run全体のみ頻出判定
            if run.chars().count() >= 2 {
                let e = counts.entry(run.clone()).or_insert((0, file.to_string()));
                e.0 += 1;
            }
            run.clear();
        };
        for c in content.chars() {
            if is_kanji(c) { run.push(c); } else { flush(&mut run, &mut counts, file); }
        }
        flush(&mut run, &mut counts, file);
    }
    let mut freq: Vec<(String, usize, String)> = counts.into_iter().filter(|(_, (n, _))| *n >= 3).map(|(w, (n, f))| (w, n, f)).collect();
    freq.sort_by(|a, b| b.1.cmp(&a.1));
    for (w, _n, f) in freq.into_iter().take(8) {
        if !out.iter().any(|c| c.text == w) {
            out.push(ForeshadowCandidate { text: w, chapter_file: f, kind: "繰り返し語".into() });
        }
    }
    out.truncate(16);
    out
}

pub fn template_scenes(name: &str) -> Vec<Scene> {
    let defs: Vec<(&str, &str)> = match name {
        "三幕構成" => vec![("第1幕: 日常と発端", "主人公の日常と物語の発端"), ("第1幕: 事件", "転機となる事件の発生"), ("第2幕: 試練", "困難と葛藤の連続"), ("第2幕: 中盤の転換", "状況を変える-climaxへの転換点"), ("第3幕: クライマックス", "最大の対決・山場"), ("第3幕: 結末", "解決と新しい日常")],
        "起承転結" => vec![("起", "事態の導入"), ("承", "展開・深掘り"), ("転", "意外な転換"), ("結", "結末・回収")],
        "英雄の旅" => vec![("日常世界", "主人公の日常"), ("冒険への誘い", "変化のきっかけ"), ("拒絶", "ためらい"), ("メンターとの出会い", "助言者の登場"), ("試練", "困難な課題"), ("最大の試練", "深淵での対決"), ("報酬", "得たもの"), ("帰還", "元の世界への帰還と変化")],
        _ => vec![],
    };
    defs.into_iter().map(|(t, s)| Scene { id: new_id("scene-"), title: t.into(), chapter_file: String::new(), summary: s.into(), place: String::new(), story_time: String::new(), characters: Vec::new() }).collect()
}

pub const EXPORT_FORMAT_NAMES: [&str; 7] = ["Pixiv", "Writening", "青空文庫", "EPUB", "PDF（HTML）", "Markdown", "プレーンテキスト"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_chars_excludes_whitespace() {
        assert_eq!(count_chars("あ い\nう　え"), 4);
        assert_eq!(count_chars(""), 0);
    }

    #[test]
    fn scale_levels_bounds() {
        assert_eq!(scale_at(0), 0.5);
        assert_eq!(scale_at(999), 2.0);
        assert_eq!(scale_level_down(0), 0);
        assert_eq!(scale_level_up(10), 10);
        assert_eq!(scale_percent(5), 100);
    }

    #[test]
    fn window_preset_lookup_and_custom() {
        assert_eq!(window_preset("普通"), Some((1100.0, 800.0)));
        assert_eq!(preset_name_for_size(800.0, 600.0), "小さめ");
        assert_eq!(preset_name_for_size(1234.0, 700.0), "カスタム");
    }

    #[test]
    fn display_preset_is_scale_not_window_size() {
        assert_eq!(display_preset("小さめ"), Some(4));
        assert_eq!(display_preset("普通"), Some(5));
        assert_eq!(display_preset("大きめ"), Some(6));
        assert_eq!(scale_percent(display_preset("小さめ").unwrap()), 90);
        assert_eq!(scale_percent(display_preset("普通").unwrap()), 100);
        assert_eq!(scale_percent(display_preset("大きめ").unwrap()), 110);
        assert_eq!(preset_name_for_scale(6), "大きめ");
        assert_eq!(preset_name_for_scale(7), "カスタム");
        assert_eq!(theme_name(0), "和紙");
        assert_eq!(theme_name(4), "桜");
        assert_eq!(theme_name(99), "桜");
    }

    #[test]
    fn position_overlap_requires_titlebar_grab() {
        let mons = vec![(0.0, 0.0, 1920.0, 1080.0)];
        assert!(position_overlaps(100.0, 10.0, 1100.0, 800.0, &mons));
        assert!(!position_overlaps(1900.0, 10.0, 1100.0, 800.0, &mons)); // 幅20pxしか重ならない
        assert!(!position_overlaps(100.0, 2000.0, 1100.0, 800.0, &mons));
    }

    #[test]
    fn settings_roundtrip_and_defaults() {
        let dir = std::env::temp_dir().join(format!("nw-test-{}", now_millis()));
        let p = dir.join("settings.json");
        let mut s = AppSettings::default();
        s.dark = Some(false);
        s.scale_level = 7;
        s.plot_enabled = true;
        save_settings_at(&p, &s).unwrap();
        let back = load_settings_at(&p);
        assert_eq!(back, s);
        assert_eq!(load_settings_at(&dir.join("missing.json")), AppSettings::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ruby_apply_selection_and_word() {
        let out = apply_ruby("私は魔法使いです", 3, 6, 3, "まほう");
        assert_eq!(out, "私は魔<ruby>法使い<rt>まほう</rt></ruby>です");
        let out2 = apply_ruby("猫、鳴く", 0, 0, 1, "ねこ");
        assert_eq!(out2, "<ruby>猫<rt>ねこ</rt></ruby>、鳴く");
        assert_eq!(apply_ruby("x", 0, 1, 0, ""), "x");
    }

    #[test]
    fn heading_line_conversion() {
        assert_eq!(set_line_heading("本文\n次", 0, 2), "## 本文\n次");
        assert_eq!(set_line_heading("## 見出し", 0, 0), "見出し");
        assert_eq!(set_line_heading("# A", 0, 3), "### A");
    }

    #[test]
    fn search_literal_case_insensitive_limit() {
        let chapters = vec![("001_a.md".into(), "A".into(), "Hello 世界\nhello 再び".into())];
        let hits = search_chapters(&chapters, "HELLO");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].line, 1);
        let many = vec![("f.md".into(), "T".into(), "x".repeat(5000))];
        assert_eq!(search_chapters(&many, "x").len(), 200);
        assert!(search_chapters(&chapters, "").is_empty());
    }

    #[test]
    fn export_pixiv() {
        let chapters = vec![("001.md".into(), "# 第一章\n<ruby>魔法<rt>まほう</rt></ruby> **太字**".into())];
        let t = build_export_text(ExportFormat::Pixiv, false, false, "題", "", &chapters);
        assert!(t.contains("[chapter:第一章]"), "{t}");
        assert!(t.contains("[[rb:魔法 > まほう]]"), "{t}");
        assert!(t.contains("[b:太字]"), "{t}");
    }

    #[test]
    fn export_writening_and_aozora_and_plain() {
        let chapters = vec![("001.md".into(), "# 章\n> 引用 <ruby>猫<rt>ねこ</rt></ruby>".into())];
        let w = build_export_text(ExportFormat::Writening, false, true, "題", "", &chapters);
        assert!(w.contains("[blockquote]"), "{w}");
        assert!(w.contains("猫《ねこ》"), "{w}");
        let a = build_export_text(ExportFormat::Aozora, false, false, "題", "", &chapters);
        assert!(a.contains("｜猫《ねこ》"), "{a}");
        assert!(a.contains("［＃大見出し］章"), "{a}");
        let p = build_export_text(ExportFormat::Plain, false, false, "題", "", &chapters);
        assert!(p.contains("猫"), "{p}");
        assert!(!p.contains("ねこ"), "{p}");
        let m = build_export_text(ExportFormat::Markdown, true, false, "題材", "著者", &chapters);
        assert!(m.contains("# 題材"), "{m}");
    }

    #[test]
    fn reverse_generation_candidates() {
        let chapters = vec![("001.md".to_string(), "リナは魔法を使う。リナは笑った。魔女が来た。魔女は話す。リナが言った「行く」？".to_string())];
        let cands = generate_character_candidates(&chapters);
        assert!(cands.iter().any(|c| c.name == "リナ"), "{cands:?}");
        let scenes = generate_scenes_for_unregistered(&chapters, &[]);
        assert_eq!(scenes.len(), 1);
        assert!(scenes[0].summary.contains("リナ"));
        let fore = generate_foreshadow_candidates(&chapters);
        assert!(fore.iter().any(|f| f.kind == "疑問文"), "{fore:?}");
        assert_eq!(template_scenes("起承転結").len(), 4);
        assert_eq!(template_scenes("三幕構成").len(), 6);
        assert_eq!(template_scenes("英雄の旅").len(), 8);
    }

    #[test]
    fn ideas_filter_prompt_promote() {
        let ideas = vec![
            IdeaCard { id: "1".into(), text: "鍵の話".into(), category: "プロット".into(), tags: vec!["伏線".into()], status: "未処理".into(), created_at: String::new() },
            IdeaCard { id: "2".into(), text: "セリフ案".into(), category: "セリフ".into(), tags: vec![], status: "執筆中".into(), created_at: String::new() },
        ];
        assert_eq!(filter_ideas(&ideas, "プロット", "", "", "").len(), 1);
        assert_eq!(filter_ideas(&ideas, "", "", "伏線", "").len(), 1);
        assert_eq!(filter_ideas(&ideas, "", "", "", "セリフ").len(), 1);
        let p1 = random_prompt(42); let p2 = random_prompt(42);
        assert_eq!(p1, p2);
        assert!(p1.contains("もし") && p1.contains("？"), "{p1}");
        assert_eq!(promote_title("あいうえおかきくけこさしすせそたちつてと"), "あいうえおかきくけこさしすせそたちつてと");
        assert_eq!(promote_title("あいうえおかきくけこさしすせそたちつてとx"), "あいうえおかきくけこさしすせそたちつてと");
        assert!(promote_content("題\n本文").starts_with("# 題"));
    }

    #[test]
    fn timestamps_and_vertical() {
        // 2000-01-01 00:00:00 UTC = 946684800
        assert_eq!(format_timestamp(946684800), "2000-01-01 00:00:00");
        assert_eq!(days_to_ymd(0), (1970, 1, 1));
        let v = to_vertical_preview("# 題\nあい");
        assert!(v.contains("あ\nい"), "{v}");
        assert_eq!(extract_heading_title("\n\n# 章題\nx").as_deref(), Some("章題"));
    }
}