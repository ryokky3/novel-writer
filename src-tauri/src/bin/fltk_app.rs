//! Novel Writer の FLTK 版（第1段階）。
//!
//! - プロジェクトフォルダを開いて章一覧を表示・編集・保存する
//! - 単一の .md ファイルを開いて編集・保存する
//! - 編集量（空白類を除く文字数）と未保存状態を表示する
//!
//! 共通ストレージは Tauri 版と同じ `novel_writer_lib::storage` を使う。

use fltk::{
    app, browser, button, dialog, enums::{CallbackTrigger, Event, Font, Shortcut}, frame,
    group, menu, prelude::*, text, window,
};
use novel_writer_lib::storage;
use std::{
    env,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

static STATE_MUTEX: OnceLock<Mutex<State>> = OnceLock::new();

/// STATE.with(...) のための薄いラッパー。FLTK 標準の GlobalState は
/// クロージャに 'static を要求するため、参照を捕捉する呼び出しが
/// コンパイルできない。ここでは FnOnce をその場で実行するだけなので
/// 借用を捕捉しても問題ない。
struct StateHandle;

impl StateHandle {
    fn with<V, F: FnOnce(&mut State) -> V>(&self, f: F) -> V {
        let mutex = STATE_MUTEX.get().expect("STATE が初期化されていません");
        let mut guard = mutex.lock().unwrap();
        f(&mut guard)
    }
}

static STATE: StateHandle = StateHandle;

#[derive(Clone, Debug)]
enum Target {
    Project(String),
    Single(PathBuf),
}

struct State {
    buf: text::TextBuffer,
    saved_text: String,
    project_dir: Option<PathBuf>,
    project_title: Option<String>,
    chapters: Vec<novel_writer_lib::models::ChapterMeta>,
    target: Option<Target>,
}

impl State {
    fn new(buf: text::TextBuffer) -> Self {
        State {
            buf,
            saved_text: String::new(),
            project_dir: None,
            project_title: None,
            chapters: Vec::new(),
            target: None,
        }
    }
}

fn is_dirty() -> bool {
    STATE.with(|s| s.buf.text() != s.saved_text)
}

fn confirm_discard() -> bool {
    if !is_dirty() {
        return true;
    }
    dialog::choice2_default(
        "保存されていない変更があります。破棄してもよいですか？",
        "&はい",
        "&キャンセル",
        "",
    ) == Some(0)
}

fn alert_error(prefix: &str, e: &str) {
    dialog::alert_default(&format!("{prefix}: {e}"));
}

/// ステータスバーとウィンドウタイトルを現在の状態に合わせる。
fn refresh_status() {
    let (text, saved_text, target, project_dir, project_title) = STATE.with(|s| {
        (
            s.buf.text(),
            s.saved_text.clone(),
            s.target.clone(),
            s.project_dir.clone(),
            s.project_title.clone(),
        )
    });
    let dirty = text != saved_text;
    let count = storage::count_chars(&text);

    let status = match &target {
        Some(Target::Project(file_name)) => {
            format!(
                "{}文字{}  {}",
                count,
                if dirty { "（未保存）" } else { "（保存済み）" },
                file_name
            )
        }
        Some(Target::Single(path)) => format!(
            "{}文字{}  {}",
            count,
            if dirty { "（未保存）" } else { "（保存済み）" },
            path.display()
        ),
        None => {
            if project_dir.is_some() {
                "プロジェクトを開きました。章を選択してください。".to_string()
            } else if text.is_empty() {
                "ファイルを開いてください。".to_string()
            } else {
                format!("{}文字（未保存）", count)
            }
        }
    };

    if let Some(mut status_widget) = app::widget_from_id::<frame::Frame>("status") {
        status_widget.set_label(&status);
    }

    let title = match &target {
        Some(Target::Project(file_name)) => match &project_title {
            Some(t) if !t.is_empty() => format!("{file_name} - {t}"),
            _ => format!("{file_name} - Novel Writer (FLTK)"),
        },
        Some(Target::Single(path)) => {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("untitled.md");
            format!("{name} - Novel Writer (FLTK)")
        }
        None => match &project_title {
            Some(t) if !t.is_empty() => format!("{t} - Novel Writer (FLTK)"),
            _ => "Novel Writer (FLTK)".to_string(),
        },
    };
    if let Some(mut win) = app::widget_from_id::<window::Window>("win") {
        win.set_label(&title);
    }
}

fn reload_chapter_list(select_file: Option<&str>) {
    let Some(dir) = STATE.with(|s| s.project_dir.clone()) else {
        if let Some(mut browser_widget) = app::widget_from_id::<browser::Browser>("browser") {
            browser_widget.clear();
        }
        return;
    };

    match storage::list_chapters(&dir) {
        Ok(list) => {
            STATE.with(|s| s.chapters = list.clone());
            if let Some(mut browser_widget) = app::widget_from_id::<browser::Browser>("browser") {
                browser_widget.clear();
                for meta in &list {
                    let label = if meta.title.trim().is_empty() {
                        format!("{}（{}字）", meta.file_name, meta.char_count)
                    } else {
                        format!("{}（{}字）", meta.title, meta.char_count)
                    };
                    browser_widget.add(&label);
                }
                if let Some(wanted) = select_file {
                    for (i, meta) in list.iter().enumerate() {
                        if meta.file_name == wanted {
                            browser_widget.select((i + 1) as i32);
                            break;
                        }
                    }
                }
            }
        }
        Err(e) => alert_error("章一覧の読み込みに失敗しました", &e.to_string()),
    }
}

fn load_project_chapter(file_name: &str) -> Result<(), String> {
    let dir = STATE
        .with(|s| s.project_dir.clone())
        .ok_or_else(|| "プロジェクトが開かれていません".to_string())?;
    let chapter = storage::read_chapter(&dir, file_name).map_err(|e| e.to_string())?;
    STATE.with(|s| {
        s.buf.set_text(&chapter.content);
        s.saved_text = chapter.content.clone();
        s.target = Some(Target::Project(chapter.meta.file_name.clone()));
    });
    refresh_status();
    Ok(())
}

fn open_project_at(dir: &Path) -> Result<(), String> {
    let meta = storage::read_project_meta(dir).map_err(|e| e.to_string())?;
    let chapters = storage::list_chapters(dir).map_err(|e| e.to_string())?;
    let first_file = chapters.first().map(|c| c.file_name.clone());

    STATE.with(|s| {
        s.project_dir = Some(dir.to_path_buf());
        s.project_title = Some(meta.title.clone());
        s.chapters = chapters.clone();
        s.target = None;
        s.buf.set_text("");
        s.saved_text = String::new();
    });

    reload_chapter_list(first_file.as_deref());
    if let Some(file_name) = first_file {
        load_project_chapter(&file_name)?;
    }
    refresh_status();
    Ok(())
}

fn apply_single_chapter(path: &Path, chapter: &novel_writer_lib::models::Chapter) {
    STATE.with(|s| {
        s.project_dir = None;
        s.project_title = None;
        s.chapters.clear();
        s.buf.set_text(&chapter.content);
        s.saved_text = chapter.content.clone();
        s.target = Some(Target::Single(path.to_path_buf()));
    });
    if let Some(mut browser_widget) = app::widget_from_id::<browser::Browser>("browser") {
        browser_widget.clear();
    }
    refresh_status();
}

fn open_single_at(path: &Path) -> Result<(), String> {
    let chapter = storage::open_single_file(path).map_err(|e| e.to_string())?;
    apply_single_chapter(path, &chapter);
    Ok(())
}

fn pick_directory() -> Option<PathBuf> {
    let mut chooser =
        dialog::NativeFileChooser::new(dialog::NativeFileChooserType::BrowseDir);
    chooser.set_title("プロジェクトフォルダを選択");
    match chooser.try_show() {
        Ok(dialog::NativeFileChooserAction::Success) => {
            let path = chooser.filename();
            if path.as_os_str().is_empty() {
                None
            } else {
                Some(path)
            }
        }
        Ok(dialog::NativeFileChooserAction::Cancelled) => None,
        Err(e) => {
            eprintln!("フォルダ選択ダイアログのエラー: {e}");
            None
        }
    }
}

fn pick_open_file() -> Option<PathBuf> {
    let mut chooser =
        dialog::NativeFileChooser::new(dialog::NativeFileChooserType::BrowseFile);
    chooser.set_title("Markdownファイルを開く");
    chooser.set_filter("*.md");
    match chooser.try_show() {
        Ok(dialog::NativeFileChooserAction::Success) => {
            let path = chooser.filename();
            if path.as_os_str().is_empty() {
                None
            } else {
                Some(path)
            }
        }
        Ok(dialog::NativeFileChooserAction::Cancelled) => None,
        Err(e) => {
            eprintln!("ファイル選択ダイアログのエラー: {e}");
            None
        }
    }
}

fn ensure_md_extension(path: PathBuf) -> PathBuf {
    let is_md = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("md"))
        .unwrap_or(false);
    if is_md {
        path
    } else {
        path.with_extension("md")
    }
}

fn pick_save_file(preset: &str) -> Option<PathBuf> {
    let mut chooser =
        dialog::NativeFileChooser::new(dialog::NativeFileChooserType::BrowseSaveFile);
    chooser.set_title("保存先を選択");
    chooser.set_option(dialog::NativeFileChooserOptions::SaveAsConfirm);
    chooser.set_preset_file(preset);
    match chooser.try_show() {
        Ok(dialog::NativeFileChooserAction::Success) => {
            let path = chooser.filename();
            if path.as_os_str().is_empty() {
                None
            } else {
                Some(ensure_md_extension(path))
            }
        }
        Ok(dialog::NativeFileChooserAction::Cancelled) => None,
        Err(e) => {
            eprintln!("保存ダイアログのエラー: {e}");
            None
        }
    }
}

fn open_project_flow() {
    if !confirm_discard() {
        return;
    }
    let Some(dir) = pick_directory() else {
        return;
    };
    if let Err(e) = open_project_at(&dir) {
        alert_error("プロジェクトを開けませんでした", &e);
    }
}

fn open_single_flow() {
    if !confirm_discard() {
        return;
    }
    let Some(path) = pick_open_file() else {
        return;
    };
    if let Err(e) = open_single_at(&path) {
        alert_error("ファイルを開けませんでした", &e);
    }
}

fn new_single_flow() {
    if !confirm_discard() {
        return;
    }
    let Some(path) = pick_save_file("untitled.md") else {
        return;
    };
    match storage::create_single_file_at(&path) {
        Ok(chapter) => apply_single_chapter(&path, &chapter),
        Err(e) => alert_error("新規ファイルを作成できませんでした", &e.to_string()),
    }
}

fn new_chapter_flow() {
    let Some(dir) = STATE.with(|s| s.project_dir.clone()) else {
        dialog::alert_default("先にプロジェクトを開いてください。");
        return;
    };
    if !confirm_discard() {
        return;
    }
    let Some(title) = dialog::input_default("新しい章のタイトル", "") else {
        return;
    };
    match storage::create_chapter_in_project(&dir, &title) {
        Ok(chapter) => {
            let file_name = chapter.meta.file_name.clone();
            reload_chapter_list(Some(&file_name));
            STATE.with(|s| {
                s.buf.set_text(&chapter.content);
                s.saved_text = chapter.content.clone();
                s.target = Some(Target::Project(chapter.meta.file_name.clone()));
            });
            refresh_status();
        }
        Err(e) => alert_error("章を作成できませんでした", &e.to_string()),
    }
}

fn save_flow() {
    let (target, text) = STATE.with(|s| (s.target.clone(), s.buf.text()));
    match target {
        Some(Target::Project(file_name)) => {
            let Some(dir) = STATE.with(|s| s.project_dir.clone()) else {
                alert_error("保存に失敗しました", "プロジェクトフォルダが不明です");
                return;
            };
            match storage::save_chapter_in_project(&dir, &file_name, &text) {
                Ok(_) => {
                    STATE.with(|s| s.saved_text = text.clone());
                    reload_chapter_list(Some(&file_name));
                    refresh_status();
                }
                Err(e) => alert_error("保存に失敗しました", &e.to_string()),
            }
        }
        Some(Target::Single(path)) => {
            match storage::save_single_file_content(&path, &text) {
                Ok(_) => {
                    STATE.with(|s| s.saved_text = text.clone());
                    refresh_status();
                }
                Err(e) => alert_error("保存に失敗しました", &e.to_string()),
            }
        }
        None => {
            if STATE.with(|s| s.project_dir.is_some()) {
                dialog::alert_default("保存する章を選択してください。");
                return;
            }
            let Some(path) = pick_save_file("untitled.md") else {
                return;
            };
            match storage::save_single_file_content(&path, &text) {
                Ok(_) => {
                    STATE.with(|s| {
                        s.saved_text = text.clone();
                        s.target = Some(Target::Single(path.clone()));
                    });
                    refresh_status();
                }
                Err(e) => alert_error("保存に失敗しました", &e.to_string()),
            }
        }
    }
}

fn quit_cb() {
    if confirm_discard() {
        app::quit();
    }
}

fn editor_cb(_editor: &mut text::TextEditor) {
    refresh_status();
}

fn browser_cb(browser_widget: &mut browser::Browser) {
    let value = browser_widget.value();
    if value <= 0 {
        return;
    }
    let chapters = STATE.with(|s| s.chapters.clone());
    let Some(meta) = chapters.get((value - 1) as usize).cloned() else {
        return;
    };

    let already_current = STATE.with(|s| {
        matches!(&s.target, Some(Target::Project(f)) if f == &meta.file_name)
    });
    if already_current && !is_dirty() {
        return;
    }

    if !confirm_discard() {
        // 選択を元に戻す
        let current_file = STATE.with(|s| match &s.target {
            Some(Target::Project(f)) => Some(f.clone()),
            _ => None,
        });
        if let Some(current) = current_file {
            for (i, m) in chapters.iter().enumerate() {
                if m.file_name == current {
                    browser_widget.select((i + 1) as i32);
                    break;
                }
            }
        }
        return;
    }

    if let Err(e) = load_project_chapter(&meta.file_name) {
        alert_error("章を開けませんでした", &e);
    }
}

fn new_chapter_button_cb(_btn: &mut button::Button) {
    new_chapter_flow();
}

fn save_button_cb(_btn: &mut button::Button) {
    save_flow();
}

fn win_cb(_win: &mut window::Window) {
    if app::event() == Event::Close {
        quit_cb();
    }
}

fn menu_cb(m: &mut impl MenuExt) {
    if let Ok(mpath) = m.item_pathname(None) {
        match mpath.as_str() {
            "&ファイル/プロジェクトを開く...\t" => open_project_flow(),
            "&ファイル/単一ファイルを開く...\t" => open_single_flow(),
            "&ファイル/新規単一ファイル...\t" => new_single_flow(),
            "&ファイル/新規章を作成...\t" => new_chapter_flow(),
            "&ファイル/保存\t" => save_flow(),
            "&ファイル/終了\t" => quit_cb(),
            "&編集/切り取り\t" => {
                if let Some(ed) = app::widget_from_id::<text::TextEditor>("ed") {
                    ed.cut();
                }
            }
            "&編集/コピー\t" => {
                if let Some(ed) = app::widget_from_id::<text::TextEditor>("ed") {
                    ed.copy();
                }
            }
            "&編集/貼り付け\t" => {
                if let Some(ed) = app::widget_from_id::<text::TextEditor>("ed") {
                    ed.paste();
                }
            }
            "&編集/元に戻す\t" => {
                if let Some(ed) = app::widget_from_id::<text::TextEditor>("ed") {
                    ed.undo();
                }
            }
            _ => {}
        }
    }
}

fn init_menu(m: &mut menu::SysMenuBar) {
    m.add(
        "&ファイル/プロジェクトを開く...\t",
        Shortcut::Ctrl | 'o',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&ファイル/単一ファイルを開く...\t",
        Shortcut::Ctrl | Shortcut::Shift | 'o',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&ファイル/新規単一ファイル...\t",
        Shortcut::Ctrl | 'n',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&ファイル/新規章を作成...\t",
        Shortcut::Ctrl | Shortcut::Shift | 'n',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&ファイル/保存\t",
        Shortcut::Ctrl | 's',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&ファイル/終了\t",
        Shortcut::Ctrl | 'q',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&編集/切り取り\t",
        Shortcut::Ctrl | 'x',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&編集/コピー\t",
        Shortcut::Ctrl | 'c',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&編集/貼り付け\t",
        Shortcut::Ctrl | 'v',
        menu::MenuFlag::Normal,
        menu_cb,
    );
    m.add(
        "&編集/元に戻す\t",
        Shortcut::Ctrl | 'z',
        menu::MenuFlag::Normal,
        menu_cb,
    );
}

fn load_initial_path() {
    let Some(arg) = env::args_os().nth(1) else {
        return;
    };
    let path = PathBuf::from(arg);
    if path.is_dir() {
        if let Err(e) = open_project_at(&path) {
            eprintln!("プロジェクトを開けませんでした: {e}");
        }
    } else if path.is_file() {
        if let Err(e) = open_single_at(&path) {
            eprintln!("ファイルを開けませんでした: {e}");
        }
    }
}

fn main() {
    let a = app::App::default().with_scheme(app::Scheme::Gtk);
    app::get_system_colors();

    let mut buf = text::TextBuffer::default();
    buf.set_tab_distance(4);
    let state = State::new(buf.clone());
    let _ = STATE_MUTEX.set(Mutex::new(state));

    let mut win = window::Window::default()
        .with_id("win")
        .with_size(1100, 720)
        .with_label("Novel Writer (FLTK)");

    let mut col = group::Flex::default_fill().column();
    col.set_pad(0);

    let mut menu_bar = menu::SysMenuBar::default();
    init_menu(&mut menu_bar);
    col.fixed(&menu_bar, 30);

    let mut row = group::Flex::default().row();
    {
        let mut left = group::Flex::default().column();
        let _heading = frame::Frame::default().with_label("章一覧");

        let mut browser_widget = browser::Browser::default().with_id("browser");
        browser_widget.set_text_size(14);
        browser_widget.set_trigger(CallbackTrigger::Changed);
        browser_widget.set_callback(browser_cb);

        let mut buttons = group::Flex::default().row();
        let mut new_chapter_btn = button::Button::default().with_label("新規章");
        new_chapter_btn.set_callback(new_chapter_button_cb);
        let mut save_btn = button::Button::default().with_label("保存");
        save_btn.set_callback(save_button_cb);
        buttons.fixed(&new_chapter_btn, 140);
        buttons.fixed(&save_btn, 120);
        buttons.end();

        left.fixed(&_heading, 24);
        left.fixed(&buttons, 34);
        left.end();
        row.fixed(&left, 280);
    }
    {
        let mut right = group::Flex::default().column();
        let mut ed = text::TextEditor::default().with_id("ed");
        ed.set_buffer(buf);
        ed.set_text_font(Font::Courier);
        ed.set_text_size(16);
        ed.set_linenumber_width(40);
        ed.set_trigger(CallbackTrigger::Changed);
        ed.set_callback(editor_cb);

        let mut status = frame::Frame::default().with_id("status");
        status.set_label("ファイルを開いてください。");
        right.fixed(&status, 28);
        right.end();
    }
    row.end();

    win.resizable(&col);
    col.end();
    win.end();
    win.size_range(800, 480, 0, 0);
    win.set_callback(win_cb);

    load_initial_path();
    win.show();
    refresh_status();
    a.run().unwrap();
}
