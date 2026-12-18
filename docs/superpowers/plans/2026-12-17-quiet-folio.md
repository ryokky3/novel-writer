# Quiet Folio デザイン再構築 実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Quick Writeとプロジェクト執筆画面を、本文中心・必要時だけ章一覧を開く「Quiet Folio」デザインに再構築する。

**Architecture:** Slint 1.19の既存 `MainWindow`／`EditorTextEdit` を再構成し、保存・検索・書式等のRustロジックは維持する。上部のコンパクトなコマンドバー、オーバーレイ章ドロワー、中央の読みやすい本文面、下部固定ステータスを作る。5テーマは維持し、新しい色トークンを各テーマ／ライト・ダークへ一貫適用する。

**Tech Stack:** Rust 2021、Slint 1.19、既存serde/rfd。新規依存なし。

**Spec:** `docs/superpowers/specs/2026-12-17-quiet-folio-design.md`

## Global Constraints

- Slint 1.19、既存Rust構成と既存依存関係を維持する。
- 保存方式、ファイル形式、プロジェクト／章モデル、検索・書式・履歴・同期・書き出しの機能仕様を変えない。
- Quick Writeではサイドバーを表示しない。プロジェクトの章一覧は通常閉じ、必要時だけ開く。
- 下部ステータスに保存状態・文字数・目標字数入力／適用・保存操作を保ち、狭い幅でも目標入力と保存操作を隠さない。
- 5テーマ（和紙・墨・紺・森・桜）およびライト／ダークを維持する。
- GUI撮影は仮想デスクトップ上に限る。ユーザーが起動中の `novel-writer` を終了しない。
- 変更前から存在する `DESIGN.md`、README、src等のユーザー変更は保持し、コミットしない。

## Review Focus

- 最小ウィンドウ720×560: ヘッダー、章ドロワー、フッター、保存・目標操作を全て画面内に保つ（Task 7で両モードを撮影）。
- 200%ズーム: 本文が編集可能なまま、保存と章一覧の操作が到達可能である（Task 7）。
- 長い章タイトル／文書タイトル: ヘッダー・ドロワーで隣接操作を押し出さず、省略表示と全文アクセシビリティ名を保つ（Task 3）。
- 5テーマ×ライト／ダーク: 本文と操作のコントラストを保ち、主要ボタン・選択状態・ドロワーが見分けられる（Task 6/7）。
- IME変換中・検索ジャンプ・フォーカスモード: 既存のカーソル、選択色、Esc、編集可否を維持する（Task 4/7）。

---

## ファイル構成と責務

- Modify: `src/src/bin/slint_app.rs` — MainWindowのヘッダー、オーバーレイ章ドロワー、中央本文面、下部ステータス、テーマ適用、ズーム時レイアウト。
- Modify: `.gitignore` — 仕様にある `.superpowers/brainstorm/` モックアップをGit対象外にする。
- Modify: `README.md` — 新レイアウトと制約（ネイティブ入力部品のOS配色等）が現状と異なる場合に更新。
- No new Rust module, dependency, data model, or persistence field is required.

## Task 1: モックアップを除外し、画面構造の重複を把握する

**Files:**
- Modify: `.gitignore`
- Inspect: `src/src/bin/slint_app.rs` (`MainWindow`, `EditorTextEdit`, `PopupPanel`, `PlotWindow`, `IdeaWindow`)

**Interfaces:**
- Consumes: approved spec and existing Slint component properties/callbacks.
- Produces: `.superpowers/` ignored; a confirmed list of MainWindow-owned visual regions. No runtime API changes.

- [ ] **Step 1: Write a failing ignore check** — confirm `.superpowers/brainstorm/` is not currently ignored and add the expected path to `.gitignore`.
- [ ] **Step 2: Verify ignore rule** — Run `git check-ignore -v .superpowers/brainstorm/533-1797505319/content/project-quiet-v2.html`; Expected: `.gitignore` rule matches.
- [ ] **Step 3: Inventory layout ownership** — mark the existing header, `body-row`, project-only chapter sidebar, `editor-area`, dropdown overlay, bottom status, and duplicate theme tokens; do not alter behavior yet.

## Task 2: 上部バーを文書コンテキスト中心に再構成する

**Files:**
- Modify: `src/src/bin/slint_app.rs` — `MainWindow` header `outer-vl` child near current header block.

**Interfaces:**
- Consumes: existing `is-project`, `app-title`, `dirty`, `open-menu`, and search/export/menu callbacks.
- Produces: compact header with mode switch, current-document context, project-only `章一覧` toggle, search, and overflow/menu access. No Rust callback signature changes unless an existing callback is unreachable.

- [ ] **Step 1: Capture a baseline** — virtual-desktop screenshots for Quick Write and project at 1100×800; save outside source and record header geometry.
- [ ] **Step 2: Implement the single-row header** — group mode switching on the left, document title/save status in the flexible center, and search/menu actions at right; use text elision for long titles; retain all current actions through menus and avoid a second formatting toolbar.
- [ ] **Step 3: Verify header widths** — build and inspect UIA rectangles at 720×560, 1100×800, and 1400×950. Expected: no header control is clipped; long project names do not push out search/menu controls.

## Task 3: 章一覧を必要時だけ開くオーバーレイドロワーにする

**Files:**
- Modify: `src/src/bin/slint_app.rs` — MainWindow properties/callbacks, chapter-list block, header toggle, keyboard escape handling.

**Interfaces:**
- Consumes: `chapters`, project metadata, `chapter-activated`, `chapter-delete`, and new-chapter flow.
- Produces: `chapter-drawer-open: bool` state; one toggle callback or direct property action; a left overlay drawer shown only when `is-project && chapter-drawer-open`.

- [ ] **Step 1: Add a visibility-state test condition** — define the expected states: Quick Write always closed/absent; project initially closed; toggle opens; toggle/Esc/outside click closes.
- [ ] **Step 2: Move the chapter list out of the body sizing row** — render it as a positioned overlay below the header; it must not shrink or reflow the editor or footer.
- [ ] **Step 3: Preserve chapter operations** — keep create/select/delete behavior; cap drawer width at 260px, show title elision, and keep the delete button inside the drawer at 720px.
- [ ] **Step 4: Verify open/closed behavior** — compile and capture project mode in both states; inspect UIA bounds. Expected: the closed editor has no reserved sidebar width; open drawer overlays the canvas, and footer remains stationary.

## Task 4: 中央の本文面と日本語本文タイポグラフィを整える

**Files:**
- Modify: `src/src/bin/slint_app.rs` — `editor-area`, `EditorTextEdit`, theme tokens.

**Interfaces:**
- Consumes: existing `EditorTextEdit` text/read-only/edited/key-pressed/cursor-moved API, editor-font-size, vertical-preview and selection colors.
- Produces: centered manuscript column with maximum logical width 820px (or less when viewport is narrow), responsive side margins, and an `EditorTextEdit` `font-family` input forwarded to its inner `TextInput`, set to "Yu Mincho" with system serif fallback where available; existing callbacks and text semantics remain unchanged.

- [ ] **Step 1: Add the editor font-family property** — declare `in property <string> font-family` on `EditorTextEdit`, bind it to `text-input.font-family`, and set the MainWindow instance to "Yu Mincho".
- [ ] **Step 2: Implement centered width** — set the editor width to `min(parent.width - 96px, 820px)` and x to `(parent.width - self.width) / 2`; retain the existing scroll view, cursor-position callback, selection offsets, IME colors, undo/redo, and vertical read-only behavior. Do not recreate formatting buttons above the text.
- [ ] **Step 3: Verify text-entry visuals** — build and capture at 90%, 100%, 110%, 200%, and with a long Japanese paragraph. Expected: body text scales, remains legible, wraps inside the page, and does not overlap footer or header.

## Task 5: 下部ステータスを全幅・狭幅で安定させる

**Files:**
- Modify: `src/src/bin/slint_app.rs` — bottom status `Rectangle` / `HorizontalLayout`.

**Interfaces:**
- Consumes: existing `status-text`, `dirty`, `char-count`, `last-saved-text`, `goal-input`, `goal-info`, `save`, `apply-goal`.
- Produces: footer remains fixed to the bottom of the editor region; at narrow width optional status detail/last-saved/progress text may elide or hide, but goal input, Apply, and Save remain visible.

- [ ] **Step 1: Define narrow and normal layout expectations** — normal width shows status, saved time, count, goal/progress, save; at viewport under 900px remove redundant message width; under 760px use compact goal input and hide nonessential last-saved/progress detail.
- [ ] **Step 2: Implement adaptive footer** — use parent/editor width, not root width when a project drawer is open; reserve widths for goal input and Save before allowing status text to consume remaining space.
- [ ] **Step 3: Verify footer containment** — capture Quick Write and project at 720×560, 900×700, and 1100×800. Expected: footer bounds stay within window; Save and goal controls do not overlap or disappear.

## Task 6: 5テーマとライト／ダークのトークンを整合させる

**Files:**
- Modify: `src/src/bin/slint_app.rs` — MainWindow, PlotWindow, IdeaWindow palette properties, `FlatButton`, `MenuRow`, `PopupPanel`, and editor background/selection colors.

**Interfaces:**
- Consumes: existing `theme` integer 0..4 and `dark` bool passed to child windows.
- Produces: one documented palette mapping per theme; all custom UI uses consistent background/foreground/border/accent roles. Preserve OS-standard widget behavior if native colors cannot be overridden safely.

- [ ] **Step 1: Write palette-token tests/verification table** — enumerate all themes and light/dark expected canvas, paper, ink, muted, border, accent values; use unit tests only if tokens are moved into pure Rust.
- [ ] **Step 2: Consolidate visual use** — apply tokens to header, drawer, footer, dropdown/popups and project/plot/idea surfaces; preserve high contrast for text and selected items; avoid hard-coded previous theme colors in these surfaces.
- [ ] **Step 3: Verify palette matrix** — capture all five light themes and all five dark themes. Expected: manuscript surface remains distinct from canvas and all controls/text remain readable; record OS-native controls as a known limitation if applicable.

## Task 7: 統合表示検証とドキュメント

**Files:**
- Modify: `README.md` only where its current layout/limitations are stale.
- Verify: `src/src/bin/slint_app.rs`, tests, build output, virtual-desktop captures.

**Interfaces:**
- Consumes: outputs from Tasks 1–6.
- Produces: verified Quick Write/project screenshots, updated usage notes, no temporary settings or altered sample content.

- [ ] **Step 1: Build and run library tests** — `cd src && cargo check && cargo test --lib`; expected: both exit 0.
- [ ] **Step 2: Build to separate target** — `CARGO_TARGET_DIR=C:/Users/ryoxn/AppData/Local/Temp/opencode/nw-target cargo build`; expected: success without terminating user-owned app processes.
- [ ] **Step 3: Capture the visual matrix on a virtual desktop** — Quick Write/project, drawer closed/open, 720×560 and 1100×800, zoom 90/100/110/200, all 10 theme combinations; inspect each capture and UIA bounds for clipping, overlap, contrast, and content-width behavior.
- [ ] **Step 4: Update README** — describe the chapter drawer, centered writing surface, footer and zoom behavior; remove stale sidebar/status descriptions.
- [ ] **Step 5: Final workspace check** — remove test settings and restore sample data; verify `.gitignore` excludes mockups and `git status` contains only task-relevant files plus pre-existing user changes; do not commit.