#![windows_subsystem = "windows"]
// Novel Writer (Slint edition)
// UI definitions live in the slint! block below; Rust glue is in this file's main().

slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, TextEdit, ScrollView, ComboBox, CheckBox } from "std-widgets.slint";

    export struct ChapterRow { file: string, title: string }
    export struct SearchRow { file: string, title: string, line: int, excerpt: string, matched: string, offset: int, end-offset: int }
    export struct HistoryRow { id: string, file: string, created: string }
    export struct ProfileRow { name: string, format: string }
    export struct CharRow { id: string, name: string, role: string, desc: string, tags: string, chapters: string }
    export struct SceneRow { id: string, title: string, chapter: string, summary: string, place: string, time: string, chars: string }
    export struct RelRow { id: string, from: string, to: string, label: string }
    export struct ForeshadowRow { id: string, title: string, status: string, desc: string, planted: string, resolved: string, tags: string }
    export struct GraphNode { name: string, x: float, y: float }
    export struct GraphEdge { x1: float, y1: float, x2: float, y2: float }
    export struct IdeaRow { id: string, text: string, category: string, tags: string, status: string }
    export struct CandidateRow { name: string, count: int, reason: string, chapters: string }
    export struct ForeshadowCandRow { text: string, chapter: string, kind: string }
    export struct SyncRow { rel: string, msg: string, conflict: bool }

// Palette reference: theme order = Washi, Sumi, Navy, Forest, Sakura; roles = canvas / paper / ink / muted / border / accent.
// Light — Washi #f1efe9/#ffffff/#292524/#78716c/#e7e5e4/#b23b2e; Sumi #eeeeee/#ffffff/#171717/#737373/#e5e5e5/#171717; Navy #e6ebf2/#ffffff/#1e2a3a/#5b6b82/#d5dce8/#2b4c9b; Forest #e8eee3/#ffffff/#22301f/#5f7263/#d8e2d2/#3f6b3a; Sakura #f9ebe8/#ffffff/#3d2521/#96706a/#f0d9d4/#c24b5f.
// Dark — Washi #171412/#292524/#e7e5e4/#a8a29e/#44403c/#b23b2e; Sumi #171717/#262626/#e5e5e5/#a3a3a3/#404040/#e5e5e5; Navy #141d31/#1f2a44/#dbe4f3/#93a5c4/#334158/#7d9bdb; Forest #182219/#26352a/#dce8dc/#9db8a4/#3d5244/#8fc07f; Sakura #241a1b/#3a2628/#f3e0dc/#c4a09a/#573b3d/#e88ca0.
    component FlatButton inherits Rectangle {
        in property <string> text;
        in property <bool> primary;
        in property <bool> danger;
        in property <bool> toggled;
        in property <bool> enabled: true;
        in property <bool> dark-mode: false;
        in property <int> theme: 0;
        property <brush> primary-bg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #7d9bdb : theme == 3 ? #8fc07f : theme == 4 ? #e88ca0 : #b23b2e) : (theme == 1 ? #171717 : theme == 2 ? #2b4c9b : theme == 3 ? #3f6b3a : theme == 4 ? #c24b5f : #b23b2e);
        property <brush> primary-hover-bg: dark-mode ? (theme == 1 ? #d4d4d4 : theme == 2 ? #93b1f0 : theme == 3 ? #a5d194 : theme == 4 ? #f0a3b5 : #d2685c) : (theme == 1 ? #404040 : theme == 2 ? #3a5fb0 : theme == 3 ? #4d7d47 : theme == 4 ? #d15a70 : #9e3328);
        property <brush> primary-fg: dark-mode ? (theme == 1 ? #171717 : theme == 2 ? #141d31 : theme == 3 ? #182219 : theme == 4 ? #241a1b : #ffffff) : #ffffff;
        property <brush> toggled-bg: dark-mode ? (theme == 1 ? #333333 : theme == 2 ? #31435f : theme == 3 ? #33473a : theme == 4 ? #4d3238 : #44403c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #dbe6f7 : theme == 3 ? #ddebd6 : theme == 4 ? #f7dde0 : #e7e5df);
        property <brush> hover-bg: dark-mode ? (theme == 1 ? #2d2d2d : theme == 2 ? #27374f : theme == 3 ? #2c3d31 : theme == 4 ? #423038 : #33302c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #e2e8f3 : theme == 3 ? #e3eddc : theme == 4 ? #f9e8e6 : #efebe4);
        property <brush> main-fg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #dbe4f3 : theme == 3 ? #dce8dc : theme == 4 ? #f3e0dc : #e7e5e4) : (theme == 1 ? #171717 : theme == 2 ? #1e2a3a : theme == 3 ? #22301f : theme == 4 ? #3d2521 : #292524);
        property <brush> sub-fg: dark-mode ? (theme == 1 ? #a3a3a3 : theme == 2 ? #93a5c4 : theme == 3 ? #9db8a4 : theme == 4 ? #c4a09a : #a8a29e) : (theme == 1 ? #737373 : theme == 2 ? #5b6b82 : theme == 3 ? #5f7263 : theme == 4 ? #96706a : #78716c);
        property <brush> border-line: dark-mode ? (theme == 1 ? #404040 : theme == 2 ? #334158 : theme == 3 ? #3d5244 : theme == 4 ? #573b3d : #44403c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #d5dce8 : theme == 3 ? #d8e2d2 : theme == 4 ? #f0d9d4 : #e7e5e4);
        callback clicked;
        accessible-role: AccessibleRole.button;
        accessible-label: root.text;
        height: 34px;
        width: max(64px, label.preferred-width + 24px);
        border-radius: 6px;
        border-width: 1px;
        border-color: !enabled ? root.border-line : (primary ? root.primary-bg : (danger ? (dark-mode ? #7a3a32 : #eed9d2) : transparent));
        background: !enabled ? transparent : (primary ? root.primary-bg : (toggled ? root.toggled-bg : transparent));
        animate background { duration: 120ms; }
        opacity: enabled ? 1.0 : 0.7;
        ta := TouchArea { clicked => { if (enabled) { root.clicked(); } }
            mouse-cursor: enabled ? pointer : default;
        }
        HorizontalLayout {
            padding-left: 12px; padding-right: 12px;
            alignment: center;
            label := Text {
                text: root.text;
                color: root.primary && enabled ? root.primary-fg : root.danger ? (dark-mode ? #f0a49c : #b3402a) : !enabled ? root.sub-fg : root.main-fg;
                font-size: 13px;
                font-weight: root.primary || root.toggled ? 600 : 500;
                vertical-alignment: center;
            }
        }
        states [
            hover when ta.has-hover && enabled: { background: root.primary ? root.primary-hover-bg : root.toggled ? root.toggled-bg : root.danger ? (dark-mode ? #3a2a28 : #fbeae6) : root.hover-bg; }
            pressed when ta.pressed && enabled: { background: root.primary ? root.primary-hover-bg : root.toggled-bg; }
        ]
    }

    component MenuRow inherits Rectangle {
        in property <string> text;
        in property <bool> checked: false;
        in property <bool> danger: false;
        in property <bool> dark-mode: false;
        in property <int> theme: 0;
        property <brush> hover-bg: dark-mode ? (theme == 1 ? #2d2d2d : theme == 2 ? #27374f : theme == 3 ? #2c3d31 : theme == 4 ? #423038 : #33302c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #e2e8f3 : theme == 3 ? #e3eddc : theme == 4 ? #f9e8e6 : #efebe4);
        property <brush> check-fg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #7d9bdb : theme == 3 ? #8fc07f : theme == 4 ? #e88ca0 : #b23b2e) : (theme == 1 ? #171717 : theme == 2 ? #2b4c9b : theme == 3 ? #3f6b3a : theme == 4 ? #c24b5f : #b23b2e);
        property <brush> main-fg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #dbe4f3 : theme == 3 ? #dce8dc : theme == 4 ? #f3e0dc : #e7e5e4) : (theme == 1 ? #171717 : theme == 2 ? #1e2a3a : theme == 3 ? #22301f : theme == 4 ? #3d2521 : #292524);
        callback clicked;
        height: 32px;
        border-radius: 6px;
        background: ta.has-hover ? root.hover-bg : transparent;
        animate background { duration: 120ms; }
        ta := TouchArea { clicked => { root.clicked(); } mouse-cursor: pointer; }
        HorizontalLayout {
            padding-left: 10px; padding-right: 10px; spacing: 8px;
            Text { text: checked ? "✓" : " "; width: 16px; color: root.check-fg; vertical-alignment: center; font-size: 13px; font-weight: 600; }
            Text { text: root.text; color: root.danger ? (dark-mode ? #f0a49c : #b3402a) : root.main-fg; vertical-alignment: center; font-size: 13px; }
        }
    }

    component FieldLabel inherits Text {
        in property <string> label;
        in property <bool> dark-mode: false;
        in property <int> theme: 0;
        text: label;
        color: dark-mode ? (theme == 1 ? #a3a3a3 : theme == 2 ? #93a5c4 : theme == 3 ? #9db8a4 : theme == 4 ? #c4a09a : #a8a29e) : (theme == 1 ? #737373 : theme == 2 ? #5b6b82 : theme == 3 ? #5f7263 : theme == 4 ? #96706a : #78716c);
        font-size: 12px;
        font-weight: 600;
        width: 76px;
        vertical-alignment: center;
    }

    component PopupPanel inherits Rectangle {
        in property <string> title;
        in property <bool> dark-mode: false;
        in property <int> theme: 0;
        property <brush> bg: dark-mode ? (theme == 1 ? #262626 : theme == 2 ? #1f2a44 : theme == 3 ? #26352a : theme == 4 ? #3a2628 : #292524) : (theme == 1 ? #f5f5f5 : theme == 2 ? #eef1f6 : theme == 3 ? #f2f5ef : theme == 4 ? #fdf3f2 : #f7f6f3);
        property <brush> bd: dark-mode ? (theme == 1 ? #404040 : theme == 2 ? #334158 : theme == 3 ? #3d5244 : theme == 4 ? #573b3d : #44403c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #d5dce8 : theme == 3 ? #d8e2d2 : theme == 4 ? #f0d9d4 : #e7e5e4);
        property <brush> title-fg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #dbe4f3 : theme == 3 ? #dce8dc : theme == 4 ? #f3e0dc : #e7e5e4) : (theme == 1 ? #171717 : theme == 2 ? #1e2a3a : theme == 3 ? #22301f : theme == 4 ? #3d2521 : #292524);
        width: 520px;
        height: 340px;
        background: root.bg;
        border-color: root.bd;
        border-width: 1px;
        border-radius: 12px;

        VerticalLayout {
            padding: 18px; spacing: 10px;
            Text { text: title; font-size: 16px; font-weight: 700; color: root.title-fg; }
            @children
        }
    }

    // Editor adapted from Slint's TextEditBase (ScrollView + TextInput) so the
    // selection colors are configurable: while composing with an IME, Slint
    // renders the preedit range using the selection colors, which with the
    // std-widget palette appears as a solid blue highlight.
    component EditorTextEdit inherits Rectangle {
        in-out property <string> text <=> text-input.text;
        in property <bool> read-only <=> text-input.read-only;
        in property <length> font-size <=> text-input.font-size;
        in property <string> font-family <=> text-input.font-family;
        in property <brush> foreground <=> text-input.color;
        in property <brush> selection-background-color;
        in property <brush> selection-foreground-color;
        callback edited(string);
        callback key-pressed(KeyEvent) -> EventResult;
        callback cursor-moved(int);
        public function set-selection-offsets(anchor: int, focus: int) { text-input.set-selection-offsets(anchor, focus); }
        public function undo() { text-input.undo(); }
        public function redo() { text-input.redo(); }
        accessible-role: AccessibleRole.text-input;
        forward-focus: text-input;
        scroll-view := ScrollView {
            x: 4px; y: 4px;
            width: parent.width - 8px;
            height: parent.height - 8px;
            content-width: self.visible-width;
            content-height: max(self.visible-height, text-input.preferred-height);
            text-input := TextInput {
                single-line: false;
                wrap: word-wrap;
                selection-background-color: root.selection-background-color;
                selection-foreground-color: root.selection-foreground-color;
                page-height: scroll-view.visible-height;
                accessible-role: none;
                edited => { root.edited(self.text); }
                key-pressed(event) => { root.key-pressed(event) }
                cursor-position-changed(cpos) => {
                    root.cursor-moved(text-input.cursor-position-byte-offset);
                    if (cpos.x + scroll-view.content-x < 0px) {
                        scroll-view.content-x = min(0px, max(parent.visible-width - self.width, -cpos.x));
                    } else if (cpos.x + scroll-view.content-x > parent.visible-width) {
                        scroll-view.content-x = min(0px, max(parent.visible-width - self.width, parent.visible-width - cpos.x));
                    }
                    if (cpos.y + scroll-view.content-y < 0px) {
                        scroll-view.content-y = min(
                            0px,
                            parent.visible-height - cpos.y - 20px,
                            max(parent.visible-height - self.height, -cpos.y),
                        );
                    } else if (cpos.y + scroll-view.content-y > parent.visible-height - 20px) {
                        scroll-view.content-y = min(0px, max(parent.visible-height - self.height, parent.visible-height - cpos.y - 20px));
                    }
                }
            }
        }
    }

    component MiniButton inherits Rectangle {
        in property <string> text;
        in property <bool> primary;
        in property <bool> danger;
        in property <bool> dark-mode: false;
        in property <int> theme: 0;
        property <brush> primary-bg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #7d9bdb : theme == 3 ? #8fc07f : theme == 4 ? #e88ca0 : #b23b2e) : (theme == 1 ? #171717 : theme == 2 ? #2b4c9b : theme == 3 ? #3f6b3a : theme == 4 ? #c24b5f : #b23b2e);
        property <brush> primary-fg: dark-mode ? (theme == 1 ? #171717 : theme == 2 ? #141d31 : theme == 3 ? #182219 : theme == 4 ? #241a1b : #ffffff) : #ffffff;
        property <brush> hover-bg: dark-mode ? (theme == 1 ? #2d2d2d : theme == 2 ? #27374f : theme == 3 ? #2c3d31 : theme == 4 ? #423038 : #33302c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #e2e8f3 : theme == 3 ? #e3eddc : theme == 4 ? #f9e8e6 : #efebe4);
        property <brush> main-fg: dark-mode ? (theme == 1 ? #e5e5e5 : theme == 2 ? #dbe4f3 : theme == 3 ? #dce8dc : theme == 4 ? #f3e0dc : #e7e5e4) : (theme == 1 ? #171717 : theme == 2 ? #1e2a3a : theme == 3 ? #22301f : theme == 4 ? #3d2521 : #292524);
        property <brush> border-line: dark-mode ? (theme == 1 ? #404040 : theme == 2 ? #334158 : theme == 3 ? #3d5244 : theme == 4 ? #573b3d : #44403c) : (theme == 1 ? #e5e5e5 : theme == 2 ? #d5dce8 : theme == 3 ? #d8e2d2 : theme == 4 ? #f0d9d4 : #e7e5e4);
        callback clicked;
        accessible-role: AccessibleRole.button;
        accessible-label: root.text;
        height: 26px;
        width: max(26px, label.preferred-width + 14px);
        border-radius: 6px;
        border-width: 1px;
        border-color: root.danger ? (root.dark-mode ? #7a3a32 : #eed9d2) : (root.primary ? root.primary-bg : root.border-line);
        background: root.primary ? root.primary-bg : (ta-mb.has-hover ? root.hover-bg : transparent);
        ta-mb := TouchArea { clicked => { root.clicked(); } mouse-cursor: pointer; }
        HorizontalLayout {
            padding-left: 7px; padding-right: 7px; alignment: center;
            label := Text {
                text: root.text;
                color: root.primary ? root.primary-fg : root.danger ? (root.dark-mode ? #f0a49c : #b3402a) : root.main-fg;
                font-size: 12px; font-weight: 600; vertical-alignment: center;
            }
        }
    }

    export component MainWindow inherits Window {
        title: app-title;
        min-width: 720px;
        min-height: 560px;
        preferred-width: 1100px;
        preferred-height: 800px;
        background: canvas-bg;

        in-out property <string> app-title: "Novel Writer";
        in-out property <bool> dark: false;
        in-out property <int> theme: 0;
        in-out property <float> ui-scale: 1.0;
        in-out property <string> scale-text: "100%";
        in-out property <bool> focus-mode: false;
        in-out property <bool> vertical-mode: false;
        in-out property <string> vertical-text: "";
        in-out property <string> status-text: "";
        in-out property <bool> dirty: false;
        in-out property <int> char-count: 0;
        in-out property <string> goal-input: "";
        in-out property <string> goal-info: "";
        in-out property <string> last-saved-text: "";
        in-out property <string> editor-text: "";
        in-out property <length> editor-font-size: 14px;
        in-out property <bool> is-project: false;
        in-out property <string> document-title: "新規文書";
        in-out property <bool> chapter-drawer-open: false;
        in-out property <string> project-title: "";
        in-out property <string> project-author: "";
        in-out property <string> project-path-text: "";
        in-out property <bool> plot-enabled: false;
        in-out property <int> open-menu: 0;
        in-out property <length> dropdown-y: 48px;
        changed open-menu => { root.dropdown-y = root.open-menu > 0 ? 56px : 48px; }
        in-out property <string> preset-text: "普通";

        in-out property <bool> show-export: false;
        in-out property <bool> show-search: false;
        in-out property <bool> show-history: false;
        in-out property <bool> show-create-project: false;
        in-out property <bool> show-new-chapter: false;
        in-out property <bool> show-ruby: false;
        in-out property <bool> show-sync: false;
        in-out property <bool> show-plot-enable: false;
        in-out property <bool> show-plot-board: false;
        in-out property <length> plot-pane-width: 600px;
        property <length> plot-pane-w: max(360px, min(root.plot-pane-width, root.width - 347px));

        in-out property <string> export-format: "Markdown";
        in-out property <bool> export-include-header: true;
        in-out property <bool> export-keep-ruby: false;
        in-out property <string> profile-name: "";
        in-out property <[ProfileRow]> profiles;

        in-out property <string> search-query: "";
        in-out property <[SearchRow]> search-results;
        in-out property <[ChapterRow]> chapters;
        in-out property <[HistoryRow]> histories;
        in-out property <string> history-preview: "";
        in-out property <string> history-selected-file: "";
        in-out property <bool> history-armed: false;

        in-out property <string> new-proj-title: "";
        in-out property <string> new-proj-author: "";
        in-out property <string> new-proj-folder: "";
        in-out property <string> new-chapter-title: "";
        in-out property <string> ruby-text: "";
        in-out property <string> sync-folder-text: "";
        in-out property <string> sync-info: "";
        in-out property <[SyncRow]> sync-rows;

        callback save;
        callback open-quick;
        callback open-project;
        callback pick-project-folder;
        callback create-project;
        callback new-file;
        callback chapter-activated(string);
        callback chapter-delete(string);
        callback create-chapter-confirmed;
        callback toggle-dark;
        callback toggle-vertical;
        callback toggle-focus;
        callback zoom-in;
        callback zoom-out;
        callback zoom-reset;
        callback set-preset(string);
        callback set-theme(int);
        callback format-heading(int);
        callback open-ruby;
        callback apply-ruby;
        callback editor-edited(string);
        callback cursor-moved(int);
        callback do-export;
        callback save-profile;
        callback apply-profile(string);
        callback delete-profile(string);
        callback do-search;
        callback search-activated(string, string, int, int);
        callback history-activated(string, string);
        callback restore-history;
        callback refresh-history;
        callback apply-goal;
        callback open-plot-board;
        callback enable-plot;
        callback disable-plot;
        callback open-idea-board;
        callback open-sync;
        callback pick-sync-folder;
        callback sync-choice(string, bool);
        callback sync-execute;

        // 0 = 構成, 1 = 人物, 2 = 伏線
        in-out property <int> plot-tab: 0;
        // 人物タブ内: 0 = キャラクター, 1 = 相関図
        in-out property <int> cast-view: 0;
        in-out property <bool> show-tools: false;
        in-out property <bool> details-open: false;
        in-out property <bool> adding-scene: false;
        in-out property <bool> adding-char: false;
        in-out property <bool> adding-fore: false;
        in-out property <bool> adding-rel: false;
        in-out property <string> plot-status: "";
        in-out property <[SceneRow]> scenes;
        in-out property <[CharRow]> characters;
        in-out property <[RelRow]> relationships;
        in-out property <[ForeshadowRow]> foreshadowing;
        in-out property <[GraphNode]> graph-nodes;
        in-out property <[GraphEdge]> graph-edges;
        in-out property <[CandidateRow]> cand-chars;
        in-out property <[ForeshadowCandRow]> cand-fore;

        in-out property <string> scene-title: "";
        in-out property <string> scene-chapter: "";
        in-out property <string> scene-summary: "";
        in-out property <string> scene-place: "";
        in-out property <string> scene-time: "";
        in-out property <string> scene-chars: "";
        in-out property <string> sel-scene-id: "";

        in-out property <string> char-name: "";
        in-out property <string> char-role: "主人公";
        in-out property <string> char-desc: "";
        in-out property <string> char-tags: "";
        in-out property <string> char-chapters: "";
        in-out property <string> sel-char-id: "";

        in-out property <string> rel-from: "";
        in-out property <string> rel-to: "";
        in-out property <string> rel-label: "";

        in-out property <string> fore-title: "";
        in-out property <string> fore-status: "未回収";
        in-out property <string> fore-desc: "";
        in-out property <string> fore-planted: "";
        in-out property <string> fore-resolved: "";
        in-out property <string> fore-tags: "";
        in-out property <string> sel-fore-id: "";

        callback chapter-open(string);
        callback chapter-move(string, bool);
        callback scene-activated(string);
        callback scene-add;
        callback scene-save;
        callback scene-delete;
        callback char-activated(string);
        callback char-add;
        callback char-save;
        callback char-delete;
        callback rel-add;
        callback rel-delete(string);
        callback fore-activated(string);
        callback fore-add;
        callback fore-save;
        callback fore-delete;
        callback generate-candidates;
        callback approve-char(string);
        callback generate-scenes;
        callback approve-fore(string, string);
        callback apply-template(string);
        callback close-window;



        public function jump-to(s: int, e: int) {
            editor.set-selection-offsets(s, e);
            editor.focus();
        }
        public function undo-edit() { if (!root.vertical-mode) { editor.undo(); } }
        public function redo-edit() { if (!root.vertical-mode) { editor.redo(); } }
        public function focus-editor() { editor.focus(); }
        public function focus-plot-board() { plot-focus.focus(); }

        property <brush> canvas-bg: theme == 1 ? (dark ? #171717 : #eeeeee) : theme == 2 ? (dark ? #141d31 : #e6ebf2) : theme == 3 ? (dark ? #182219 : #e8eee3) : theme == 4 ? (dark ? #241a1b : #f9ebe8) : (dark ? #171412 : #f1efe9);
        property <brush> panel-bg: theme == 1 ? (dark ? #262626 : #f5f5f5) : theme == 2 ? (dark ? #1f2a44 : #eef1f6) : theme == 3 ? (dark ? #26352a : #f2f5ef) : theme == 4 ? (dark ? #3a2628 : #fdf3f2) : (dark ? #292524 : #f7f6f3);
        property <brush> editor-bg: theme == 1 ? (dark ? #171717 : #eeeeee) : theme == 2 ? (dark ? #141d31 : #e6ebf2) : theme == 3 ? (dark ? #182219 : #e8eee3) : theme == 4 ? (dark ? #241a1b : #f9ebe8) : (dark ? #1c1917 : #f1efe9);
        property <brush> sheet-bg: dark ? (theme == 1 ? #262626 : theme == 2 ? #1f2a44 : theme == 3 ? #26352a : theme == 4 ? #3a2628 : #292524) : #ffffff;
        property <brush> sel-bg: theme == 1 ? (dark ? #333333 : #e5e5e5) : theme == 2 ? (dark ? #31435f : #dbe6f7) : theme == 3 ? (dark ? #33473a : #ddebd6) : theme == 4 ? (dark ? #4d3238 : #f7dde0) : (dark ? #44403c : #e7e5df);
        property <brush> main-fg: theme == 1 ? (dark ? #e5e5e5 : #171717) : theme == 2 ? (dark ? #dbe4f3 : #1e2a3a) : theme == 3 ? (dark ? #dce8dc : #22301f) : theme == 4 ? (dark ? #f3e0dc : #3d2521) : (dark ? #e7e5e4 : #292524);
        property <brush> sub-fg: theme == 1 ? (dark ? #a3a3a3 : #737373) : theme == 2 ? (dark ? #93a5c4 : #5b6b82) : theme == 3 ? (dark ? #9db8a4 : #5f7263) : theme == 4 ? (dark ? #c4a09a : #96706a) : (dark ? #a8a29e : #78716c);
        property <brush> accent: theme == 1 ? (dark ? #e5e5e5 : #171717) : theme == 2 ? (dark ? #7d9bdb : #2b4c9b) : theme == 3 ? (dark ? #8fc07f : #3f6b3a) : theme == 4 ? (dark ? #e88ca0 : #c24b5f) : #b23b2e;
        property <brush> border-line: theme == 1 ? (dark ? #404040 : #e5e5e5) : theme == 2 ? (dark ? #334158 : #d5dce8) : theme == 3 ? (dark ? #3d5244 : #d8e2d2) : theme == 4 ? (dark ? #573b3d : #f0d9d4) : (dark ? #44403c : #e7e5e4);
        property <brush> accent-fg: theme == 1 ? (dark ? #171717 : #ffffff) : theme == 2 ? (dark ? #141d31 : #ffffff) : theme == 3 ? (dark ? #182219 : #ffffff) : theme == 4 ? (dark ? #241a1b : #ffffff) : #ffffff;
        property <brush> danger-line: dark ? (theme == 1 ? #7a3a32 : theme == 2 ? #6b3540 : theme == 3 ? #6b4038 : theme == 4 ? #7a3a46 : #7a3a32) : (theme == 1 ? #eed9d2 : theme == 2 ? #ecd9dd : theme == 3 ? #e6ddd0 : theme == 4 ? #f0d6dc : #eed9d2);

        outer-vl := VerticalLayout {
            x: 0px; y: 0px;
            width: 100%; height: 100%;
            alignment: stretch;
            // ---------- quiet writing header ----------
            Rectangle {
                height: 56px;
                background: panel-bg;
                border-color: border-line;
                border-width: 1px;
                HorizontalLayout {
                    width: parent.width; height: parent.height;
                    padding-left: 14px; padding-right: 14px; padding-top: 10px; padding-bottom: 10px; spacing: 7px; alignment: stretch;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "Quick Write"; toggled: !root.is-project; clicked => { root.open-menu = 0; root.chapter-drawer-open = false; root.open-quick(); } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "プロジェクト"; toggled: root.is-project; clicked => { root.open-menu = 0; root.chapter-drawer-open = false; root.open-project(); } }
                    if root.is-project && !root.focus-mode: FlatButton { dark-mode: root.dark; theme: root.theme; text: "章一覧"; toggled: root.chapter-drawer-open; clicked => { root.open-menu = 0; root.chapter-drawer-open = !root.chapter-drawer-open; } }
                    Rectangle { width: 1px; height: 22px; background: border-line; }
                    Rectangle {
                        horizontal-stretch: 1;
                        min-width: 28px;
                        Text { x: 0px; y: 0px; width: parent.width; height: parent.height; text: root.document-title; color: main-fg; font-size: 14px; font-weight: 600; vertical-alignment: center; overflow: elide; }
                    }
                    Text { text: root.dirty ? "● 未保存" : "保存済み"; color: root.dirty ? (dark ? #e08a76 : #b3402a) : sub-fg; font-size: 11px; vertical-alignment: center; }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "検索"; clicked => { root.chapter-drawer-open = false; root.open-menu = 0; root.show-search = true; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "メニュー"; toggled: root.open-menu == 5; clicked => { root.chapter-drawer-open = false; root.open-menu = root.open-menu == 5 ? 0 : 5; } }
                }
            }


            // ---------- body ----------
            body-row := HorizontalLayout {
                vertical-stretch: 1;
                preferred-height: 0px;

                editor-area := Rectangle {
                    horizontal-stretch: 1;
                    clip: true;
                    background: editor-bg;
                        editor := EditorTextEdit {
                            background: root.sheet-bg;
                            border-width: 0px;
                            foreground: root.main-fg;
                            selection-background-color: root.sel-bg;
                            selection-foreground-color: root.main-fg;
                            x: (parent.width - self.width) / 2; y: 20px; width: min(parent.width - 96px, 820px);
                            height: root.focus-mode ? parent.height - 40px : parent.height - 94px;
                            text: root.vertical-mode ? root.vertical-text : root.editor-text;
                            read-only: root.vertical-mode;
                            font-size: root.editor-font-size;
                            font-family: "Yu Mincho";
                            edited(text) => { if (!root.vertical-mode) { root.editor-edited(text); } }
                            cursor-moved(pos) => { root.cursor-moved(pos); }
                            key-pressed(event) => {
                                if (event.modifiers.control && (event.text == "s" || event.text == "S")) { root.save(); return accept; }
                                if (event.modifiers.control && event.text == "+") { root.zoom-in(); return accept; }
                                if (event.modifiers.control && event.text == "-") { root.zoom-out(); return accept; }
                                if (event.modifiers.control && event.text == "0") { root.zoom-reset(); return accept; }
                                if (event.text == Key.Escape) {
                                    if (root.show-ruby) { root.show-ruby = false; }
                                    else if (root.show-sync) { root.show-sync = false; }
                                    else if (root.show-create-project) { root.show-create-project = false; }
                                    else if (root.show-new-chapter) { root.show-new-chapter = false; }
                                    else if (root.show-plot-enable) { root.show-plot-enable = false; }
                                    else if (root.show-export) { root.show-export = false; }
                                    else if (root.show-search) { root.show-search = false; }
                                    else if (root.show-history) { root.show-history = false; }
                                    else if (root.open-menu > 0) { root.open-menu = 0; }
                                    else if (root.chapter-drawer-open) { root.chapter-drawer-open = false; }
                                    else if (root.vertical-mode) { root.toggle-vertical(); }
                                    else if (root.focus-mode) { root.toggle-focus(); }
                                    return accept;
                                }
                                return reject;
                            }
                        }
                        if !root.focus-mode: Rectangle {
                            x: parent.width < 760px ? 16px : 48px; y: parent.height - 62px; width: parent.width < 760px ? parent.width - 32px : parent.width - 96px;
                            height: 42px;
                            background: panel-bg;
                            border-radius: 8px;
                            border-color: border-line;
                            border-width: 1px;
                            HorizontalLayout {
                                width: parent.width; height: parent.height;
                                padding-left: parent.width < 900px ? 6px : 12px; padding-right: parent.width < 900px ? 6px : 12px; padding-top: 4px; padding-bottom: 4px; spacing: parent.width < 900px ? 6px : 12px; alignment: stretch;
                                Text { text: root.status-text; color: main-fg; font-size: 12px; vertical-alignment: center; overflow: elide; width: parent.width < 900px ? (parent.width < 480px ? 84px : 120px) : 200px; }
                                Text { text: root.dirty ? "● 未保存" : "保存済み"; color: root.dirty ? (dark ? #e08a76 : #b3402a) : sub-fg; font-size: 12px; vertical-alignment: center; }
                                Text { text: root.char-count + " 字"; color: main-fg; font-size: 12px; vertical-alignment: center; }
                                Text { text: root.last-saved-text; color: sub-fg; font-size: 11px; vertical-alignment: center; visible: parent.width >= 900px; }
                                Rectangle { width: 0px; horizontal-stretch: 1; }
                                if parent.width >= 450px: Text { text: "目標"; color: main-fg; font-size: 12px; vertical-alignment: center; }
                                if parent.width >= 450px: LineEdit { width: parent.width < 760px ? 76px : 90px; text <=> root.goal-input; placeholder-text: "字数目標"; edited => { } accepted => { root.apply-goal(); } }
                                if parent.width >= 450px: FlatButton { dark-mode: root.dark; theme: root.theme; text: "適用"; clicked => { root.apply-goal(); } }
                                if parent.width >= 450px: Text { text: root.goal-info; color: sub-fg; font-size: 12px; vertical-alignment: center; visible: parent.width >= 900px; }
                                FlatButton { dark-mode: root.dark; theme: root.theme; text: "保存"; primary: true; clicked => { root.save(); } }
                            }
                        }
                }
                Rectangle {
                    visible: root.show-plot-board;
                    width: root.show-plot-board ? 7px : 0px; height: 100%;
                    background: root.panel-bg;
                    Rectangle { x: 3px; y: 0px; width: 1px; height: 100%; background: ta-div.has-hover || ta-div.pressed ? root.accent : root.border-line; }
                    ta-div := TouchArea {
                        x: 0px; y: 0px; width: 100%; height: 100%;
                        mouse-cursor: ew-resize;
                        moved => {
                            root.plot-pane-width = max(560px, min(root.plot-pane-width - (self.mouse-x - self.pressed-x), max(560px, root.width - 347px)));
                        }
                    }
                }
                Rectangle {
                    visible: root.show-plot-board;
                    width: root.show-plot-board ? root.plot-pane-w : 0px; height: 100%;
                    background: root.canvas-bg;
                    clip: true;
                    plot-focus := FocusScope {
                        width: 100%; height: 100%;
                        key-pressed(event) => {
                            if (event.text == Key.Escape) { root.close-window(); return accept; }
                            return reject;
                        }
                        VerticalLayout {
                            x: 0px; y: 0px;
                            width: 100%; height: 100%;
                            // ---------- header ----------
                            Rectangle {
                                height: 48px; background: panel-bg;
                                HorizontalLayout {
                                    width: parent.width;
                                    padding: 7px; spacing: 6px; alignment: stretch;
                                    Text { text: "プロット"; font-size: 14px; font-weight: 700; color: root.main-fg; height: 34px; vertical-alignment: center; }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "構成"; toggled: root.plot-tab == 0; clicked => { root.plot-tab = 0; root.details-open = false; root.show-tools = false; } }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "人物"; toggled: root.plot-tab == 1; clicked => { root.plot-tab = 1; root.details-open = false; root.show-tools = false; } }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "伏線"; toggled: root.plot-tab == 2; clicked => { root.plot-tab = 2; root.details-open = false; root.show-tools = false; } }
                                    Rectangle { horizontal-stretch: 1; }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "…"; toggled: root.show-tools; clicked => { root.show-tools = !root.show-tools; } }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.close-window(); } }
                                }
                            }

                            // ---------- 構成: 章立て + シーン ----------
                            if root.plot-tab == 0: HorizontalLayout {
                                padding: 14px; spacing: 14px;

                                // 左列: 章 + シーン一覧
                                VerticalLayout {
                                    width: 220px; spacing: 10px;
                                    // 章
                                    VerticalLayout {
                                        vertical-stretch: 1; min-height: 0px; spacing: 6px;
                                        Text { text: "章"; font-size: 13px; font-weight: 700; color: root.main-fg; height: 20px; vertical-alignment: center; }
                                        Text { text: "クリックで執筆、↑↓ で並び替え"; font-size: 11px; color: root.sub-fg; wrap: word-wrap; }
                                        Rectangle { vertical-stretch: 1; min-height: 0px; clip: true;
                                            flick-ch := Flickable {
                                                width: 100%; height: 100%; content-height: ch-layout.preferred-height;
                                                ch-layout := VerticalLayout { width: flick-ch.width; alignment: start; spacing: 4px;
                                                    for ch in root.chapters: Rectangle { height: 38px; border-radius: 8px; background: ta-pchapter.has-hover ? root.sel-bg : root.sheet-bg;
                                                        ta-pchapter := TouchArea { width: parent.width - 58px; height: parent.height; clicked => { root.chapter-open(ch.file); } mouse-cursor: pointer; }
                                                        Text { x: 10px; y: 3px; width: parent.width - 70px; text: ch.title; color: root.main-fg; font-size: 13px; overflow: elide; }
                                                        Text { x: 10px; y: 21px; width: parent.width - 70px; text: ch.file; color: root.sub-fg; font-size: 10px; overflow: elide; }
                                                        MiniButton { x: parent.width - 54px; y: 6px; text: "↑"; dark-mode: root.dark; theme: root.theme; clicked => { root.chapter-move(ch.file, true); } }
                                                        MiniButton { x: parent.width - 26px; y: 6px; text: "↓"; dark-mode: root.dark; theme: root.theme; clicked => { root.chapter-move(ch.file, false); } }
                                                    }
                                                    if root.chapters.length == 0: Text { text: "章がありません"; color: root.sub-fg; font-size: 12px; }
                                                }
                                            }
                                        }

                                    }
                                    // シーン一覧
                                    VerticalLayout {
                                        vertical-stretch: 1; min-height: 0px; spacing: 8px;
                                        HorizontalLayout { width: parent.width; spacing: 6px; alignment: stretch;
                                            Text { text: "シーン"; font-size: 13px; font-weight: 700; color: root.main-fg; height: 34px; vertical-alignment: center; }
                                            Rectangle { horizontal-stretch: 1; }
                                            FlatButton { dark-mode: root.dark; theme: root.theme; text: "＋ 追加"; primary: true; clicked => {
                                                root.sel-scene-id = ""; root.scene-title = ""; root.scene-chapter = ""; root.scene-summary = "";
                                                root.scene-place = ""; root.scene-time = ""; root.scene-chars = "";
                                                root.adding-scene = true; root.details-open = false;
                                            } }
                                        }
                                        Rectangle { vertical-stretch: 1; min-height: 0px; clip: true;
                                            flick-sc := Flickable {
                                                width: 100%; height: 100%; content-height: sc-layout.preferred-height;
                                                sc-layout := VerticalLayout { width: flick-sc.width; alignment: start; spacing: 4px;
                                                    for s in root.scenes: Rectangle { height: 46px; border-radius: 8px; background: root.sel-scene-id == s.id ? root.sel-bg : root.sheet-bg;
                                                        ta-sc := TouchArea { clicked => { root.scene-activated(s.id); root.adding-scene = false; root.details-open = false; } mouse-cursor: pointer; }
                                                        Text { x: 10px; y: 4px; width: parent.width - 20px; text: s.title; font-size: 13px; color: root.main-fg; overflow: elide; }
                                                        Text { x: 10px; y: 24px; width: parent.width - 20px; text: s.chapter == "" ? "章未設定" : s.chapter; font-size: 11px; color: root.sub-fg; overflow: elide; }
                                                    }
                                                    if root.scenes.length == 0: Text { text: "シーンはまだありません"; color: root.sub-fg; font-size: 12px; }
                                                }
                                            }
                                        }

                                    }

                                }

                                // シーン詳細
                                Rectangle {
                                    horizontal-stretch: 1; background: root.sheet-bg; border-color: root.border-line; border-width: 1px; border-radius: 10px; clip: true;
                                    if root.sel-scene-id == "" && !root.adding-scene: VerticalLayout {
                                        alignment: center; spacing: 6px;
                                        Text { text: "シーンを選ぶか「＋ 追加」で作成"; color: root.sub-fg; font-size: 13px; horizontal-alignment: center; }
                                    }
                                    if root.sel-scene-id != "" || root.adding-scene: Flickable {
                                        width: 100%; height: 100%; content-height: sd-layout.preferred-height;
                                        sd-layout := VerticalLayout { width: parent.width; padding: 16px; spacing: 8px; alignment: start;
                                            Text { text: root.adding-scene ? "新しいシーン" : "シーン"; font-size: 15px; font-weight: 700; color: root.main-fg; }
                                            Text { text: "タイトル"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                            LineEdit { text <=> root.scene-title; }
                                            Text { text: "要約"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                            TextEdit { height: 120px; text <=> root.scene-summary; font-size: 13px; wrap: word-wrap; }
                                            HorizontalLayout { spacing: 6px; alignment: start;
                                                FlatButton { dark-mode: root.dark; theme: root.theme; text: root.details-open ? "詳細を閉じる" : "詳細を表示"; toggled: root.details-open; clicked => { root.details-open = !root.details-open; } }
                                            }
                                            if root.details-open: VerticalLayout { spacing: 8px; alignment: start;
                                                Text { text: "紐づく章"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.scene-chapter; placeholder-text: "章ファイル名（例: 001_第一章.md）"; }
                                                Text { text: "場所"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.scene-place; placeholder-text: "どこで起きるか"; }
                                                Text { text: "物語内時間"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.scene-time; placeholder-text: "いつ起きるか"; }
                                                Text { text: "登場キャラ"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.scene-chars; placeholder-text: "名前を「、」区切り"; }
                                            }
                                            HorizontalLayout { width: parent.width - 32px; spacing: 8px; alignment: stretch;
                                                FlatButton { dark-mode: root.dark; theme: root.theme; text: root.adding-scene ? "追加" : "保存"; primary: true; clicked => {
                                                    if (root.adding-scene) { root.scene-add(); if (root.scene-title != "") { root.adding-scene = false; } }
                                                    else { root.scene-save(); }
                                                } }
                                                if root.adding-scene: FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.adding-scene = false; root.sel-scene-id = ""; } }
                                                Rectangle { horizontal-stretch: 1; }
                                                if !root.adding-scene: FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.scene-delete(); root.adding-scene = false; } }
                                            }
                                        }
                                    }
                                }
                            }

                            // ---------- 人物: キャラクター + 相関図 ----------
                            if root.plot-tab == 1: VerticalLayout {
                                padding: 14px; spacing: 10px;
                                HorizontalLayout { spacing: 6px; alignment: start;
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャラクター"; toggled: root.cast-view == 0; clicked => { root.cast-view = 0; root.details-open = false; } }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "相関図"; toggled: root.cast-view == 1; clicked => { root.cast-view = 1; root.details-open = false; } }
                                }

                                if root.cast-view == 0: HorizontalLayout {
                                    spacing: 14px; vertical-stretch: 1; min-height: 0px;
                                    VerticalLayout {
                                        width: root.plot-pane-w < 700px ? 200px : 260px; spacing: 8px;
                                        HorizontalLayout { width: parent.width; spacing: 6px; alignment: stretch;
                                            Text { text: "キャラクター"; font-size: 13px; font-weight: 700; color: root.main-fg; height: 34px; vertical-alignment: center; }
                                            Rectangle { horizontal-stretch: 1; }
                                            FlatButton { dark-mode: root.dark; theme: root.theme; text: "＋ 追加"; primary: true; clicked => {
                                                root.sel-char-id = ""; root.char-name = ""; root.char-role = "主人公"; root.char-desc = ""; root.char-tags = ""; root.char-chapters = "";
                                                root.adding-char = true; root.details-open = false;
                                            } }
                                        }
                                        Rectangle { vertical-stretch: 1; min-height: 0px; clip: true;
                                            flick-chr := Flickable {
                                                width: 100%; height: 100%; content-height: chr-layout.preferred-height;
                                                chr-layout := VerticalLayout { width: flick-chr.width; alignment: start; spacing: 4px;
                                                    for c in root.characters: Rectangle { height: 46px; border-radius: 8px; background: root.sel-char-id == c.id ? root.sel-bg : root.sheet-bg;
                                                        ta-chr := TouchArea { clicked => { root.char-activated(c.id); root.adding-char = false; root.details-open = false; } mouse-cursor: pointer; }
                                                        Text { x: 10px; y: 4px; width: parent.width - 20px; text: c.name + "（" + c.role + "）"; font-size: 13px; color: root.main-fg; overflow: elide; }
                                                        Text { x: 10px; y: 24px; width: parent.width - 20px; text: c.chapters == "" ? "登場章なし" : c.chapters; font-size: 11px; color: root.sub-fg; overflow: elide; }
                                                    }
                                                    if root.characters.length == 0: Text { text: "キャラクターはまだいません"; color: root.sub-fg; font-size: 12px; }
                                                }
                                            }
                                        }
                                    }
                                    Rectangle {
                                        horizontal-stretch: 1; background: root.sheet-bg; border-color: root.border-line; border-width: 1px; border-radius: 10px; clip: true;
                                        if root.sel-char-id == "" && !root.adding-char: VerticalLayout {
                                            alignment: center; spacing: 6px;
                                            Text { text: "キャラクターを選ぶか「＋ 追加」で作成"; color: root.sub-fg; font-size: 13px; horizontal-alignment: center; }
                                        }
                                        if root.sel-char-id != "" || root.adding-char: Flickable {
                                            width: 100%; height: 100%; content-height: cd-layout.preferred-height;
                                            cd-layout := VerticalLayout { width: parent.width; padding: 16px; spacing: 8px; alignment: start;
                                                Text { text: root.adding-char ? "新しいキャラクター" : "キャラクター"; font-size: 15px; font-weight: 700; color: root.main-fg; }
                                                Text { text: "名前"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.char-name; }
                                                Text { text: "役割"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                ComboBox { width: 220px; model: ["主人公", "ヒロイン", "脇役", "敵役", "その他"]; current-value <=> root.char-role; }
                                                Text { text: "説明"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                TextEdit { height: 120px; text <=> root.char-desc; font-size: 13px; wrap: word-wrap; }
                                                HorizontalLayout { spacing: 6px; alignment: start;
                                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: root.details-open ? "詳細を閉じる" : "詳細を表示"; toggled: root.details-open; clicked => { root.details-open = !root.details-open; } }
                                                }
                                                if root.details-open: VerticalLayout { spacing: 8px; alignment: start;
                                                    Text { text: "タグ"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                    LineEdit { text <=> root.char-tags; placeholder-text: "「、」区切り"; }
                                                    Text { text: "登場章"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                    LineEdit { text <=> root.char-chapters; placeholder-text: "章ファイル名を「、」区切り"; }
                                                    Text { text: "削除すると、相関図の関係とシーンの登場キャラからも外れます。"; font-size: 11px; color: root.sub-fg; wrap: word-wrap; }
                                                }
                                                HorizontalLayout { width: parent.width - 32px; spacing: 8px; alignment: stretch;
                                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: root.adding-char ? "追加" : "保存"; primary: true; clicked => {
                                                        if (root.adding-char) { root.char-add(); if (root.char-name != "") { root.adding-char = false; } }
                                                        else { root.char-save(); }
                                                    } }
                                                    if root.adding-char: FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.adding-char = false; root.sel-char-id = ""; } }
                                                    Rectangle { horizontal-stretch: 1; }
                                                    if !root.adding-char: FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.char-delete(); root.adding-char = false; } }
                                                }
                                            }
                                        }
                                    }
                                }

                                if root.cast-view == 1: VerticalLayout {
                                    spacing: 8px; vertical-stretch: 1; min-height: 0px;
                                    Rectangle {
                                        vertical-stretch: 1; min-height: 180px; background: root.sheet-bg; border-color: root.border-line; border-width: 1px; border-radius: 10px; clip: true;
                                        Rectangle {
                                            x: (parent.width - 520px) / 2; y: (parent.height - 320px) / 2; width: 520px; height: 320px;
                                            for e in root.graph-edges: Path {
                                                x: 0px; y: 0px; width: parent.width; height: parent.height;
                                                viewbox-x: 0; viewbox-y: 0; viewbox-width: parent.width / 1px; viewbox-height: parent.height / 1px;
                                                stroke: root.sub-fg; stroke-width: 1.5px;
                                                MoveTo { x: e.x1; y: e.y1; }
                                                LineTo { x: e.x2; y: e.y2; }
                                            }
                                            for n in root.graph-nodes: Rectangle {
                                                x: n.x * 1px - 36px; y: n.y * 1px - 14px; width: 72px; height: 28px; border-radius: 14px; background: root.accent;
                                                Text { text: n.name; color: root.accent-fg; font-size: 11px; horizontal-alignment: center; vertical-alignment: center; width: 72px; height: 28px; }
                                            }
                                        }
                                        if root.graph-nodes.length == 0: Text { text: "キャラクターを登録すると、ここに相関図が表示されます。"; color: root.sub-fg; font-size: 12px; x: 14px; y: 14px; }
                                    }
                                    if !root.adding-rel: HorizontalLayout { alignment: start;
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "＋ 関係を追加"; primary: true; clicked => { root.rel-from = ""; root.rel-to = ""; root.rel-label = ""; root.adding-rel = true; } }
                                    }
                                    if root.adding-rel: HorizontalLayout { spacing: 6px; alignment: start;
                                        LineEdit { width: root.plot-pane-w < 700px ? 96px : 150px; text <=> root.rel-from; placeholder-text: "キャラA"; }
                                        Text { text: "→"; height: 34px; vertical-alignment: center; color: root.main-fg; }
                                        LineEdit { width: root.plot-pane-w < 700px ? 96px : 150px; text <=> root.rel-to; placeholder-text: "キャラB"; }
                                        LineEdit { width: root.plot-pane-w < 700px ? 120px : 180px; text <=> root.rel-label; placeholder-text: "関係（例: 友人）"; }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "追加"; primary: true; clicked => { root.rel-add(); if (root.rel-from != "" && root.rel-to != "") { root.adding-rel = false; root.rel-from = ""; root.rel-to = ""; root.rel-label = ""; } } }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.adding-rel = false; } }
                                    }
                                    if root.relationships.length == 0: Text { text: "関係はまだありません"; font-size: 12px; color: root.sub-fg; }
                                    if root.relationships.length > 0: Rectangle {
                                        height: 120px; clip: true;
                                        flick-rel := Flickable {
                                            width: 100%; height: 100%; content-height: rel-layout.preferred-height;
                                            rel-layout := VerticalLayout { width: flick-rel.width; alignment: start; spacing: 4px;
                                                for r in root.relationships: Rectangle { height: 38px; border-radius: 8px; background: root.sheet-bg;
                                                    Text { x: 10px; y: 0px; width: parent.width - 84px; height: 38px; vertical-alignment: center; text: r.from + " → " + r.to + "  " + r.label; font-size: 13px; color: root.main-fg; overflow: elide; }
                                                    FlatButton { x: parent.width - 70px; y: 2px; dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.rel-delete(r.id); } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // ---------- 伏線 ----------
                            if root.plot-tab == 2: HorizontalLayout {
                                padding: 14px; spacing: 14px;
                                VerticalLayout {
                                    width: root.plot-pane-w < 700px ? 220px : 280px; spacing: 8px;
                                    HorizontalLayout { width: parent.width; spacing: 6px; alignment: stretch;
                                        Text { text: "伏線"; font-size: 13px; font-weight: 700; color: root.main-fg; height: 34px; vertical-alignment: center; }
                                        Rectangle { horizontal-stretch: 1; }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "＋ 追加"; primary: true; clicked => {
                                            root.sel-fore-id = ""; root.fore-title = ""; root.fore-status = "未回収"; root.fore-desc = "";
                                            root.fore-planted = ""; root.fore-resolved = ""; root.fore-tags = "";
                                            root.adding-fore = true; root.details-open = false;
                                        } }
                                    }
                                    Rectangle { vertical-stretch: 1; min-height: 0px; clip: true;
                                        flick-fore := Flickable {
                                            width: 100%; height: 100%; content-height: fore-layout.preferred-height;
                                            fore-layout := VerticalLayout { width: flick-fore.width; alignment: start; spacing: 4px;
                                                for f in root.foreshadowing: Rectangle { height: 48px; border-radius: 8px; background: root.sel-fore-id == f.id ? root.sel-bg : root.sheet-bg;
                                                    Rectangle { x: 0px; y: 0px; width: 4px; height: parent.height; background: f.status == "未回収" ? #f59e0b : transparent; }
                                                    ta-fore := TouchArea { clicked => { root.fore-activated(f.id); root.adding-fore = false; root.details-open = false; } mouse-cursor: pointer; }
                                                    Text { x: 12px; y: 4px; width: parent.width - 24px; text: f.title; font-size: 13px; color: root.main-fg; overflow: elide; }
                                                    Text { x: 12px; y: 25px; width: parent.width - 24px; text: f.status + (f.planted == "" ? "" : "  張 " + f.planted) + (f.resolved == "" ? "" : " → " + f.resolved); font-size: 11px; color: root.sub-fg; overflow: elide; }
                                                }
                                                if root.foreshadowing.length == 0: Text { text: "伏線はまだありません"; color: root.sub-fg; font-size: 12px; }
                                            }
                                        }
                                    }
                                }
                                Rectangle {
                                    horizontal-stretch: 1; background: root.sheet-bg; border-color: root.border-line; border-width: 1px; border-radius: 10px; clip: true;
                                    if root.sel-fore-id == "" && !root.adding-fore: VerticalLayout {
                                        alignment: center; spacing: 6px;
                                        Text { text: "伏線を選ぶか「＋ 追加」で作成"; color: root.sub-fg; font-size: 13px; horizontal-alignment: center; }
                                    }
                                    if root.sel-fore-id != "" || root.adding-fore: Flickable {
                                        width: 100%; height: 100%; content-height: fd-layout.preferred-height;
                                        fd-layout := VerticalLayout { width: parent.width; padding: 16px; spacing: 8px; alignment: start;
                                            Text { text: root.adding-fore ? "新しい伏線" : "伏線"; font-size: 15px; font-weight: 700; color: root.main-fg; }
                                            Text { text: "タイトル"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                            LineEdit { text <=> root.fore-title; }
                                            Text { text: "状態"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                            ComboBox { width: 180px; model: ["未回収", "回収済み"]; current-value <=> root.fore-status; }
                                            Text { text: "説明"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                            TextEdit { height: 120px; text <=> root.fore-desc; font-size: 13px; wrap: word-wrap; }
                                            HorizontalLayout { spacing: 6px; alignment: start;
                                                FlatButton { dark-mode: root.dark; theme: root.theme; text: root.details-open ? "詳細を閉じる" : "詳細を表示"; toggled: root.details-open; clicked => { root.details-open = !root.details-open; } }
                                            }
                                            if root.details-open: VerticalLayout { spacing: 8px; alignment: start;
                                                Text { text: "張った章"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.fore-planted; placeholder-text: "章ファイル名"; }
                                                Text { text: "回収した章"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.fore-resolved; placeholder-text: "章ファイル名"; }
                                                Text { text: "タグ"; font-size: 12px; font-weight: 600; color: root.sub-fg; }
                                                LineEdit { text <=> root.fore-tags; placeholder-text: "「、」区切り"; }
                                            }
                                            HorizontalLayout { width: parent.width - 32px; spacing: 8px; alignment: stretch;
                                                FlatButton { dark-mode: root.dark; theme: root.theme; text: root.adding-fore ? "追加" : "保存"; primary: true; clicked => {
                                                    if (root.adding-fore) { root.fore-add(); if (root.fore-title != "") { root.adding-fore = false; } }
                                                    else { root.fore-save(); }
                                                } }
                                                if root.adding-fore: FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.adding-fore = false; root.sel-fore-id = ""; } }
                                                Rectangle { horizontal-stretch: 1; }
                                                if !root.adding-fore: FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.fore-delete(); root.adding-fore = false; } }
                                            }
                                        }
                                    }
                                }
                            }

                            // ---------- footer ----------
                            Rectangle {
                                height: 30px; background: panel-bg;
                                HorizontalLayout {
                                    width: parent.width;
                                    padding-left: 12px; padding-right: 12px;
                                    Text { text: root.plot-status; color: root.sub-fg; font-size: 12px; vertical-alignment: center; overflow: elide; }
                                }
                            }
                        }

                        // ---------- tools panel (逆生成・テンプレート) ----------
                        if root.show-tools: Rectangle {
                            x: parent.width - self.width - 12px; y: 52px; width: min(430px, parent.width - 24px); height: min(560px, parent.height - 66px);
                            background: root.panel-bg; border-color: root.border-line; border-width: 1px; border-radius: 12px; clip: true;
                            flick-tools := Flickable {
                                width: 100%; height: 100%; content-height: tools-layout.preferred-height;
                                tools-layout := VerticalLayout { width: flick-tools.width; padding: 16px; spacing: 10px; alignment: start;
                                    HorizontalLayout { width: parent.width - 32px; spacing: 6px; alignment: stretch;
                                        Text { text: "逆生成・テンプレート"; font-size: 15px; font-weight: 700; color: root.main-fg; height: 34px; vertical-alignment: center; }
                                        Rectangle { horizontal-stretch: 1; }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.show-tools = false; } }
                                    }
                                    Text { text: "執筆済みの章から候補を探す"; font-size: 12px; color: root.sub-fg; }
                                    HorizontalLayout { spacing: 8px; alignment: start;
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "候補を生成"; primary: true; clicked => { root.generate-candidates(); } }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "シーンを自動生成"; clicked => { root.generate-scenes(); } }
                                    }
                                    Text { text: "キャラ候補"; font-size: 12px; font-weight: 700; color: root.main-fg; }
                                    if root.cand-chars.length == 0: Text { text: "候補はまだありません"; font-size: 12px; color: root.sub-fg; }
                                    for c in root.cand-chars: HorizontalLayout { spacing: 8px; alignment: start;
                                        Text { width: 318px; text: c.name + "（" + c.count + "回 / " + c.reason + "）"; font-size: 12px; color: root.main-fg; wrap: word-wrap; }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "追加"; clicked => { root.approve-char(c.name); } }
                                    }
                                    Text { text: "伏線候補"; font-size: 12px; font-weight: 700; color: root.main-fg; }
                                    if root.cand-fore.length == 0: Text { text: "候補はまだありません"; font-size: 12px; color: root.sub-fg; }
                                    for f in root.cand-fore: HorizontalLayout { spacing: 8px; alignment: start;
                                        Text { width: 318px; text: f.text + "（" + f.kind + " / " + f.chapter + "）"; font-size: 12px; color: root.main-fg; wrap: word-wrap; }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "追加"; clicked => { root.approve-fore(f.text, f.chapter); } }
                                    }
                                    Text { text: "テンプレートをシーンに一括適用"; font-size: 12px; color: root.sub-fg; }
                                    HorizontalLayout { spacing: 8px; alignment: start;
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "三幕構成"; clicked => { root.apply-template("三幕構成"); } }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "起承転結"; clicked => { root.apply-template("起承転結"); } }
                                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "英雄の旅"; clicked => { root.apply-template("英雄の旅"); } }
                                    }
                                }
                            }
                        }
                    }
                }
            }


        }

        if root.is-project && root.chapter-drawer-open && !root.focus-mode: Rectangle {
            x: 0px; y: 56px; width: root.width; height: max(0px, root.height - 118px);
            background: transparent;
            TouchArea { clicked => { root.chapter-drawer-open = false; } }
        }
        if root.is-project && root.chapter-drawer-open && !root.focus-mode: Rectangle {
            x: 0px; y: 56px; width: min(272px, root.width - 24px); height: max(0px, root.height - 118px); clip: true;
                    preferred-height: 0px;
                    background: panel-bg;
                    border-color: border-line;
                    border-width: 1px;
                    VerticalLayout {
                        padding: 20px; spacing: 12px;
                        HorizontalLayout { spacing: 6px; alignment: start;
                            Text { text: "章一覧"; color: main-fg; font-size: 15px; font-weight: 700; vertical-alignment: center; }
                            Rectangle { horizontal-stretch: 1; }
                            FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.chapter-drawer-open = false; } }
                        }
                        if root.is-project: VerticalLayout {
                            spacing: 2px;
                            Text { text: root.project-title; font-size: 16px; font-weight: 700; color: main-fg; wrap: word-wrap; }
                            Text { text: root.project-author; color: sub-fg; font-size: 12px; }
                            Text { text: root.project-path-text; color: sub-fg; font-size: 10px; wrap: word-wrap; }
                        }
                        HorizontalLayout {
                            spacing: 6px;
                            if root.is-project: FlatButton { dark-mode: root.dark; theme: root.theme; text: "＋ 章を作成"; primary: true; clicked => { root.chapter-drawer-open = false; root.new-chapter-title = ""; root.show-new-chapter = true; } }
                            if root.is-project: FlatButton { dark-mode: root.dark; theme: root.theme; text: "プロット"; clicked => { root.chapter-drawer-open = false; root.open-plot-board(); } }
                        }
                        Rectangle {
                            vertical-stretch: 1;
                            min-height: 0px;
                            clip: true;
                            flick := Flickable {
                                width: 100%;
                                height: 100%;
                                content-height: list-layout.preferred-height;
                                list-layout := VerticalLayout {
                                    width: flick.width;
                                    alignment: start; spacing: 4px;
                                for ch in root.chapters: HorizontalLayout {
                                    spacing: 4px;
                                    Rectangle {
                                        width: 164px; height: 30px; border-radius: 8px;
                                        background: root.sel-bg;
                                        ta-side :=TouchArea { clicked => { root.chapter-activated(ch.file); } mouse-cursor: pointer; }
                                        Text { x: 8px; width: 150px; text: ch.title; color: main-fg; font-size: 12px; vertical-alignment: center; }
                                    }
                                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.chapter-delete(ch.file); } }
                                }
                                }
                            }
                        }
                    }
                }

            // ---------- dropdown ----------
            if root.open-menu > 0: Rectangle {
                x: 0px; y: 0px; width: root.width; height: root.height;
                TouchArea { clicked => { root.open-menu = 0; } }
            }
            if root.open-menu > 0: Rectangle {
                x: max(8px, root.width - self.width - 16px);
                y: root.dropdown-y;
                width: root.open-menu == 5 ? 244px : root.open-menu == 2 ? 244px : root.open-menu >= 3 ? 284px : 264px;
                animate y { duration: 160ms; easing: ease-out; }
                height: root.open-menu == 5 ? 176px : root.open-menu == 3 ? 476px : root.open-menu == 4 ? 176px : 236px;
                background: root.sheet-bg;
                border-color: border-line; border-width: 1px;
                border-radius: 10px;
                HorizontalLayout {
                    alignment: start; padding-left: 12px; padding-top: 4px;
                    if root.open-menu == 5: VerticalLayout {
                        width: 244px; alignment: start;
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ファイル"; clicked => { root.open-menu = 1; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "書式"; clicked => { root.open-menu = 2; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "表示・テーマ"; clicked => { root.open-menu = 3; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ボード"; clicked => { root.open-menu = 4; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "書き出し"; clicked => { root.open-menu = 0; root.show-export = true; } }
                    }
                    if root.open-menu == 1: VerticalLayout {
                        width: 240px; alignment: start;
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "Quick Writeを開く (.md)"; clicked => { root.open-menu = 0; root.open-quick(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "プロジェクトを開く"; clicked => { root.open-menu = 0; root.open-project(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "プロジェクトを作成"; clicked => { root.open-menu = 0; root.show-create-project = true; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "新規（空の文書）"; clicked => { root.open-menu = 0; root.new-file(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "保存"; clicked => { root.open-menu = 0; root.save(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "書き出し"; clicked => { root.open-menu = 0; root.show-export = true; } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "フォルダ同期"; clicked => { root.open-menu = 0; root.open-sync(); } }
                    }
                    if root.open-menu == 2: VerticalLayout {
                        width: 220px; alignment: start;
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "元に戻す"; clicked => { root.open-menu = 0; root.undo-edit(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "やり直し"; clicked => { root.open-menu = 0; root.redo-edit(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "段落"; clicked => { root.open-menu = 0; root.format-heading(0); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "見出し1"; clicked => { root.open-menu = 0; root.format-heading(1); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "見出し2"; clicked => { root.open-menu = 0; root.format-heading(2); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "見出し3"; clicked => { root.open-menu = 0; root.format-heading(3); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ルビを付ける"; clicked => { root.open-menu = 0; root.open-ruby(); } }
                    }
                    if root.open-menu == 3: VerticalLayout {
                        width: 260px; alignment: start;
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ダークモード"; checked: root.dark; clicked => { root.open-menu = 0; root.toggle-dark(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "縦書きプレビュー"; checked: root.vertical-mode; clicked => { root.open-menu = 0; root.toggle-vertical(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "フォーカスモード"; checked: root.focus-mode; clicked => { root.open-menu = 0; root.toggle-focus(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ズームイン (" + root.scale-text + ")"; clicked => { root.open-menu = 0; root.zoom-in(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ズームアウト"; clicked => { root.open-menu = 0; root.zoom-out(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "ズームをリセット"; clicked => { root.open-menu = 0; root.zoom-reset(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "小さめ 90%"; checked: root.preset-text == "小さめ"; clicked => { root.open-menu = 0; root.set-preset("小さめ"); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "普通 100%"; checked: root.preset-text == "普通"; clicked => { root.open-menu = 0; root.set-preset("普通"); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "大きめ 110%"; checked: root.preset-text == "大きめ"; clicked => { root.open-menu = 0; root.set-preset("大きめ"); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "テーマ 和紙"; checked: root.theme == 0; clicked => { root.open-menu = 0; root.set-theme(0); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "テーマ 墨"; checked: root.theme == 1; clicked => { root.open-menu = 0; root.set-theme(1); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "テーマ 紺"; checked: root.theme == 2; clicked => { root.open-menu = 0; root.set-theme(2); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "テーマ 森"; checked: root.theme == 3; clicked => { root.open-menu = 0; root.set-theme(3); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "テーマ 桜"; checked: root.theme == 4; clicked => { root.open-menu = 0; root.set-theme(4); } }
                        Text { text: "現在: " + root.preset-text; color: sub-fg; font-size: 11px; }
                    }
                    if root.open-menu == 4: VerticalLayout {
                        width: 260px; alignment: start;
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: root.plot-enabled ? "プロットボードを開く" : "プロットボード（未有効化）"; clicked => { root.open-menu = 0; root.open-plot-board(); } }
                        if root.plot-enabled: MenuRow { dark-mode: root.dark; theme: root.theme; text: "プロットを無効化する"; clicked => { root.open-menu = 0; root.disable-plot(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "アイデアボードを開く"; clicked => { root.open-menu = 0; root.open-idea-board(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "履歴"; clicked => { root.open-menu = 0; root.refresh-history(); } }
                        MenuRow { dark-mode: root.dark; theme: root.theme; text: "全文検索"; clicked => { root.open-menu = 0; root.show-search = true; } }
                    }
                }
            }

        // ---------- popups ----------
        if root.show-export: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); title: "書き出し（エクスポート）";
            VerticalLayout {
                spacing: 8px; alignment: start;
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "形式"; } ComboBox { width: 220px; model: ["Pixiv", "Writening", "青空文庫", "EPUB", "PDF（HTML）", "Markdown", "プレーンテキスト"]; current-value <=> root.export-format; } }
                CheckBox { text: "ヘッダーを含める"; checked <=> root.export-include-header; }
                CheckBox { text: "ルビを保持する（Writening）"; checked <=> root.export-keep-ruby; }
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "プロファイル名"; } LineEdit { width: 220px; text <=> root.profile-name; placeholder-text: "名前付き保存"; } FlatButton { dark-mode: root.dark; theme: root.theme; text: "保存"; clicked => { root.save-profile(); } } }
                Text { text: "保存済みプロファイル（章の選択は保存されません）"; font-size: 11px; color: root.sub-fg; }
                ScrollView { height: 70px; VerticalLayout { alignment: start; spacing: 4px;
                    for p in root.profiles: HorizontalLayout { spacing: 6px;
                        Text { width: 220px; text: p.name + " (" + p.format + ")"; vertical-alignment: center; font-size: 12px; }
                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "適用"; clicked => { root.apply-profile(p.name); } }
                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.delete-profile(p.name); } }
                    }
                } }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.show-export = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "書き出し実行"; primary: true; clicked => { root.do-export(); } }
                }
            }
        }

        if root.show-search: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(640px, root.width - 16px); height: min(420px, root.height - 16px); title: "全文検索";
            VerticalLayout {
                spacing: 8px; alignment: start;
                HorizontalLayout { spacing: 8px;
                    LineEdit { width: min(420px, parent.width - 90px); text <=> root.search-query; placeholder-text: "検索語（リテラル部分一致）"; accepted => { root.do-search(); } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "検索"; primary: true; clicked => { root.do-search(); } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.show-search = false; } }
                }
                Text { text: "生Markdownを対象に最大200件表示します。クリックで章を開いて一致箇所を選択します。"; font-size: 11px; color: root.sub-fg; wrap: word-wrap; }
                ScrollView { VerticalLayout { alignment: start; spacing: 4px;
                    for h in root.search-results: Rectangle {
                        height: 34px; border-radius: 8px; background: ta-search.has-hover ? root.sel-bg : transparent;
                        ta-search :=TouchArea { clicked => { root.search-activated(h.file, h.matched, h.offset, h.end-offset); } mouse-cursor: pointer; }
                        Text { x: 8px; width: parent.width - 16px; text: h.title + " L" + h.line + ": " + h.excerpt; font-size: 12px; vertical-alignment: center; color: root.main-fg; overflow: elide; }
                    }
                } }
            }
        }

        if root.show-history: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(640px, root.width - 16px); height: min(460px, root.height - 16px); title: "自動バックアップ履歴";
            VerticalLayout {
                spacing: 8px; alignment: start;
                Text { text: "章の上書き保存の際に直前の内容が自動保存されます（章ごとに最大20世代）。"; font-size: 11px; color: root.sub-fg; wrap: word-wrap; }
                ScrollView { height: 150px; VerticalLayout { alignment: start; spacing: 4px;
                    for h in root.histories: Rectangle {
                        height: 30px; border-radius: 8px; background: ta-hist.has-hover ? root.sel-bg : transparent;
                        ta-hist :=TouchArea { clicked => { root.history-activated(h.id, h.file); } mouse-cursor: pointer; }
                        Text { x: 8px; width: parent.width - 16px; text: h.created + "  " + h.file; font-size: 12px; vertical-alignment: center; color: root.main-fg; overflow: elide; }
                    }
                } }
                TextEdit { height: 130px; text: root.history-preview; read-only: true; font-size: 12px; }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.show-history = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: root.history-armed ? "本当に復元する（可逆）" : "この内容に復元"; danger: true; clicked => { root.restore-history(); } }
                }
            }
        }

        if root.show-create-project: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); title: "プロジェクトを作成";
            VerticalLayout {
                spacing: 8px; alignment: start;
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "タイトル"; } LineEdit { width: 300px; text <=> root.new-proj-title; } }
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "著者"; } LineEdit { width: 300px; text <=> root.new-proj-author; } }
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "フォルダ"; } LineEdit { width: 260px; text <=> root.new-proj-folder; placeholder-text: "作成先フォルダ"; } FlatButton { dark-mode: root.dark; theme: root.theme; text: "選択"; clicked => { root.pick-project-folder(); } } }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.show-create-project = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "作成して開く"; primary: true; clicked => { root.create-project(); } }
                }
            }
        }

        if root.show-new-chapter: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(420px, root.width - 16px); height: 170px; title: "章を作成";
            VerticalLayout {
                spacing: 8px; alignment: start;
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "章タイトル"; } LineEdit { width: 240px; text <=> root.new-chapter-title; placeholder-text: "第一章 など"; accepted => { root.create-chapter-confirmed(); } } }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.show-new-chapter = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "作成"; primary: true; clicked => { root.create-chapter-confirmed(); } }
                }
            }
        }

        if root.show-ruby: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(420px, root.width - 16px); height: 180px; title: "ルビを付ける";
            VerticalLayout {
                spacing: 8px; alignment: start;
                Text { text: "選択範囲（なければカーソル周辺の単語）にルビを付けます。"; font-size: 12px; wrap: word-wrap; }
                HorizontalLayout { spacing: 8px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "ルビ"; } LineEdit { width: 220px; text <=> root.ruby-text; placeholder-text: "ルビの読み"; accepted => { root.apply-ruby(); } } }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "キャンセル"; clicked => { root.show-ruby = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "付ける"; primary: true; clicked => { root.apply-ruby(); } }
                }
            }
        }

        if root.show-sync: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(680px, root.width - 16px); height: min(480px, root.height - 16px); title: "フォルダ同期";
            VerticalLayout {
                spacing: 8px; alignment: start;
                HorizontalLayout { spacing: 8px; LineEdit { width: 400px; text <=> root.sync-folder-text; placeholder-text: "同期先フォルダ（プロジェクト外部）"; } FlatButton { dark-mode: root.dark; theme: root.theme; text: "選択"; clicked => { root.pick-sync-folder(); } } }
                Text { text: root.sync-info; font-size: 12px; wrap: word-wrap; }
                Text { text: ".novel/ は同期対象外です。内容が異なり同期先の方が新しいファイルは競合として表示されます。"; font-size: 11px; color: root.sub-fg; wrap: word-wrap; }
                ScrollView { VerticalLayout { alignment: start; spacing: 4px;
                    for r in root.sync-rows: HorizontalLayout { spacing: 6px;
                        Text { width: 300px; text: r.rel; font-size: 12px; vertical-alignment: center; }
                        Text { width: 180px; text: r.msg; font-size: 11px; vertical-alignment: center; color: r.conflict ? #b45309 : root.main-fg; }
                        if r.conflict: FlatButton { dark-mode: root.dark; theme: root.theme; text: "ローカル優先"; clicked => { root.sync-choice(r.rel, true); } }
                        if r.conflict: FlatButton { dark-mode: root.dark; theme: root.theme; text: "同期先を取り込む"; clicked => { root.sync-choice(r.rel, false); } }
                    }
                } }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.show-sync = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "同期を実行"; primary: true; clicked => { root.sync-execute(); } }
                }
            }
        }

        if root.show-plot-enable: PopupPanel { dark-mode: root.dark; theme: root.theme;
            x: (root.width - self.width) / 2; y: max(8px, (root.height - self.height) / 2); width: min(460px, root.width - 16px); height: 200px; title: "プロットボードを有効化しますか？";
            VerticalLayout {
                spacing: 8px; alignment: start;
                Text { text: "プロット機能（章立て・シーン・キャラクター・伏線・相関図）はオプションです。有効化後もプロジェクトフォルダの plot/ 配下にJSONで保存され、無効化してもデータは消えません。"; font-size: 12px; wrap: word-wrap; }
                HorizontalLayout { spacing: 8px; alignment: end;
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "やめる"; clicked => { root.show-plot-enable = false; } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "有効化する"; primary: true; clicked => { root.enable-plot(); } }
                }
            }
        }

    }

    export component IdeaWindow inherits Window {
        title: "アイデアボード";
        min-width: 820px; min-height: 560px;
        preferred-width: 900px; preferred-height: 620px;
        background: canvas-bg;

        in-out property <bool> dark: false;
        in-out property <int> theme: 0;
        in-out property <[IdeaRow]> ideas;
        in-out property <string> idea-text: "";
        in-out property <string> idea-category: "キャラ";
        in-out property <string> idea-tags: "";
        in-out property <string> sel-idea-id: "";
        in-out property <string> idea-info: "";
        in-out property <string> filter-category: "すべて";
        in-out property <string> filter-status: "すべて";
        in-out property <string> filter-tag: "";
        in-out property <string> filter-keyword: "";

        callback idea-activated(string);
        callback idea-add;
        callback idea-save;
        callback idea-delete;
        callback random-prompt;
        callback promote-idea;
        callback apply-filter;
        callback close-window;

        property <brush> canvas-bg: theme == 1 ? (dark ? #171717 : #eeeeee) : theme == 2 ? (dark ? #141d31 : #e6ebf2) : theme == 3 ? (dark ? #182219 : #e8eee3) : theme == 4 ? (dark ? #241a1b : #f9ebe8) : (dark ? #171412 : #f1efe9);
        property <brush> panel-bg: theme == 1 ? (dark ? #262626 : #f5f5f5) : theme == 2 ? (dark ? #1f2a44 : #eef1f6) : theme == 3 ? (dark ? #26352a : #f2f5ef) : theme == 4 ? (dark ? #3a2628 : #fdf3f2) : (dark ? #292524 : #f7f6f3);
        property <brush> sheet-bg: dark ? (theme == 1 ? #262626 : theme == 2 ? #1f2a44 : theme == 3 ? #26352a : theme == 4 ? #3a2628 : #292524) : #ffffff;
        property <brush> sel-bg: theme == 1 ? (dark ? #333333 : #e5e5e5) : theme == 2 ? (dark ? #31435f : #dbe6f7) : theme == 3 ? (dark ? #33473a : #ddebd6) : theme == 4 ? (dark ? #4d3238 : #f7dde0) : (dark ? #44403c : #e7e5df);
        property <brush> border-line: theme == 1 ? (dark ? #404040 : #e5e5e5) : theme == 2 ? (dark ? #334158 : #d5dce8) : theme == 3 ? (dark ? #3d5244 : #d8e2d2) : theme == 4 ? (dark ? #573b3d : #f0d9d4) : (dark ? #44403c : #e7e5e4);
        property <brush> accent: theme == 1 ? (dark ? #e5e5e5 : #171717) : theme == 2 ? (dark ? #7d9bdb : #2b4c9b) : theme == 3 ? (dark ? #8fc07f : #3f6b3a) : theme == 4 ? (dark ? #e88ca0 : #c24b5f) : #b23b2e;
        property <brush> accent-fg: theme == 1 ? (dark ? #171717 : #ffffff) : theme == 2 ? (dark ? #141d31 : #ffffff) : theme == 3 ? (dark ? #182219 : #ffffff) : theme == 4 ? (dark ? #241a1b : #ffffff) : #ffffff;
        property <brush> main-fg: theme == 1 ? (dark ? #e5e5e5 : #171717) : theme == 2 ? (dark ? #dbe4f3 : #1e2a3a) : theme == 3 ? (dark ? #dce8dc : #22301f) : theme == 4 ? (dark ? #f3e0dc : #3d2521) : (dark ? #e7e5e4 : #292524);
        property <brush> sub-fg: theme == 1 ? (dark ? #a3a3a3 : #737373) : theme == 2 ? (dark ? #93a5c4 : #5b6b82) : theme == 3 ? (dark ? #9db8a4 : #5f7263) : theme == 4 ? (dark ? #c4a09a : #96706a) : (dark ? #a8a29e : #78716c);

        VerticalLayout {
            Rectangle {
                height: 44px; background: panel-bg;
                HorizontalLayout {
                    padding: 6px; spacing: 6px; alignment: start;
                    Text { text: "アイデアボード"; font-weight: 700; color: main-fg; font-size: 15px; vertical-alignment: center; }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "ランダムプロンプト"; clicked => { root.random-prompt(); } }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "閉じる"; clicked => { root.close-window(); } }
                }
            }
            HorizontalLayout {
                padding: 10px; spacing: 10px;
                VerticalLayout {
                    width: 400px; spacing: 6px;
                    HorizontalLayout { spacing: 4px;
                        ComboBox { width: 110px; model: ["すべて", "キャラ", "プロット", "設定", "セリフ", "世界観"]; current-value <=> root.filter-category; selected => { root.apply-filter(); } }
                        ComboBox { width: 110px; model: ["すべて", "未処理", "執筆中", "昇格済み"]; current-value <=> root.filter-status; selected => { root.apply-filter(); } }
                    }
                    HorizontalLayout { spacing: 4px;
                        LineEdit { width: 150px; text <=> root.filter-tag; placeholder-text: "タグ完全一致"; edited => { root.apply-filter(); } }
                        LineEdit { width: 150px; text <=> root.filter-keyword; placeholder-text: "本文キーワード"; edited => { root.apply-filter(); } }
                    }
                    ScrollView { VerticalLayout { alignment: start; spacing: 4px;
                        for i in root.ideas: Rectangle { height: 52px; border-radius: 8px; background: root.sel-idea-id == i.id ? root.sel-bg : sheet-bg;
                            ta := TouchArea { clicked => { root.idea-activated(i.id); } mouse-cursor: pointer; }
                            VerticalLayout { padding: 6px; spacing: 2px;
                                Text { text: i.text; font-size: 12px; color: root.main-fg; wrap: word-wrap; }
                                Text { text: i.category + " / " + i.status + (i.tags == "" ? "" : " / " + i.tags); font-size: 11px; color: root.sub-fg; }
                            }
                        }
                    } }
                }
                VerticalLayout {
                    spacing: 6px; alignment: start;
                    Text { text: "本文"; font-size: 12px; color: main-fg; }
                    TextEdit { height: 180px; text <=> root.idea-text; font-size: 13px; wrap: word-wrap; }
                    HorizontalLayout { spacing: 6px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "カテゴリ"; } ComboBox { width: 180px; model: ["キャラ", "プロット", "設定", "セリフ", "世界観"]; current-value <=> root.idea-category; } }
                    HorizontalLayout { spacing: 6px; FieldLabel { dark-mode: root.dark; theme: root.theme; label: "タグ"; } LineEdit { width: 300px; text <=> root.idea-tags; placeholder-text: "、区切り"; } }
                    HorizontalLayout { spacing: 6px;
                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "新規追加"; primary: true; clicked => { root.idea-add(); } }
                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "保存"; clicked => { root.idea-save(); } }
                        FlatButton { dark-mode: root.dark; theme: root.theme; text: "削除"; danger: true; clicked => { root.idea-delete(); } }
                    }
                    FlatButton { dark-mode: root.dark; theme: root.theme; text: "章へ昇格させる"; clicked => { root.promote-idea(); } }
                    Text { text: root.idea-info; font-size: 12px; color: sub-fg; wrap: word-wrap; }
                    Text { text: "昇格: 本文1行目からタイトル（先頭20字）を導出し、章を作成して状態を昇格済みにします。"; font-size: 11px; color: sub-fg; wrap: word-wrap; }
                }
            }
        }
    }
}

// ================= Rust glue =================
use novel_writer::models::*;
use novel_writer::storage;
use novel_writer::text_tools as tt;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn alert(title: &str, msg: &str) {
    let _ = rfd::MessageDialog::new().set_level(rfd::MessageLevel::Info).set_title(title).set_description(msg).show();
}
fn confirm(title: &str, msg: &str) -> bool {
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title(title).set_description(msg).set_buttons(rfd::MessageButtons::OkCancel).show() == rfd::MessageDialogResult::Ok
}

#[derive(Default)]
struct State {
    quick_file: Option<PathBuf>,
    project_root: Option<PathBuf>,
    project: Option<ProjectMeta>,
    chapters: Vec<ChapterFile>,
    current_file: Option<String>,
    editor: String,
    saved: String,
    last_saved: String,
    cursor_char: usize,
    settings: AppSettings,
    goal: usize,
    vertical: bool,
    focus: bool,
    plot: PlotData,
    ideas: Vec<IdeaCard>,
    idea_filter_category: String,
    idea_filter_status: String,
    idea_filter_tag: String,
    idea_filter_keyword: String,
    search_hits: Vec<tt::SearchHit>,
    history: Vec<HistoryEntry>,
    selected_history: Option<HistoryEntry>,
    promote_pending: Option<String>,
    cand_chars: Vec<tt::CharacterCandidate>,
    cand_fore: Vec<tt::ForeshadowCandidate>,
    sync_plan: Vec<storage::SyncFile>,
    sync_choices: HashMap<String, bool>,
    sync_dir: String,
    status: String,
}

impl State {
    fn is_project(&self) -> bool { self.project_root.is_some() }
    fn dirty(&self) -> bool { self.editor != self.saved }
    fn save_target_name(&self) -> String {
        if let Some(p) = &self.quick_file { return p.to_string_lossy().to_string(); }
        if let (Some(root), Some(f)) = (&self.project_root, &self.current_file) { return root.join("chapters").join(f).to_string_lossy().to_string(); }
        String::new()
    }
}

fn diff_cursor(old: &str, new: &str) -> usize {
    let o: Vec<char> = old.chars().collect();
    let n: Vec<char> = new.chars().collect();
    let mut i = 0;
    while i < o.len() && i < n.len() && o[i] == n[i] { i += 1; }
    if n.len() > o.len() {
        // 挿入分を進める（末尾の共通部分は除く近似）
        let mut suffix = 0;
        while suffix < o.len() - i.min(o.len()) && suffix < n.len() - i && o[o.len() - 1 - suffix] == n[n.len() - 1 - suffix] { suffix += 1; }
        i + (n.len() - o.len())
    } else { i }
}

fn save_current(state: &mut State) -> Result<(), String> {
    if let Some(root) = state.project_root.clone() {
        if let Some(file) = state.current_file.clone() {
            storage::write_chapter(&root, &file, &state.editor).map_err(|e| e.to_string())?;
            state.saved = state.editor.clone();
            state.last_saved = tt::format_timestamp(tt::now_unix());
            state.chapters = storage::list_chapter_files(&root);
            let mut msg = "保存しました".to_string();
            if let Some(meta) = &mut state.project {
                if let Err(e) = storage::save_project(&root, meta) { msg = format!("章は保存しましたが、プロジェクト情報の保存に失敗しました: {e}"); }
            }
            state.status = msg;
            return Ok(());
        }
        return Err("保存する章がありません。章を作成してください。".into());
    }
    if let Some(p) = &state.quick_file.clone() {
        storage::write_single_file(p, &state.editor).map_err(|e| e.to_string())?;
        state.saved = state.editor.clone();
        state.last_saved = tt::format_timestamp(tt::now_unix());
        state.status = "保存しました".into();
        return Ok(());
    }
    Err("保存先がありません。Quick Writeを開くか、プロジェクトを作成してください。".into())
}

fn goal_info(state: &State) -> String {
    if state.goal == 0 { return String::new(); }
    let c = tt::count_chars(&state.editor);
    if c >= state.goal { format!("目標達成 {}字超過", c - state.goal) } else { format!("あと{}字 / {}%", state.goal - c, (c * 100).checked_div(state.goal).unwrap_or(0)) }
}

fn refresh_status(ui: &MainWindow, state: &State) {
    ui.set_dirty(state.dirty());
    ui.set_char_count(tt::count_chars(&state.editor) as i32);
    ui.set_goal_info(goal_info(state).into());
    ui.set_goal_input(if state.goal == 0 { String::new() } else { state.goal.to_string() }.into());
    ui.set_last_saved_text(if state.last_saved.is_empty() { String::new() } else { format!("最終保存 {}", state.last_saved) }.into());
    ui.set_status_text(state.status.clone().into());
    let document_title = if let Some(file) = &state.current_file {
        state.chapters.iter().find(|c| &c.file_name == file).map(|c| c.title.clone()).unwrap_or_else(|| file.clone())
    } else if let Some(path) = &state.quick_file {
        path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_else(|| "無題.md".into())
    } else if let Some(project) = &state.project {
        project.title.clone()
    } else { "新規文書".into() };
    ui.set_document_title(document_title.into());
    ui.set_editor_font_size(tt::editor_font_size(state.settings.scale_level));
    ui.set_scale_text(format!("{}%", tt::scale_percent(state.settings.scale_level)).into());
    ui.set_ui_scale(tt::scale_at(state.settings.scale_level) as f32);
    ui.set_vertical_text(tt::to_vertical_preview(&state.editor).into());
    ui.set_preset_text(tt::preset_name_for_scale(state.settings.scale_level).into());
    ui.set_theme(state.settings.theme.min(4) as i32);
    let title = if let Some(m) = &state.project {
        if m.title.is_empty() { "Novel Writer".to_string() } else { format!("{} - Novel Writer", m.title) }
    } else if let Some(p) = &state.quick_file {
        format!("{} - Novel Writer", p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "無題".into()))
    } else { "Novel Writer".into() };
    ui.set_app_title(title.into());
}

fn chapter_rows(state: &State) -> Vec<ChapterRow> {
    state.chapters.iter().map(|c| ChapterRow { file: c.file_name.clone().into(), title: c.title.clone().into() }).collect()
}

fn refresh_main(ui: &MainWindow, state: &State) {
    ui.set_is_project(state.is_project());
    ui.set_plot_enabled(state.settings.plot_enabled);
    ui.set_dark(state.settings.dark.unwrap_or(false));
    ui.set_theme(state.settings.theme.min(4) as i32);
    ui.set_vertical_mode(state.vertical);
    ui.set_focus_mode(state.focus);
    if let Some(m) = &state.project {
        ui.set_project_title(m.title.clone().into());
        ui.set_project_author(m.author.clone().into());
    } else { ui.set_project_title("".into()); ui.set_project_author("".into()); }
    ui.set_project_path_text(state.project_root.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default().into());
    ui.set_chapters(slint::ModelRc::new(slint::VecModel::from(chapter_rows(state))));
    let profiles: Vec<ProfileRow> = state.settings.export_profiles.iter().map(|p| ProfileRow { name: p.name.clone().into(), format: p.format.clone().into() }).collect();
    ui.set_profiles(slint::ModelRc::new(slint::VecModel::from(profiles)));
    let hists: Vec<HistoryRow> = state.history.iter().map(|h| HistoryRow { id: h.id.clone().into(), file: h.chapter_file.clone().into(), created: h.created_at.clone().into() }).collect();
    ui.set_histories(slint::ModelRc::new(slint::VecModel::from(hists)));
    refresh_status(ui, state);
}

fn set_editor(ui: &MainWindow, state: &State) {
    ui.set_editor_text(state.editor.clone().into());
    ui.set_vertical_text(tt::to_vertical_preview(&state.editor).into());
}

fn load_plot_and_ideas(state: &mut State) {
    if let Some(root) = &state.project_root.clone() {
        state.plot = storage::load_plot_data(root);
        state.ideas = storage::load_ideas(root);
    }
}

fn refresh_plot(pui: &MainWindow, state: &State) {
    pui.set_dark(state.settings.dark.unwrap_or(false));
pui.set_theme(state.settings.theme.min(4) as i32);
    pui.set_plot_status(state.status.clone().into());
    pui.set_chapters(slint::ModelRc::new(slint::VecModel::from(chapter_rows(state))));
    let scenes: Vec<SceneRow> = state.plot.scenes.iter().map(|s| SceneRow { id: s.id.clone().into(), title: s.title.clone().into(), chapter: s.chapter_file.clone().into(), summary: s.summary.clone().into(), place: s.place.clone().into(), time: s.story_time.clone().into(), chars: s.characters.join("、").into() }).collect();
    pui.set_scenes(slint::ModelRc::new(slint::VecModel::from(scenes)));
    let chars: Vec<CharRow> = state.plot.characters.iter().map(|c| CharRow { id: c.id.clone().into(), name: c.name.clone().into(), role: c.role.clone().into(), desc: c.description.clone().into(), tags: c.tags.join("、").into(), chapters: c.appearance_chapters.join("、").into() }).collect();
    pui.set_characters(slint::ModelRc::new(slint::VecModel::from(chars)));
    let rels: Vec<RelRow> = state.plot.relationships.iter().map(|r| RelRow { id: r.id.clone().into(), from: r.from_character.clone().into(), to: r.to_character.clone().into(), label: r.label.clone().into() }).collect();
    pui.set_relationships(slint::ModelRc::new(slint::VecModel::from(rels)));
    let fores: Vec<ForeshadowRow> = state.plot.foreshadowing.iter().map(|f| ForeshadowRow { id: f.id.clone().into(), title: f.title.clone().into(), status: f.status.clone().into(), desc: f.description.clone().into(), planted: f.planted_chapter.clone().into(), resolved: f.resolved_chapter.clone().into(), tags: f.tags.join("、").into() }).collect();
    pui.set_foreshadowing(slint::ModelRc::new(slint::VecModel::from(fores)));
    // 円形配置の相関図
    let names: Vec<String> = state.plot.characters.iter().map(|c| c.name.clone()).collect();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let (cx, cy, r) = (260f32, 160f32, 105f32);
    for (i, n) in names.iter().enumerate() {
        let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * 2.0 * std::f32::consts::PI / (names.len().max(1) as f32);
        nodes.push(GraphNode { name: n.clone().into(), x: cx + r * ang.cos(), y: cy + r * ang.sin() });
    }
    for rel in &state.plot.relationships {
        if let (Some(a), Some(b)) = (names.iter().position(|n| n == &rel.from_character), names.iter().position(|n| n == &rel.to_character)) {
            edges.push(GraphEdge { x1: nodes[a].x, y1: nodes[a].y, x2: nodes[b].x, y2: nodes[b].y });
        }
    }
    pui.set_graph_nodes(slint::ModelRc::new(slint::VecModel::from(nodes)));
    pui.set_graph_edges(slint::ModelRc::new(slint::VecModel::from(edges)));
    let cc: Vec<CandidateRow> = state.cand_chars.iter().map(|c| CandidateRow { name: c.name.clone().into(), count: c.count as i32, reason: c.reason.clone().into(), chapters: c.chapters.join("、").into() }).collect();
    pui.set_cand_chars(slint::ModelRc::new(slint::VecModel::from(cc)));
    let cf: Vec<ForeshadowCandRow> = state.cand_fore.iter().map(|f| ForeshadowCandRow { text: f.text.clone().into(), chapter: f.chapter_file.clone().into(), kind: f.kind.clone().into() }).collect();
    pui.set_cand_fore(slint::ModelRc::new(slint::VecModel::from(cf)));
}

fn refresh_ideas(iui: &IdeaWindow, state: &State) {
    iui.set_dark(state.settings.dark.unwrap_or(false));
iui.set_theme(state.settings.theme.min(4) as i32);
    let filtered = tt::filter_ideas(&state.ideas, &state.idea_filter_category, &state.idea_filter_status, &state.idea_filter_tag, &state.idea_filter_keyword);
    let rows: Vec<IdeaRow> = filtered.iter().map(|i| IdeaRow { id: i.id.clone().into(), text: i.text.clone().into(), category: i.category.clone().into(), tags: i.tags.join("、").into(), status: i.status.clone().into() }).collect();
    iui.set_ideas(slint::ModelRc::new(slint::VecModel::from(rows)));
}

fn load_chapter_into(ui: &MainWindow, state: &mut State, file: &str) -> Result<(), String> {
    if state.dirty() && !confirm("保存しますか？", "変更内容を保存してから移動しますか？（キャンセルで中止）") { return Err("移動を中止しました".into()); }
    if state.dirty() { save_current(state)?; }
    let root = state.project_root.clone().ok_or("プロジェクトが開かれていません")?;
    let content = storage::read_chapter(&root, file).map_err(|e| e.to_string())?;
    state.current_file = Some(file.to_string());
    state.editor = content.clone();
    state.saved = content;
    state.cursor_char = 0;
    state.history = storage::list_history(&root);
    state.status = format!("開きました: {}", file);
    set_editor(ui, state);
    Ok(())
}

fn open_project_at(ui: &MainWindow, state: &mut State, path: &Path) {
    match storage::load_project(path) {
        None => {
            if state.dirty() {
                if !confirm("保存しますか？", "変更内容を保存してから進みますか？（キャンセルで中止）") { state.status = "プロジェクト作成は中止しました".into(); refresh_main(ui, state); return; }
                if let Err(e) = save_current(state) { state.status = format!("保存に失敗したため中止しました: {e}"); refresh_main(ui, state); return; }
            }
            ui.set_new_proj_folder(path.to_string_lossy().to_string().into());
            ui.set_show_create_project(true);
            state.status = "project.json が無いフォルダです。プロジェクト作成へ誘導しました。".into();
        }
        Some(meta) => {
            // 差し替え前に旧プロジェクト側で未保存分を処理する（失敗/キャンセル時は中止）
            if state.dirty() {
                if !confirm("保存しますか？", "変更内容を保存してから移動しますか？（キャンセルで中止）") { state.status = "プロジェクトを開くのは中止しました".into(); refresh_main(ui, state); return; }
                if let Err(e) = save_current(state) { state.status = format!("保存に失敗したため中止しました: {e}"); refresh_main(ui, state); return; }
            }
            if let Some(old_root) = state.project_root.clone() {
                let _ = storage::save_plot_data(&old_root, &state.plot);
                let _ = storage::save_ideas(&old_root, &state.ideas);
            }
            state.project_root = Some(path.to_path_buf());
            state.quick_file = None;
            state.project = Some(meta);
            state.chapters = storage::list_chapter_files(path);
            load_plot_and_ideas(state);
            state.settings.last_project_path = path.to_string_lossy().to_string();
            state.settings.last_mode = "project".into();
            tt::save_settings(&state.settings);
            let ws = WorkspaceState { last_project_path: state.settings.last_project_path.clone(), last_quick_write_path: state.settings.last_quick_write_path.clone(), last_mode: "project".into() };
            let _ = storage::save_workspace(path, &ws);
            if let Some(first) = state.chapters.first().map(|c| c.file_name.clone()) {
                let _ = load_chapter_into(ui, state, &first);
            } else {
                state.current_file = None;
                state.editor = String::new();
                state.saved = String::new();
                set_editor(ui, state);
            }
            state.history = storage::list_history(path);
            state.status = "プロジェクトを開きました".into();
        }
    }
    refresh_main(ui, state);
}

fn open_quick_at(ui: &MainWindow, state: &mut State, path: &Path) {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            alert("開けませんでした", &format!("ファイルを読み込めませんでした（文字コードがUTF-8でない可能性もあります）: {e}"));
            state.status = "ファイルを開けませんでした".into();
            refresh_main(ui, state);
            return;
        }
    };
    state.quick_file = Some(path.to_path_buf());
    state.project_root = None;
    state.project = None;
    state.chapters = Vec::new();
    state.current_file = None;
    state.editor = content.clone();
    state.saved = content;
    state.cursor_char = 0;
    state.settings.last_quick_write_path = path.to_string_lossy().to_string();
    state.settings.last_mode = "quick".into();
    tt::save_settings(&state.settings);
    state.status = "Quick Writeを開きました".into();
    set_editor(ui, state);
    refresh_main(ui, state);
}

fn collect_export_chapters(state: &State) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(root) = &state.project_root {
        for c in &state.chapters {
            let content = if state.current_file.as_deref() == Some(c.file_name.as_str()) { state.editor.clone() } else { storage::read_chapter(root, &c.file_name).unwrap_or_default() };
            out.push((c.file_name.clone(), content));
        }
    } else if let Some(p) = &state.quick_file {
        out.push((p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "無題.md".into()), state.editor.clone()));
    } else if !state.editor.is_empty() {
        out.push(("無題.md".to_string(), state.editor.clone()));
    }
    out
}

fn restart_save_timer(timer: &Rc<slint::Timer>, st: Rc<RefCell<State>>, is_plot: bool) {
    timer.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(800), move || {
        let s = st.borrow();
        if let Some(root) = &s.project_root {
            if is_plot { let _ = storage::save_plot_data(root, &s.plot); }
            else { let _ = storage::save_ideas(root, &s.ideas); }
        }
    });
}

fn project_chapter_contents(state: &State) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(root) = &state.project_root {
        for c in &state.chapters {
            let content = if state.current_file.as_deref() == Some(c.file_name.as_str()) { state.editor.clone() } else { storage::read_chapter(root, &c.file_name).unwrap_or_default() };
            out.push((c.file_name.clone(), content));
        }
    }
    out
}

fn setup_plot_callbacks(ui: &MainWindow, ui_weak: &slint::Weak<MainWindow>, state_rc: &Rc<RefCell<State>>, plot_timer: &Rc<slint::Timer>) {

    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_chapter_open(move |file| {
            if let Some(p) = uw.upgrade() {
                let mut s = st.borrow_mut();
                match load_chapter_into(&p, &mut s, &file.to_string()) { Ok(()) => {}, Err(e) => { s.status = e; } }
                refresh_main(&p, &s);
                p.invoke_focus_editor();
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_chapter_move(move |file, up| {
            let mut s = st.borrow_mut();
            if let Some(root) = s.project_root.clone() {
                let mut order: Vec<String> = s.chapters.iter().map(|c| c.file_name.clone()).collect();
                if let Some(pos) = order.iter().position(|f| f == file.as_str()) {
                    if up && pos > 0 { order.swap(pos, pos - 1); }
                    if !up && pos + 1 < order.len() { order.swap(pos, pos + 1); }
                    match storage::reorder_chapters(&root, &order) {
                        Ok(mapping) => {
                            if let Some(cur) = s.current_file.clone() {
                                if let Some((_, new_name)) = mapping.iter().find(|(old, _)| *old == cur) { s.current_file = Some(new_name.clone()); }
                            }
                            s.chapters = storage::list_chapter_files(&root); s.plot = storage::load_plot_data(&root); s.status = "章を並び替えました".into();
                        }
                        Err(e) => { s.status = format!("並び替え失敗: {}", e); }
                    }
                }
            }
            if let Some(p) = uw.upgrade() { refresh_main(&p, &s); refresh_plot(&p, &s); }
        });
    }
    macro_rules! plot_refresh { ($uw:expr, $st:expr) => {{ if let Some(p) = $uw.upgrade() { refresh_plot(&p, &$st.borrow()); } }} }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone();
        ui.on_scene_activated(move |id| {
            if let Some(p) = uw.upgrade() {
                let s = st.borrow();
                let cur_id = p.get_sel_scene_id().to_string();
                if !cur_id.is_empty() && cur_id != id.as_str() {
                    if let Some(cur) = s.plot.scenes.iter().find(|x| x.id == cur_id) {
                        let dirty = p.get_scene_title().to_string() != cur.title || p.get_scene_chapter().to_string() != cur.chapter_file || p.get_scene_summary().to_string() != cur.summary || p.get_scene_place().to_string() != cur.place || p.get_scene_time().to_string() != cur.story_time || tt::split_tags(&p.get_scene_chars().to_string()) != cur.characters;
                        if dirty && !confirm("破棄しますか？", "未保存の編集を破棄して別項目を開きますか？") { return; }
                    }
                }
                if let Some(sc) = s.plot.scenes.iter().find(|x| x.id == id.as_str()) {
                    p.set_sel_scene_id(sc.id.clone().into()); p.set_scene_title(sc.title.clone().into());
                    p.set_scene_chapter(sc.chapter_file.clone().into()); p.set_scene_summary(sc.summary.clone().into());
                    p.set_scene_place(sc.place.clone().into()); p.set_scene_time(sc.story_time.clone().into());
                    p.set_scene_chars(sc.characters.join("、").into());
                }
            }
        });
        let _ = &timer;
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_scene_add(move || {
            let mut s = st.borrow_mut();
            if let Some(p) = uw.upgrade() {
                if p.get_scene_title().trim().is_empty() { alert("シーン追加", "タイトルを入力してください"); drop(s); return; }
                s.plot.scenes.push(Scene { id: tt::new_id("scene-"), title: p.get_scene_title().to_string(), chapter_file: p.get_scene_chapter().to_string(), summary: p.get_scene_summary().to_string(), place: p.get_scene_place().to_string(), story_time: p.get_scene_time().to_string(), characters: tt::split_tags(&p.get_scene_chars().to_string()) });
                s.status = "シーンを追加しました".into(); p.set_plot_status(s.status.clone().into());
                p.set_adding_scene(false);
                p.set_sel_scene_id("".into()); p.set_scene_title("".into()); p.set_scene_chapter("".into()); p.set_scene_summary("".into()); p.set_scene_place("".into()); p.set_scene_time("".into()); p.set_scene_chars("".into());
            }
            drop(s);
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_scene_save(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_scene_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(sc) = s.plot.scenes.iter_mut().find(|x| x.id == id) {
                    sc.title = p.get_scene_title().to_string(); sc.chapter_file = p.get_scene_chapter().to_string();
                    sc.summary = p.get_scene_summary().to_string(); sc.place = p.get_scene_place().to_string();
                    sc.story_time = p.get_scene_time().to_string(); sc.characters = tt::split_tags(&p.get_scene_chars().to_string());
                }
                s.status = "シーンを保存しました".into();
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_scene_delete(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_scene_id().to_string();
                { let mut s = st.borrow_mut(); s.plot.scenes.retain(|x| x.id != id); s.status = "シーンを削除しました".into(); }
                p.set_sel_scene_id("".into());
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_char_activated(move |id| {
            if let Some(p) = uw.upgrade() {
                let s = st.borrow();
                let cur_id = p.get_sel_char_id().to_string();
                if !cur_id.is_empty() && cur_id != id.as_str() {
                    if let Some(cur) = s.plot.characters.iter().find(|x| x.id == cur_id) {
                        let stored_role = if cur.role.is_empty() { "その他" } else { cur.role.as_str() };
                        let dirty = p.get_char_name().to_string() != cur.name || p.get_char_role().to_string() != stored_role || p.get_char_desc().to_string() != cur.description || tt::split_tags(&p.get_char_tags().to_string()) != cur.tags || tt::split_tags(&p.get_char_chapters().to_string()) != cur.appearance_chapters;
                        if dirty && !confirm("破棄しますか？", "未保存の編集を破棄して別項目を開きますか？") { return; }
                    }
                }
                if let Some(c) = s.plot.characters.iter().find(|x| x.id == id.as_str()) {
                    p.set_sel_char_id(c.id.clone().into()); p.set_char_name(c.name.clone().into());
                    p.set_char_role(if c.role.is_empty() { "その他".into() } else { c.role.clone() }.into());
                    p.set_char_desc(c.description.clone().into()); p.set_char_tags(c.tags.join("、").into());
                    p.set_char_chapters(c.appearance_chapters.join("、").into());
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_char_add(move || {
            if let Some(p) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if p.get_char_name().trim().is_empty() { alert("キャラ追加", "キャラ名を入力してください"); s.status = "キャラ名を入力してください".into(); }
                else {
                    s.plot.characters.push(Character { id: tt::new_id("char-"), name: p.get_char_name().to_string(), role: p.get_char_role().to_string(), description: p.get_char_desc().to_string(), tags: tt::split_tags(&p.get_char_tags().to_string()), appearance_chapters: tt::split_tags(&p.get_char_chapters().to_string()) });
                    s.status = "キャラクターを追加しました".into();
                    p.set_plot_status(s.status.clone().into());
                    p.set_adding_char(false);
                    p.set_sel_char_id("".into()); p.set_char_name("".into()); p.set_char_desc("".into()); p.set_char_tags("".into()); p.set_char_chapters("".into());
                }
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_char_save(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_char_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(c) = s.plot.characters.iter_mut().find(|x| x.id == id) {
                    c.name = p.get_char_name().to_string(); c.role = p.get_char_role().to_string();
                    c.description = p.get_char_desc().to_string(); c.tags = tt::split_tags(&p.get_char_tags().to_string());
                    c.appearance_chapters = tt::split_tags(&p.get_char_chapters().to_string());
                }
                s.status = "キャラクターを保存しました".into();
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_char_delete(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_char_id().to_string();
                let mut s = st.borrow_mut();
                let name = s.plot.characters.iter().find(|c| c.id == id).map(|c| c.name.clone()).unwrap_or_default();
                s.plot.characters.retain(|c| c.id != id);
                if !name.is_empty() {
                    s.plot.relationships.retain(|r| r.from_character != name && r.to_character != name);
                    for sc in &mut s.plot.scenes { sc.characters.retain(|n| n != &name); }
                }
                s.status = "キャラクターを削除しました（関係とシーン参照も除去）".into();
                p.set_sel_char_id("".into());
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_rel_add(move || {
            if let Some(p) = uw.upgrade() {
                let from = p.get_rel_from().to_string(); let to = p.get_rel_to().to_string();
                let mut s = st.borrow_mut();
                if from.trim().is_empty() || to.trim().is_empty() { alert("関係の追加", "関係の両方のキャラを入力してください"); s.status = "関係の両方のキャラを入力してください".into(); }
                else { s.plot.relationships.push(Relationship { id: tt::new_id("rel-"), from_character: from, to_character: to, label: p.get_rel_label().to_string() }); s.status = "関係を追加しました".into(); }
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_rel_delete(move |id| {
            { let mut s = st.borrow_mut(); s.plot.relationships.retain(|r| r.id != id.as_str()); s.status = "関係を削除しました".into(); }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_fore_activated(move |id| {
            if let Some(p) = uw.upgrade() {
                let s = st.borrow();
                let cur_id = p.get_sel_fore_id().to_string();
                if !cur_id.is_empty() && cur_id != id.as_str() {
                    if let Some(cur) = s.plot.foreshadowing.iter().find(|x| x.id == cur_id) {
                        let dirty = p.get_fore_title().to_string() != cur.title || p.get_fore_status().to_string() != cur.status || p.get_fore_desc().to_string() != cur.description || p.get_fore_planted().to_string() != cur.planted_chapter || p.get_fore_resolved().to_string() != cur.resolved_chapter || tt::split_tags(&p.get_fore_tags().to_string()) != cur.tags;
                        if dirty && !confirm("破棄しますか？", "未保存の編集を破棄して別項目を開きますか？") { return; }
                    }
                }
                if let Some(f) = s.plot.foreshadowing.iter().find(|x| x.id == id.as_str()) {
                    p.set_sel_fore_id(f.id.clone().into()); p.set_fore_title(f.title.clone().into());
                    p.set_fore_status(f.status.clone().into()); p.set_fore_desc(f.description.clone().into());
                    p.set_fore_planted(f.planted_chapter.clone().into()); p.set_fore_resolved(f.resolved_chapter.clone().into());
                    p.set_fore_tags(f.tags.join("、").into());
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_fore_add(move || {
            if let Some(p) = uw.upgrade() {
                if p.get_fore_title().trim().is_empty() { alert("伏線の追加", "タイトルを入力してください"); return; }
                let mut s = st.borrow_mut();
                s.plot.foreshadowing.push(Foreshadowing { id: tt::new_id("fore-"), title: p.get_fore_title().to_string(), description: p.get_fore_desc().to_string(), status: p.get_fore_status().to_string(), planted_chapter: p.get_fore_planted().to_string(), resolved_chapter: p.get_fore_resolved().to_string(), tags: tt::split_tags(&p.get_fore_tags().to_string()) });
                s.status = "伏線を追加しました".into();
                p.set_plot_status(s.status.clone().into());
                p.set_adding_fore(false);
                p.set_sel_fore_id("".into()); p.set_fore_title("".into()); p.set_fore_desc("".into()); p.set_fore_planted("".into()); p.set_fore_resolved("".into()); p.set_fore_tags("".into());
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_fore_save(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_fore_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(f) = s.plot.foreshadowing.iter_mut().find(|x| x.id == id) {
                    f.title = p.get_fore_title().to_string(); f.description = p.get_fore_desc().to_string();
                    f.status = p.get_fore_status().to_string(); f.planted_chapter = p.get_fore_planted().to_string();
                    f.resolved_chapter = p.get_fore_resolved().to_string(); f.tags = tt::split_tags(&p.get_fore_tags().to_string());
                }
                s.status = "伏線を保存しました".into();
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_fore_delete(move || {
            if let Some(p) = uw.upgrade() {
                let id = p.get_sel_fore_id().to_string();
                { let mut s = st.borrow_mut(); s.plot.foreshadowing.retain(|f| f.id != id); s.status = "伏線を削除しました".into(); }
                p.set_sel_fore_id("".into());
            }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_generate_candidates(move || {
            { let mut s = st.borrow_mut(); let chapters = project_chapter_contents(&s); s.cand_chars = tt::generate_character_candidates(&chapters); s.cand_fore = tt::generate_foreshadow_candidates(&chapters); s.status = format!("キャラ候補{}件 / 伏線候補{}件", s.cand_chars.len(), s.cand_fore.len()); }
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_approve_char(move |name| {
            { let mut s = st.borrow_mut();
              if let Some(pos) = s.cand_chars.iter().position(|c| c.name == name.as_str()) {
                  let cand = s.cand_chars.remove(pos);
                  s.plot.characters.push(Character { id: tt::new_id("char-"), name: cand.name, role: "その他".into(), description: String::new(), tags: vec![], appearance_chapters: cand.chapters });
                  s.status = "キャラ候補を承認して追加しました".into();
              } }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_generate_scenes(move || {
            { let mut s = st.borrow_mut(); let chapters = project_chapter_contents(&s); let new_scenes = tt::generate_scenes_for_unregistered(&chapters, &s.plot.scenes); let n = new_scenes.len(); s.plot.scenes.extend(new_scenes); s.status = format!("シーンを{}件自動生成しました", n); }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_approve_fore(move |text, chapter| {
            { let mut s = st.borrow_mut();
              s.plot.foreshadowing.push(Foreshadowing { id: tt::new_id("fore-"), title: text.chars().take(40).collect(), description: text.to_string(), status: "未回収".into(), planted_chapter: chapter.to_string(), resolved_chapter: String::new(), tags: vec![] });
              s.cand_fore.retain(|c| c.text != text.as_str());
              s.status = "伏線候補を承認して追加しました".into(); }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = plot_timer.clone(); let st2 = state_rc.clone();
        ui.on_apply_template(move |name| {
            { let mut s = st.borrow_mut(); let mut scenes = tt::template_scenes(&name.to_string()); let n = scenes.len(); s.plot.scenes.append(&mut scenes); s.status = format!("テンプレート「{}」を{}件適用しました", name, n); }
            restart_save_timer(&timer, st2.clone(), true);
            plot_refresh!(uw, st);
        });
    }
    {
        let uw = ui_weak.clone(); let st = state_rc.clone();
        ui.on_close_window(move || {
            { let s = st.borrow(); if let Some(root) = &s.project_root { let _ = storage::save_plot_data(root, &s.plot); } }
            if let Some(p) = uw.upgrade() { p.set_show_plot_board(false); p.invoke_focus_editor(); }
        });
    }

}


fn open_plot_board(ui: &MainWindow, state: &State) {
    refresh_plot(ui, state);
    let scale = ui.window().scale_factor().max(0.1) as f64;
    let size = ui.window().size();
    let lw = size.width as f64 / scale;
    let lh = size.height as f64 / scale;
    if lw < 1100.0 || lh < 620.0 {
        ui.window().set_size(slint::LogicalSize::new(lw.max(1100.0) as f32, lh.max(620.0) as f32));
    }
    ui.set_show_plot_board(true);
    ui.invoke_focus_plot_board();
}

fn ensure_idea_window(state_rc: &Rc<RefCell<State>>, holder: &Rc<RefCell<Option<IdeaWindow>>>, idea_timer: &Rc<slint::Timer>, dark: bool) {
    if holder.borrow().is_some() {
        if let Some(w) = holder.borrow().as_ref() { { let s = state_rc.borrow(); refresh_ideas(w, &s); } let _ = w.show(); }
        return;
    }
    let _ = dark;
    let iui = match IdeaWindow::new() { Ok(w) => w, Err(e) => { eprintln!("IdeaWindowの作成に失敗しました: {e}"); std::process::exit(1); } };
    let iweak = iui.as_weak();
    {
        let st = state_rc.clone(); let iw = iweak.clone();
        iui.on_idea_activated(move |id| {
            if let Some(w) = iw.upgrade() {
                let s = st.borrow();
                let cur_id = w.get_sel_idea_id().to_string();
                if !cur_id.is_empty() && cur_id != id.as_str() {
                    if let Some(cur) = s.ideas.iter().find(|x| x.id == cur_id) {
                        let dirty = w.get_idea_text().to_string() != cur.text || w.get_idea_category().to_string() != cur.category || tt::split_tags(&w.get_idea_tags().to_string()) != cur.tags;
                        if dirty && !confirm("破棄しますか？", "未保存の編集を破棄して別項目を開きますか？") { return; }
                    }
                }
                if let Some(i) = s.ideas.iter().find(|x| x.id == id.as_str()) {
                    w.set_sel_idea_id(i.id.clone().into()); w.set_idea_text(i.text.clone().into());
                    w.set_idea_category(i.category.clone().into()); w.set_idea_tags(i.tags.join("、").into());
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let iw = iweak.clone(); let timer = idea_timer.clone(); let st2 = state_rc.clone();
        iui.on_idea_add(move || {
            if let Some(w) = iw.upgrade() {
                let mut s = st.borrow_mut();
                if w.get_idea_text().trim().is_empty() { s.status = "本文を入力してください".into(); }
                else {
                    let id = tt::new_id("idea-");
                    s.ideas.push(IdeaCard { id: id.clone(), text: w.get_idea_text().to_string(), category: w.get_idea_category().to_string(), tags: tt::split_tags(&w.get_idea_tags().to_string()), status: "未処理".into(), created_at: tt::format_timestamp(tt::now_unix()) });
                    w.set_sel_idea_id(id.into()); s.status = "アイデアを追加しました".into();
                }
                w.set_idea_info(s.status.clone().into());
            }
            restart_save_timer(&timer, st2.clone(), false);
            if let Some(w) = iw.upgrade() { let s = st.borrow(); refresh_ideas(&w, &s); }
        });
    }
    {
        let st = state_rc.clone(); let iw = iweak.clone(); let timer = idea_timer.clone(); let st2 = state_rc.clone();
        iui.on_idea_save(move || {
            if let Some(w) = iw.upgrade() {
                let id = w.get_sel_idea_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(i) = s.ideas.iter_mut().find(|x| x.id == id) {
                    i.text = w.get_idea_text().to_string(); i.category = w.get_idea_category().to_string(); i.tags = tt::split_tags(&w.get_idea_tags().to_string());
                }
                s.status = "アイデアを保存しました".into(); w.set_idea_info(s.status.clone().into());
            }
            restart_save_timer(&timer, st2.clone(), false);
            if let Some(w) = iw.upgrade() { let s = st.borrow(); refresh_ideas(&w, &s); }
        });
    }
    {
        let st = state_rc.clone(); let iw = iweak.clone(); let timer = idea_timer.clone(); let st2 = state_rc.clone();
        iui.on_idea_delete(move || {
            if let Some(w) = iw.upgrade() {
                let id = w.get_sel_idea_id().to_string();
                { let mut s = st.borrow_mut(); s.ideas.retain(|i| i.id != id); s.status = "アイデアを削除しました".into(); w.set_idea_info(s.status.clone().into()); }
                w.set_sel_idea_id("".into());
            }
            restart_save_timer(&timer, st2.clone(), false);
            if let Some(w) = iw.upgrade() { let s = st.borrow(); refresh_ideas(&w, &s); }
        });
    }
    {
        let iw = iweak.clone();
        iui.on_random_prompt(move || {
            if let Some(w) = iw.upgrade() {
                let seed = tt::now_millis() as u64 ^ 0x9e3779b97f4a7c15;
                w.set_idea_text(tt::random_prompt(seed).into());
            }
        });
    }
    {
        let st = state_rc.clone(); let iw = iweak.clone(); let timer = idea_timer.clone(); let st2 = state_rc.clone();
        iui.on_promote_idea(move || {
            // メイン側での処理が必要なため、状態に昇格対象を入れてメインに通知する代わりにここで直接実行する
            if let Some(w) = iw.upgrade() {
                let id = w.get_sel_idea_id().to_string();
                let mut s = st.borrow_mut();
                if s.project_root.is_none() { alert("昇格", "章への昇格にはプロジェクトが必要です。プロジェクトを作成してください。"); return; }
                let root = s.project_root.clone().unwrap();
                // 選択中のアイデア本文（未保存の編集があればそちらを優先）
                let text = if !id.is_empty() {
                    if let Some(i) = s.ideas.iter_mut().find(|x| x.id == id) { i.text = w.get_idea_text().to_string(); i.clone() } else { return; }
                } else { drop(s); alert("昇格", "昇格するアイデアを選択してください（先に「新規追加」で保存してください）。"); return; };
                let title = tt::promote_title(&text.text);
                match storage::create_chapter(&root, &title) {
                    Ok(file) => {
                        let content = tt::promote_content(&text.text);
                        match storage::write_chapter(&root, &file, &content) {
                            Ok(()) => {
                                s.chapters = storage::list_chapter_files(&root);
                                if let Some(i) = s.ideas.iter_mut().find(|x| x.id == id) { i.status = "昇格済み".into(); }
                                s.promote_pending = Some(file.clone());
                                s.status = format!("章へ昇格しました: {}", file);
                                w.set_idea_info(s.status.clone().into());
                                drop(s);
                                restart_save_timer(&timer, st2.clone(), false);
                                if let Some(w2) = iw.upgrade() { let sb = st.borrow(); refresh_ideas(&w2, &sb); }
                            }
                            Err(e) => { s.status = format!("昇格に失敗しました: {}", e); w.set_idea_info(s.status.clone().into()); }
                        }
                    }
                    Err(e) => { s.status = format!("昇格に失敗しました: {}", e); w.set_idea_info(s.status.clone().into()); }
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let iw = iweak.clone();
        iui.on_apply_filter(move || {
            if let Some(w) = iw.upgrade() {
                let mut s = st.borrow_mut();
                s.idea_filter_category = w.get_filter_category().to_string();
                s.idea_filter_status = w.get_filter_status().to_string();
                s.idea_filter_tag = w.get_filter_tag().to_string();
                s.idea_filter_keyword = w.get_filter_keyword().to_string();
                drop(s);
                let sb = st.borrow(); refresh_ideas(&w, &sb);
            }
        });
    }
    {
        let iw = iweak.clone(); let st = state_rc.clone();
        iui.on_close_window(move || {
            { let s = st.borrow(); if let Some(root) = &s.project_root { let _ = storage::save_ideas(root, &s.ideas); } }
            if let Some(w) = iw.upgrade() { let _ = w.hide(); }
        });
    }
    { let s = state_rc.borrow(); refresh_ideas(&iui, &s); }
    *holder.borrow_mut() = Some(iui);
    if let Some(w) = holder.borrow().as_ref() { let _ = w.show(); }
}

fn main() {
    let mut settings = tt::load_settings();
    let dark_resolved = tt::resolve_dark(&settings);
    if settings.dark.is_none() { settings.dark = Some(dark_resolved); }
    let goal0 = settings.goal_chars;
    let mut st0 = State::default();
    st0.settings = settings;
    st0.goal = goal0;
    st0.idea_filter_category = "すべて".into();
    st0.idea_filter_status = "すべて".into();
    st0.status = "Quick Writeで執筆できます".into();
    let state_rc: Rc<RefCell<State>> = Rc::new(RefCell::new(st0));

    let ui = match MainWindow::new() { Ok(w) => w, Err(e) => { eprintln!("MainWindowの作成に失敗しました: {e}"); std::process::exit(1); } };
    let ui_weak = ui.as_weak();

    // timers (kept alive in this scope)
    let autosave_timer: Rc<slint::Timer> = Rc::new(slint::Timer::default());
    let plot_timer: Rc<slint::Timer> = Rc::new(slint::Timer::default());
    let idea_timer: Rc<slint::Timer> = Rc::new(slint::Timer::default());
    let poll_timer: Rc<slint::Timer> = Rc::new(slint::Timer::default());
    let idea_holder: Rc<RefCell<Option<IdeaWindow>>> = Rc::new(RefCell::new(None));
    setup_plot_callbacks(&ui, &ui_weak, &state_rc, &plot_timer);

    // window size/position restore
    {
        let s = state_rc.borrow();
        let (w, h) = if s.settings.window_width >= 640.0 && s.settings.window_height >= 480.0 { (s.settings.window_width, s.settings.window_height) } else { (1100.0, 800.0) };
        ui.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
        if s.settings.window_x != 0.0 || s.settings.window_y != 0.0 {
            ui.window().set_position(slint::WindowPosition::Physical(slint::PhysicalPosition::new(s.settings.window_x as i32, s.settings.window_y as i32)));
        }
        if s.settings.window_maximized { ui.window().set_maximized(true); }
    }

    // ---- poll timer: window state persistence, chapter list sync, (history handled on open) ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        poll_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(700), move || {
            if let Some(u) = uw.upgrade() {
                let scale = u.window().scale_factor().max(0.1);
                let size = u.window().size();
                let pos = u.window().position();
                let lw = size.width as f64 / scale as f64;
                let lh = size.height as f64 / scale as f64;
                let mut s = st.borrow_mut();
                let mut changed = false;
                if lw >= 640.0 && lh > 480.0 && ((lw - s.settings.window_width).abs() > 2.0 || (lh - s.settings.window_height).abs() > 2.0) {
                    s.settings.window_width = lw; s.settings.window_height = lh;
                    s.settings.window_preset = tt::preset_name_for_scale(s.settings.scale_level);
                    changed = true;
                }
                if !u.window().is_maximized() {
                    let (px, py) = (pos.x as f64, pos.y as f64);
                    if (px - s.settings.window_x).abs() > 2.0 || (py - s.settings.window_y).abs() > 2.0 {
                        s.settings.window_x = px; s.settings.window_y = py; changed = true;
                    }
                }
                let maxd = u.window().is_maximized();
                if maxd != s.settings.window_maximized { s.settings.window_maximized = maxd; changed = true; }
                if changed { tt::save_settings(&s.settings); u.set_preset_text(s.settings.window_preset.clone().into()); }
                if let Some(f) = s.promote_pending.take() { let _ = load_chapter_into(&u, &mut s, &f); }
                // 章一覧の外部変更（昇格など）を拾う
                if let Some(root) = s.project_root.clone() {
                    let fresh = storage::list_chapter_files(&root);
                    let same = fresh.len() == s.chapters.len() && fresh.iter().zip(s.chapters.iter()).all(|(a, b)| a.file_name == b.file_name && a.title == b.title);
                    if !same { s.chapters = fresh; drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                }
            }
        });
    }

    // ---- editor edited: autosave debounce 1.5s ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let timer = autosave_timer.clone();
    {
        let st = state_rc.clone();
        ui.on_cursor_moved(move |byte| {
            let mut s = st.borrow_mut();
            if byte >= 0 {
                let ci = tt::char_index_from_byte(&s.editor, byte as usize);
                s.cursor_char = ci;
            }
        });
    }
        ui.on_editor_edited(move |text| {
            let timer2 = timer.clone(); let st2 = st.clone(); let uw2 = uw.clone();
            {
                let mut s = st.borrow_mut();
                let new_cursor = diff_cursor(&s.editor.clone(), &text.to_string());
                s.editor = text.to_string();
                s.cursor_char = new_cursor;
                if s.vertical { /* vertical preview refreshed below */ }
            }
            timer2.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(1500), move || {
                if let Some(u) = uw2.upgrade() {
                    let mut s = st2.borrow_mut();
                    if s.dirty() && (!s.save_target_name().is_empty()) {
                        if let Err(e) = save_current(&mut s) { s.status = format!("自動保存に失敗しました: {e}"); }
                    } else if s.dirty() {
                        s.status = "保存先が未設定です（ファイルを開くかプロジェクトを作成してください）".into();
                    }
                    drop(s);
                    let sb = st2.borrow(); refresh_main(&u, &sb);
                }
            });
            if let Some(u) = uw.upgrade() { let s = st.borrow(); refresh_status(&u, &s); }
        });
    }

    // ---- save ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_save(move || {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                match save_current(&mut s) { Ok(()) => {}, Err(e) => { s.status = e.clone(); alert("保存", &e); } }
                drop(s);
                let sb = st.borrow(); refresh_main(&u, &sb);
                if let Some(root) = &sb.project_root.clone() { drop(sb); let mut s2 = st.borrow_mut(); s2.history = storage::list_history(root); drop(s2); let sb2 = st.borrow(); refresh_main(&u, &sb2); }
            }
        });
    }

    // ---- new file ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_new_file(move || {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if s.dirty() && !confirm("破棄しますか？", "保存していない変更を破棄して新規文書を作成しますか？") { return; }
                s.quick_file = None;
                s.project_root = None;
                s.current_file = None;
                s.project = None;
                s.chapters = Vec::new();
                // プロジェクト内の新規章は章作成から。ここでは空文書（タイトルなし）にする
                s.editor = String::new(); s.saved = String::new(); s.cursor_char = 0;
                s.status = "新規の空文書を作成しました（保存先は未設定です）".into();
                drop(s);
                let sb = st.borrow(); set_editor(&u, &sb); refresh_main(&u, &sb);
            }
        });
    }

    // ---- open quick ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_open_quick(move || {
            if let Some(u) = uw.upgrade() {
                if let Some(path) = rfd::FileDialog::new().add_filter("Markdown", &["md", "txt"]).pick_file() {
                    let s = st.borrow();
                    if s.dirty() && !confirm("破棄しますか？", "保存していない変更を破棄して別のファイルを開きますか？") { return; }
                    drop(s);
                    let mut s = st.borrow_mut(); open_quick_at(&u, &mut s, &path);
                }
            }
        });
    }

    // ---- open project ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_open_project(move || {
            if let Some(u) = uw.upgrade() {
                if let Some(path) = rfd::FileDialog::new().set_title("プロジェクトフォルダを選択").pick_folder() {
                    let mut s = st.borrow_mut();
                    open_project_at(&u, &mut s, &path);
                }
            }
        });
    }

    {
        let uw = ui_weak.clone();
        ui.on_pick_project_folder(move || {
            if let Some(u) = uw.upgrade() {
                if let Some(path) = rfd::FileDialog::new().set_title("作成先フォルダ").pick_folder() {
                    u.set_new_proj_folder(path.to_string_lossy().to_string().into());
                }
            }
        });
    }

    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_create_project(move || {
            if let Some(u) = uw.upgrade() {
                let mut folder = u.get_new_proj_folder().to_string();
                if folder.trim().is_empty() {
                    if let Some(p) = rfd::FileDialog::new().set_title("作成先親フォルダではなく作成先フォルダを選択").pick_folder() { folder = p.to_string_lossy().to_string(); }
                    else { return; }
                }
                let root = PathBuf::from(&folder);
                let title = { let t = u.get_new_proj_title().to_string(); if t.trim().is_empty() { root.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "無題".into()) } else { t } };
                let author = u.get_new_proj_author().to_string();
                match storage::ensure_project_structure(&root, &title, &author) {
                    Ok(_) => {
                        let mut s = st.borrow_mut();
                        open_project_at(&u, &mut s, &root);
                        u.set_show_create_project(false);
                    }
                    Err(e) => alert("作成失敗", &e.to_string()),
                }
            }
        });
    }

    // ---- chapters ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_chapter_activated(move |file| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                match load_chapter_into(&u, &mut s, &file.to_string()) { Ok(()) => { u.set_chapter_drawer_open(false); }, Err(e) => { s.status = e; } }
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_chapter_delete(move |file| {
            if let Some(u) = uw.upgrade() {
                if !confirm("章を削除しますか？", &format!("「{}」を削除します。この操作は元に戻せません（履歴には残りません）。", file)) { return; }
                let mut s = st.borrow_mut();
                if let Some(root) = s.project_root.clone() {
                    match storage::delete_chapter(&root, &file.to_string()) {
                        Ok(()) => {
                            if s.current_file.as_deref() == Some(file.as_str()) { s.current_file = None; s.editor = String::new(); s.saved = String::new(); set_editor(&u, &s); }
                            s.plot.scenes.retain(|sc| sc.chapter_file != file.as_str());
                            let _ = storage::save_plot_data(&root, &s.plot);
                            s.chapters = storage::list_chapter_files(&root);
                            s.status = "章を削除しました".into();
                        }
                        Err(e) => { s.status = format!("削除に失敗しました: {e}"); }
                    }
                }
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_create_chapter_confirmed(move || {
            if let Some(u) = uw.upgrade() {
                let title = u.get_new_chapter_title().to_string();
                let mut s = st.borrow_mut();
                if title.trim().is_empty() { s.status = "章タイトルを入力してください".into(); drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                if let Some(root) = s.project_root.clone() {
                    // 未保存変更があれば保存してから新規章へ
                    if s.dirty() {
                        if let Err(e) = save_current(&mut s) { alert("保存失敗", &e); s.status = "保存に失敗したため章を作成しませんでした".into(); drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                    }
                    match storage::create_chapter(&root, &title) {
                        Ok(file) => {
                            s.chapters = storage::list_chapter_files(&root);
                            s.status = format!("章を作成しました: {}", file);
                            drop(s);
                            let mut s = st.borrow_mut();
                            match load_chapter_into(&u, &mut s, &file) {
                                Ok(()) => { u.set_show_new_chapter(false); }
                                Err(e) => { s.status = format!("章の読み込みに失敗しました: {e}"); }
                            }
                            drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
                        }
                        Err(e) => { s.status = format!("章の作成に失敗しました: {}", e); }
                    }
                } else { s.status = "プロジェクトが開かれていません".into(); }
            }
        });
    }

    // ---- display ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone(); let ih = idea_holder.clone();
        ui.on_toggle_dark(move || {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                let cur = s.settings.dark.unwrap_or(false);
                s.settings.dark = Some(!cur);
                tt::save_settings(&s.settings);
                drop(s);
                let sb = st.borrow();
                u.set_dark(sb.settings.dark.unwrap_or(false));
                if let Some(w) = ih.borrow().as_ref() { w.set_dark(sb.settings.dark.unwrap_or(false)); }
            }
        });
        let st = state_rc.clone(); let uw = ui_weak.clone(); let ih = idea_holder.clone();
        ui.on_set_theme(move |idx| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                s.settings.theme = (idx.max(0) as usize).min(4);
                tt::save_settings(&s.settings);
                drop(s);
                let sb = st.borrow();
                u.set_theme(sb.settings.theme as i32);
                if let Some(w) = ih.borrow().as_ref() { w.set_theme(sb.settings.theme as i32); }
                refresh_status(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_toggle_vertical(move || {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); s.vertical = !s.vertical; s.status = if s.vertical { "縦書きプレビュー中です（編集できません）".into() } else { "横書きに戻しました".into() }; }
                let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_toggle_focus(move || {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); s.focus = !s.focus; }
                let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    macro_rules! zoom_cb { ($name:ident, $body:expr) => {{
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.$name(move || {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); $body(&mut s); tt::save_settings(&s.settings); }
                let sb = st.borrow(); refresh_status(&u, &sb);
            }
        });
    }} }
    zoom_cb!(on_zoom_in, |s: &mut State| { s.settings.scale_level = tt::scale_level_up(s.settings.scale_level); });
    zoom_cb!(on_zoom_out, |s: &mut State| { s.settings.scale_level = tt::scale_level_down(s.settings.scale_level); });
    zoom_cb!(on_zoom_reset, |s: &mut State| { s.settings.scale_level = tt::DEFAULT_SCALE_LEVEL; });
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_set_preset(move |name| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(level) = tt::display_preset(&name.to_string()) {
                    s.settings.scale_level = level;
                }
                s.settings.window_preset = name.to_string();
                tt::save_settings(&s.settings);
                drop(s); let sb = st.borrow(); refresh_status(&u, &sb);
            }
        });
    }

    // ---- format ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_format_heading(move |level| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if s.vertical { s.status = "縦書きプレビュー中は編集できません".into(); drop(s); let sb = st.borrow(); refresh_status(&u, &sb); return; }
                let line = tt::line_index_at(&s.editor, s.cursor_char);
                s.editor = tt::set_line_heading(&s.editor, line, level.max(0) as usize);
                s.status = if level == 0 { "段落にしました".into() } else { format!("見出し{}にしました", level) };
                drop(s);
                let sb = st.borrow(); set_editor(&u, &sb); refresh_status(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
    {
        let uw = ui_weak.clone();
        ui.on_open_ruby(move || { if let Some(u) = uw.upgrade() { u.set_show_ruby(true); } });
    }
        ui.on_apply_ruby(move || {
            if let Some(u) = uw.upgrade() {
                let ruby = u.get_ruby_text().to_string();
                let mut s = st.borrow_mut();
                if ruby.trim().is_empty() { s.status = "ルビが空です。ルビを入力してください".into(); drop(s); let sb = st.borrow(); refresh_status(&u, &sb); return; }
                s.editor = tt::apply_ruby(&s.editor, s.cursor_char, s.cursor_char, s.cursor_char, &ruby);
                s.status = "ルビを付けました（カーソル周辺の単語）".into();
                drop(s);
                let sb = st.borrow(); set_editor(&u, &sb); refresh_status(&u, &sb);
                u.set_show_ruby(false);
            }
        });
    }

    // ---- goal ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_apply_goal(move || {
            if let Some(u) = uw.upgrade() {
                let text = u.get_goal_input().to_string();
                let mut s = st.borrow_mut();
                if text.trim().is_empty() { s.goal = 0; s.settings.goal_chars = 0; s.status = "字数目標を解除しました".into(); }
                else {
                    let norm: String = text.chars().map(|c| if ('０' <= c && c <= '９') { char::from_digit(c as u32 - '０' as u32, 10).unwrap_or(c) } else { c }).filter(|c| !matches!(c, ',' | '，' | ' ' | '　')).collect();
                    match norm.trim().parse::<usize>() {
                        Ok(n) => { s.goal = n; s.settings.goal_chars = n; s.status = format!("字数目標を{}字に設定しました", n); }
                        Err(_) => { s.status = "数値以外が入力されたため目標は維持されます".into(); }
                    }
                }
                tt::save_settings(&s.settings);
                drop(s); let sb = st.borrow(); refresh_status(&u, &sb);
            }
        });
    }

    // ---- search ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_do_search(move || {
            if let Some(u) = uw.upgrade() {
                let q = u.get_search_query().to_string();
                if q.trim().is_empty() {
                    { let mut s = st.borrow_mut(); s.status = "検索語を入力してください".into(); }
                    u.set_search_results(slint::ModelRc::new(slint::VecModel::from(Vec::<SearchRow>::new())));
                    let sb = st.borrow(); refresh_status(&u, &sb);
                    return;
                }
                let mut triples: Vec<(String, String, String)> = Vec::new();
                {
                    let s = st.borrow();
                    if let Some(root) = &s.project_root {
                        for c in &s.chapters {
                            let content = if s.current_file.as_deref() == Some(c.file_name.as_str()) { s.editor.clone() } else { storage::read_chapter(root, &c.file_name).unwrap_or_default() };
                            triples.push((c.file_name.clone(), c.title.clone(), content));
                        }
                    } else if let Some(p) = &s.quick_file {
                        triples.push((p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "無題.md".into()), "Quick Write".into(), s.editor.clone()));
                    } else if !s.editor.is_empty() {
                        triples.push(("無題.md".into(), "無題".into(), s.editor.clone()));
                    }
                }
                let hits = tt::search_chapters(&triples, &q);
                { let mut s = st.borrow_mut(); s.search_hits = hits.clone(); s.status = format!("検索結果 {}件", hits.len()); }
                let rows: Vec<SearchRow> = hits.iter().map(|h| SearchRow { file: h.file_name.clone().into(), title: h.title.clone().into(), line: h.line as i32, excerpt: h.excerpt.clone().into(), matched: h.matched.clone().into(), offset: h.offset as i32, end_offset: h.end_offset as i32 }).collect();
                u.set_search_results(slint::ModelRc::new(slint::VecModel::from(rows)));
                let sb = st.borrow(); refresh_status(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_search_activated(move |file, matched, offset, end_offset| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                let is_project = s.is_project();
                if is_project && s.current_file.as_deref() != Some(file.as_str()) {
                    match load_chapter_into(&u, &mut s, &file.to_string()) {
                        Ok(()) => {},
                        Err(e) => { s.status = format!("章を開けませんでした: {e}"); drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                    }
                }
                if s.vertical {
                    // 縦書きプレビュー上で一致文字列（改行区切り）を探す
                    let preview = tt::to_vertical_preview(&s.editor);
                    let mut pat = String::new();
                    for c in matched.chars() { pat.push(c); pat.push('\n'); }
                    if let Some(pos) = preview.find(&pat) { u.invoke_jump_to(pos as i32, (pos + pat.len()) as i32); }
                } else {
                    let start = offset.max(0) as usize;
                    let end = (end_offset.max(0) as usize).max(start);
                    u.invoke_jump_to(start as i32, end as i32);
                }
                u.set_show_search(false);
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }

    // ---- history ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_refresh_history(move || {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); s.selected_history = None; if let Some(root) = s.project_root.clone() { s.history = storage::list_history(&root); } }
                let sb = st.borrow();
                let hists: Vec<HistoryRow> = sb.history.iter().map(|h| HistoryRow { id: h.id.clone().into(), file: h.chapter_file.clone().into(), created: h.created_at.clone().into() }).collect();
                u.set_histories(slint::ModelRc::new(slint::VecModel::from(hists)));
                u.set_history_preview("履歴を選択するとプレビューします".into());
                u.set_history_armed(false);
                u.set_history_selected_file("".into());
                u.set_show_history(true);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_history_activated(move |id, _file| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(root) = s.project_root.clone() {
                    if let Some(entry) = s.history.iter().find(|h| h.id == id.as_str()).cloned() {
                        let content = storage::read_history(&root, &entry.file_name).unwrap_or_default();
                        u.set_history_preview(content.into());
                        u.set_history_selected_file(entry.chapter_file.clone().into());
                        s.selected_history = Some(entry);
                    }
                    s.status = "履歴をプレビューしています".into();
                }
                drop(s); let sb = st.borrow(); refresh_status(&u, &sb);
                u.set_history_armed(false);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_restore_history(move || {
            if let Some(u) = uw.upgrade() {
                let armed = u.get_history_armed();
                if !armed { u.set_history_armed(true); return; }
                u.set_history_armed(false);
                let mut s = st.borrow_mut();
                if s.dirty() {
                    if !confirm("保存しますか？", "変更内容を保存してから復元しますか？（キャンセルで中止）") { s.status = "履歴の復元は中止しました".into(); drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                    if let Err(e) = save_current(&mut s) { alert("保存失敗", &e); s.status = "保存に失敗したため復元は中止しました".into(); drop(s); let sb = st.borrow(); refresh_main(&u, &sb); return; }
                }
                if let (Some(root), Some(entry)) = (s.project_root.clone(), s.selected_history.clone()) {
                    match storage::restore_history(&root, &entry.file_name, &entry.chapter_file) {
                        Ok(()) => {
                            let content = storage::read_chapter(&root, &entry.chapter_file).unwrap_or_default();
                            s.editor = content.clone(); s.saved = content; s.current_file = Some(entry.chapter_file.clone()); s.cursor_char = 0;
                            s.selected_history = None;
                            u.set_history_selected_file("".into());
                            s.history = storage::list_history(&root);
                            s.status = "履歴から復元しました（復元前の内容も履歴に保存されています）".into();
                            set_editor(&u, &s);
                            u.set_show_history(false);
                        }
                        Err(e) => { s.status = format!("復元に失敗しました: {}", e); }
                    }
                }
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }

    // ---- export ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_save_profile(move || {
            if let Some(u) = uw.upgrade() {
                let name = u.get_profile_name().to_string();
                if name.trim().is_empty() { alert("プロファイル保存", "プロファイル名を入力してください。"); return; }
                let mut s = st.borrow_mut();
                let prof = ExportProfile { name: name.clone(), format: u.get_export_format().to_string(), include_header: u.get_export_include_header(), keep_ruby: u.get_export_keep_ruby() };
                s.settings.export_profiles.retain(|p| p.name != name);
                s.settings.export_profiles.push(prof);
                tt::save_settings(&s.settings);
                s.status = format!("書き出しプロファイル「{}」を保存しました", name);
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_apply_profile(move |name| {
            if let Some(u) = uw.upgrade() {
                let s = st.borrow();
                if let Some(p) = s.settings.export_profiles.iter().find(|p| p.name == name.as_str()) {
                    u.set_export_format(p.format.clone().into());
                    u.set_export_include_header(p.include_header);
                    u.set_export_keep_ruby(p.keep_ruby);
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_delete_profile(move |name| {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                s.settings.export_profiles.retain(|p| p.name != name.as_str());
                tt::save_settings(&s.settings);
                s.status = "プロファイルを削除しました".into();
                drop(s); let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_do_export(move || {
            if let Some(u) = uw.upgrade() {
                let format = tt::ExportFormat::from_name(&u.get_export_format().to_string());
                let include_header = u.get_export_include_header();
                let keep_ruby = u.get_export_keep_ruby();
                let (chapters, ptitle, pauthor) = { let s = st.borrow(); let t = s.project.as_ref().map(|m| m.title.clone()).unwrap_or_default(); let a = s.project.as_ref().map(|m| m.author.clone()).unwrap_or_default(); (collect_export_chapters(&s), t, a) };
                if chapters.is_empty() { alert("書き出し", "書き出す章がありません。"); return; }
                let base = if ptitle.is_empty() { "書き出し".to_string() } else { ptitle.clone() };
                let default_name = format!("{}.{}", base, format.extension());
                let Some(path) = rfd::FileDialog::new().set_file_name(&default_name).add_filter(format.name(), &[format.extension()]).save_file() else { return; };
                let result: Result<String, String> = (|| {
                    match format {
                        tt::ExportFormat::Epub => { storage::write_epub(&path, &ptitle, &pauthor, &chapters).map_err(|e| e.to_string())?; }
                        tt::ExportFormat::Pdf => {
                            let html = tt::build_pdf_html(&ptitle, &pauthor, &chapters);
                            storage::write_single_file(&path, &html).map_err(|e| e.to_string())?;
                            #[cfg(windows)]
                            { let _ = std::process::Command::new("cmd").args(["/C", "start", "", &path.to_string_lossy()]).spawn(); }
                        }
                        _ => {
                            let text = tt::build_export_text(format, include_header, keep_ruby, &ptitle, &pauthor, &chapters);
                            storage::write_single_file(&path, &text).map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(path.to_string_lossy().to_string())
                })();
                match result {
                    Ok(p) => { let mut s = st.borrow_mut(); s.status = format!("書き出しました: {}", p); drop(s); let sb = st.borrow(); refresh_status(&u, &sb); u.set_show_export(false); }
                    Err(e) => alert("書き出し失敗", &e),
                }
            }
        });
    }

    // ---- plot / ideas ----
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_open_plot_board(move || {
            if let Some(u) = uw.upgrade() {
                let enabled = st.borrow().settings.plot_enabled;
                if !enabled { u.set_show_plot_enable(true); return; }
                if st.borrow().project_root.is_none() { alert("プロットボード", "プロットボードにはプロジェクトが必要です。プロジェクトを作成または開いてください。"); return; }
                open_plot_board(&u, &st.borrow());
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_enable_plot(move || {
            if let Some(u) = uw.upgrade() {
                if st.borrow().project_root.is_none() { alert("プロット有効化", "プロットボードにはプロジェクトが必要です。プロジェクトを作成または開いてください。"); u.set_show_plot_enable(false); return; }
                { let mut s = st.borrow_mut(); s.settings.plot_enabled = true; tt::save_settings(&s.settings); s.status = "プロットボードを有効化しました".into(); }
                u.set_show_plot_enable(false);
                let sb = st.borrow(); refresh_main(&u, &sb); drop(sb);
                open_plot_board(&u, &st.borrow());
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_disable_plot(move || {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); s.settings.plot_enabled = false; tt::save_settings(&s.settings); s.status = "プロットを無効化しました（データは plot/ に残ります）".into(); }
                u.set_show_plot_board(false); u.invoke_focus_editor();
                let sb = st.borrow(); refresh_main(&u, &sb);
            }
        });
    }
    {
        let st = state_rc.clone(); let ih = idea_holder.clone(); let timer = idea_timer.clone();
        ui.on_open_idea_board(move || {
            let dark = st.borrow().settings.dark.unwrap_or(false);
            ensure_idea_window(&st, &ih, &timer, dark);
        });
    }

    // ---- sync ----
    {
        let uw = ui_weak.clone();
        ui.on_pick_sync_folder(move || {
            if let Some(u) = uw.upgrade() {
                if let Some(p) = rfd::FileDialog::new().set_title("同期先フォルダを選択").pick_folder() {
                    u.set_sync_folder_text(p.to_string_lossy().to_string().into());
                }
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_open_sync(move || {
            if let Some(u) = uw.upgrade() {
                let (root, stored) = { let s = st.borrow(); (s.project_root.clone(), s.settings.sync_folder.clone()) };
                let Some(root) = root else { alert("フォルダ同期", "同期にはプロジェクトが必要です。"); return; };
                let folder_text = u.get_sync_folder_text().to_string();
                let folder = if !folder_text.trim().is_empty() { folder_text } else { stored };
                if folder.trim().is_empty() {
                    if let Some(p) = rfd::FileDialog::new().set_title("同期先フォルダを選択").pick_folder() { u.set_sync_folder_text(p.to_string_lossy().to_string().into()); plan_and_show_sync(&u, &st, &root, &p); }
                    return;
                }
                let p = PathBuf::from(&folder);
                u.set_sync_folder_text(folder.clone().into());
                plan_and_show_sync(&u, &st, &root, &p);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_sync_choice(move |rel, local| {
            if let Some(u) = uw.upgrade() {
                { let mut s = st.borrow_mut(); s.sync_choices.insert(rel.to_string(), local); }
                refresh_sync_rows(&u, &st);
            }
        });
    }
    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.on_sync_execute(move || {
            if let Some(u) = uw.upgrade() {
                let (root, dir, choices, plan) = { let s = st.borrow(); let map: HashMap<String, storage::SyncChoice> = s.sync_choices.iter().map(|(k, v)| (k.clone(), if *v { storage::SyncChoice::Local } else { storage::SyncChoice::Remote })).collect(); (s.project_root.clone(), s.sync_dir.clone(), map, s.sync_plan.clone()) };
                let (Some(root), dir) = (root, dir) else { return; };
                let dir = { let t = u.get_sync_folder_text().to_string(); let t = t.trim().to_string(); if t.is_empty() { dir } else { t } };
                match storage::execute_sync(&root, &PathBuf::from(&dir), &plan, &choices) {
                    Ok(n) => {
                        { let mut s = st.borrow_mut(); s.status = format!("同期しました（{}ファイル）", n); s.settings.sync_folder = dir.clone(); tt::save_settings(&s.settings); s.chapters = storage::list_chapter_files(&root); }
                        plan_and_show_sync(&u, &st, &root, &PathBuf::from(&dir));
                        let sb = st.borrow(); refresh_main(&u, &sb);
                    }
                    Err(e) => alert("同期失敗", &e.to_string()),
                }
            }
        });
    }

    // ---- initial restore / args ----
    {
        let mut s = state_rc.borrow_mut();
        refresh_main(&ui, &mut s);
        drop(s);
        let args: Vec<String> = std::env::args().collect();
        if args.len() > 1 {
            let p = PathBuf::from(&args[1]);
            let mut s = state_rc.borrow_mut();
            if p.is_dir() { open_project_at(&ui, &mut s, &p); }
            else if p.is_file() { open_quick_at(&ui, &mut s, &p); }
        } else {
            let (mode, pp, qp) = { let s = state_rc.borrow(); (s.settings.last_mode.clone(), s.settings.last_project_path.clone(), s.settings.last_quick_write_path.clone()) };
            let mut s = state_rc.borrow_mut();
            if mode == "project" && !pp.is_empty() && Path::new(&pp).exists() { open_project_at(&ui, &mut s, Path::new(&pp)); }
            else if mode == "quick" && !qp.is_empty() && Path::new(&qp).exists() { open_quick_at(&ui, &mut s, Path::new(&qp)); }
        }
        let sb = state_rc.borrow(); refresh_main(&ui, &sb);
    }

    {
        let st = state_rc.clone(); let uw = ui_weak.clone();
        ui.window().on_close_requested(move || {
            if let Some(u) = uw.upgrade() {
                let mut s = st.borrow_mut();
                if s.dirty() {
                    if s.save_target_name().is_empty() {
                        if !confirm("閉じますか？", "保存先が未設定で未保存の変更があります。破棄して閉じますか？") { return slint::CloseRequestResponse::KeepWindowShown; }
                    } else if let Err(e) = save_current(&mut s) {
                        alert("保存失敗", &e);
                        return slint::CloseRequestResponse::KeepWindowShown;
                    }
                }
                let root_opt = s.project_root.clone();
                if let Some(root) = &root_opt {
                    let _ = storage::save_plot_data(root, &s.plot);
                    let _ = storage::save_ideas(root, &s.ideas);
                }
            }
            std::process::exit(0);
        });
    }

    ui.invoke_focus_editor();
    ui.show();
    {
        let s = state_rc.borrow();
        let (w, h) = if s.settings.window_width >= 640.0 && s.settings.window_height >= 480.0 { (s.settings.window_width, s.settings.window_height) } else { (1100.0, 800.0) };
        ui.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
        if s.settings.window_maximized { ui.window().set_maximized(true); }
        if s.settings.window_x != 0.0 || s.settings.window_y != 0.0 {
            ui.window().set_position(slint::WindowPosition::Physical(slint::PhysicalPosition::new(s.settings.window_x as i32, s.settings.window_y as i32)));
        }
    }
    let apply_timer = slint::Timer::default();
    {
        let uw = ui_weak.clone();
        let (w, h, maximized, px, py) = { let s = state_rc.borrow(); let (w, h) = if s.settings.window_width >= 640.0 && s.settings.window_height >= 480.0 { (s.settings.window_width, s.settings.window_height) } else { (1100.0, 800.0) }; (w, h, s.settings.window_maximized, s.settings.window_x, s.settings.window_y) };
        apply_timer.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(50), move || {
            if let Some(u) = uw.upgrade() {
                let _ = &u;
                u.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
                if maximized { u.window().set_maximized(true); }
                if px != 0.0 || py != 0.0 { u.window().set_position(slint::WindowPosition::Physical(slint::PhysicalPosition::new(px as i32, py as i32))); }
            }
        });
    }
    let _ = slint::run_event_loop();
}

fn refresh_sync_rows(ui: &MainWindow, st: &Rc<RefCell<State>>) {
    let s = st.borrow();
    let rows: Vec<SyncRow> = s.sync_plan.iter().map(|f| {
        let chosen = s.sync_choices.get(&f.rel).copied().unwrap_or(true);
        let msg = if f.conflict { if chosen { "競合: ローカル優先".to_string() } else { "競合: 同期先を取り込む".to_string() } }
            else if !f.exists_remote { "同期先にありません".to_string() }
            else if chosen { "ローカル優先".to_string() } else { "同期先を取り込む".to_string() };
        SyncRow { rel: f.rel.clone().into(), msg: msg.into(), conflict: f.conflict }
    }).collect();
    ui.set_sync_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
    let conflicts = s.sync_plan.iter().filter(|f| f.conflict).count();
    ui.set_sync_info(format!("{}ファイルを処理します（うち競合 {}件）。同期先: {}", s.sync_plan.len(), conflicts, s.sync_dir).into());
}

fn plan_and_show_sync(ui: &MainWindow, st: &Rc<RefCell<State>>, root: &Path, dir: &Path) {
    match storage::plan_sync(root, dir) {
        Ok(plan) => {
            { let mut s = st.borrow_mut(); s.sync_plan = plan; s.sync_dir = dir.to_string_lossy().to_string(); s.sync_choices = s.sync_plan.iter().map(|f| (f.rel.clone(), true)).collect(); }
            refresh_sync_rows(ui, st);
            ui.set_show_sync(true);
        }
        Err(e) => alert("フォルダ同期", &e.to_string()),
    }
}
