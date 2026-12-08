import { useEffect, useState } from "react";
import { useCurrentEditor } from "@tiptap/react";
import { useEditorStore } from "../stores/editorStore";
import * as tauri from "../lib/tauri";
import {
  formatZoom,
  WINDOW_PRESETS,
  ZOOM_MAX,
  ZOOM_MIN,
  type WindowPresetName,
} from "../lib/displaySettings";
import { ExportDialog } from "./export/ExportDialog";
import { SearchDialog } from "./search/SearchDialog";
import { SyncDialog } from "./sync/SyncDialog";
import { ToolbarMenu, toolbarMenuItemClass, toolbarMenuDividerClass } from "./ToolbarMenus";

// 単語境界（空白・句読点・括弧類などの記号）
const WORD_BOUNDARY = /[\s\p{P}]/u;

export function Toolbar() {
  const mode = useEditorStore((s) => s.mode);
  const setMode = useEditorStore((s) => s.setMode);
  const newQuickWrite = useEditorStore((s) => s.newQuickWrite);
  const openQuickWrite = useEditorStore((s) => s.openQuickWrite);
  const createProject = useEditorStore((s) => s.createProject);
  const openProject = useEditorStore((s) => s.openProject);
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);
  const verticalWriting = useEditorStore((s) => s.verticalWriting);
  const toggleVertical = useEditorStore((s) => s.toggleVertical);
  const focusMode = useEditorStore((s) => s.focusMode);
  const toggleFocusMode = useEditorStore((s) => s.toggleFocusMode);
  const darkMode = useEditorStore((s) => s.darkMode);
  const toggleDarkMode = useEditorStore((s) => s.toggleDarkMode);
  const plotEnabled = useEditorStore((s) => s.plotEnabled);
  const setPlotEnabled = useEditorStore((s) => s.setPlotEnabled);
  const activeView = useEditorStore((s) => s.activeView);
  const setActiveView = useEditorStore((s) => s.setActiveView);
  const zoom = useEditorStore((s) => s.zoom);
  const zoomIn = useEditorStore((s) => s.zoomIn);
  const zoomOut = useEditorStore((s) => s.zoomOut);
  const resetZoom = useEditorStore((s) => s.resetZoom);
  const windowPreset = useEditorStore((s) => s.windowPreset);
  const setWindowPreset = useEditorStore((s) => s.setWindowPreset);

  const { editor } = useCurrentEditor();

  const [showProjectDialog, setShowProjectDialog] = useState(false);
  const [showPlotDialog, setShowPlotDialog] = useState(false);
  const [showExport, setShowExport] = useState(false);
  const [showSearch, setShowSearch] = useState(false);
  const [showSync, setShowSync] = useState(false);
  const [projectTitle, setProjectTitle] = useState("");
  const [projectAuthor, setProjectAuthor] = useState("");
  const [rubyText, setRubyText] = useState("");
  const [canUndo, setCanUndo] = useState(false);
  const [canRedo, setCanRedo] = useState(false);
  const [headingLevel, setHeadingLevel] = useState<number | null>(null);
  const [openMenu, setOpenMenu] = useState<string | null>(null);

  // Undo/Redo ボタンの有効状態と現在の見出しレベルを更新する
  useEffect(() => {
    if (!editor) return;
    const update = () => {
      setCanUndo(editor.can().undo());
      setCanRedo(editor.can().redo());
      setHeadingLevel(
        editor.isActive("heading")
          ? ((editor.getAttributes("heading").level as number | undefined) ?? null)
          : null,
      );
    };
    update();
    editor.on("transaction", update);
    editor.on("selectionUpdate", update);
    return () => {
      editor.off("transaction", update);
      editor.off("selectionUpdate", update);
    };
  }, [editor]);

  // メニューの外側クリック／Escapeで閉じる
  useEffect(() => {
    if (!openMenu) return;
    const onPointerDown = (e: PointerEvent) => {
      if (!(e.target as HTMLElement).closest("[data-toolbar-menu]")) {
        setOpenMenu(null);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpenMenu(null);
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [openMenu]);

  const handleOpenFile = async () => {
    try {
      const path = await tauri.pickOpenFile();
      if (!path) return;
      await openQuickWrite(path);
    } catch (e) {
      setStatusMessage(`ファイルを開けません: ${String(e)}`);
    }
  };

  const handleNewFile = () => {
    newQuickWrite();
    setStatusMessage("新規ファイル（未保存）");
  };

  const handleOpenProject = async () => {
    const path = await tauri.pickProjectFolder();
    if (!path) return;
    try {
      await openProject(path);
    } catch (e) {
      // プロジェクト未作成のフォルダなら作成ダイアログへ誘導
      setStatusMessage(`プロジェクトを開けません: ${String(e)}`);
      setShowProjectDialog(true);
    }
  };

  const handleCreateProject = async () => {
    const path = await tauri.pickProjectFolder();
    if (!path) return;
    try {
      await createProject(path, projectTitle || "無題のプロジェクト", projectAuthor);
      setShowProjectDialog(false);
      setProjectTitle("");
      setProjectAuthor("");
    } catch (e) {
      setStatusMessage(`プロジェクト作成失敗: ${String(e)}`);
    }
  };

  // ルビ: 現在の選択範囲に付ける
  const applyRubyToSelection = () => {
    if (!editor) return;
    const rt = rubyText.trim();
    if (!rt) {
      setStatusMessage("ルビのテキストを入力してください");
      return;
    }
    if (editor.state.selection.empty) {
      setStatusMessage("ルビを付けるテキストを選択してください（または「単語にルビ」を使ってください）");
      return;
    }
    editor.chain().focus().setRubyText({ rt }).run();
    setStatusMessage(`ルビを付けました: ${rt}`);
  };

  // ルビ: カーソル周辺の単語（空白・記号で区切られた連続範囲）に付ける
  const applyRubyToWord = () => {
    if (!editor) return;
    const rt = rubyText.trim();
    if (!rt) {
      setStatusMessage("ルビのテキストを入力してください");
      return;
    }
    const cursor = editor.state.selection.from;
    const found: { range: { from: number; to: number } | null } = { range: null };
    editor.state.doc.descendants((node, pos) => {
      if (found.range || !node.isText || !node.text) return;
      const text = node.text;
      const start = pos;
      const end = pos + text.length;
      if (cursor < start || cursor > end) return;
      let from = cursor;
      let to = cursor;
      while (from > start) {
        const ch = text[from - start - 1];
        if (!ch || WORD_BOUNDARY.test(ch)) break;
        from--;
      }
      while (to < end) {
        const ch = text[to - start];
        if (!ch || WORD_BOUNDARY.test(ch)) break;
        to++;
      }
      if (to > from) found.range = { from, to };
    });
    if (!found.range) {
      setStatusMessage("カーソル位置の単語を特定できませんでした");
      return;
    }
    editor.chain().focus().setTextSelection(found.range).setRubyText({ rt }).run();
    setStatusMessage(`ルビを付けました: ${rt}`);
  };

  const plainClass =
    "px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-40 disabled:cursor-not-allowed";

  const toggleMenu = (name: string) =>
    setOpenMenu((prev) => (prev === name ? null : name));
  const closeMenu = () => setOpenMenu(null);

  return (
    <>
      <header className="min-h-12 shrink-0 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 flex items-center justify-between gap-2 px-4 py-1 overflow-x-auto">
        <div className="flex items-center gap-2 shrink-0">
          <span className="font-semibold text-sm">Novel Writer</span>
          <div className="ml-2 flex items-center gap-1">
            <button
              onClick={() => {
                setMode("quick-write");
                newQuickWrite();
              }}
              className={mode === "quick-write" ? "bg-blue-600 text-white px-3 py-1 text-xs rounded whitespace-nowrap" : "bg-gray-200 dark:bg-gray-700 px-3 py-1 text-xs rounded whitespace-nowrap"}
            >
              Quick Write
            </button>
            <button
              onClick={() => setMode("project")}
              className={mode === "project" ? "bg-blue-600 text-white px-3 py-1 text-xs rounded whitespace-nowrap" : "bg-gray-200 dark:bg-gray-700 px-3 py-1 text-xs rounded whitespace-nowrap"}
            >
              プロジェクト
            </button>
          </div>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <ToolbarMenu label="ファイル" open={openMenu === "file"} onToggle={() => toggleMenu("file")}>
            {mode === "quick-write" ? (
              <>
                <button onClick={() => { handleNewFile(); closeMenu(); }} className={toolbarMenuItemClass}>
                  新規
                </button>
                <button onClick={() => { void handleOpenFile(); closeMenu(); }} className={toolbarMenuItemClass}>
                  開く
                </button>
              </>
            ) : (
              <>
                <button onClick={() => { void handleOpenProject(); closeMenu(); }} className={toolbarMenuItemClass}>
                  開く
                </button>
                <button onClick={() => { setShowProjectDialog(true); closeMenu(); }} className={toolbarMenuItemClass}>
                  新規プロジェクト
                </button>
              </>
            )}
            <div className={toolbarMenuDividerClass} />
            <button onClick={() => { setShowExport(true); closeMenu(); }} className={toolbarMenuItemClass} title="書き出し（Pixiv記法/青空文庫/EPUB/PDFなど）">
              エクスポート
            </button>
            <button onClick={() => { setShowSync(true); closeMenu(); }} className={toolbarMenuItemClass} title="フォルダ同期（競合解決つき）">
              同期
            </button>
          </ToolbarMenu>

          <ToolbarMenu label="書式" open={openMenu === "format"} onToggle={() => toggleMenu("format")}>
            <button onClick={() => editor?.commands.undo()} disabled={!editor || !canUndo} className={toolbarMenuItemClass} title="元に戻す (Ctrl+Z)">
              元に戻す
            </button>
            <button onClick={() => editor?.commands.redo()} disabled={!editor || !canRedo} className={toolbarMenuItemClass} title="やり直し (Ctrl+Shift+Z / Ctrl+Y)">
              やり直し
            </button>
            <div className={toolbarMenuDividerClass} />
            <button onClick={() => { editor?.commands.setParagraph(); closeMenu(); }} className={toolbarMenuItemClass} title="段落に戻す">
              <span className="w-4">{headingLevel === null ? "✓" : ""}</span>
              段落
            </button>
            <button onClick={() => { editor?.commands.toggleHeading({ level: 1 }); closeMenu(); }} className={toolbarMenuItemClass} title="見出し1 (Ctrl+Alt+1)">
              <span className="w-4">{headingLevel === 1 ? "✓" : ""}</span>
              見出し1
            </button>
            <button onClick={() => { editor?.commands.toggleHeading({ level: 2 }); closeMenu(); }} className={toolbarMenuItemClass} title="見出し2 (Ctrl+Alt+2)">
              <span className="w-4">{headingLevel === 2 ? "✓" : ""}</span>
              見出し2
            </button>
            <button onClick={() => { editor?.commands.toggleHeading({ level: 3 }); closeMenu(); }} className={toolbarMenuItemClass} title="見出し3 (Ctrl+Alt+3)">
              <span className="w-4">{headingLevel === 3 ? "✓" : ""}</span>
              見出し3
            </button>
            <div className={toolbarMenuDividerClass} />
            <div className="px-2 py-1 space-y-1">
              <label className="block text-xs text-gray-500 dark:text-gray-400">ルビ</label>
              <input
                className="w-full px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600"
                placeholder="ルビ"
                value={rubyText}
                onChange={(e) => setRubyText(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    applyRubyToSelection();
                  }
                }}
              />
              <div className="flex gap-1">
                <button onClick={applyRubyToSelection} className={plainClass} title="選択範囲にルビを付ける">
                  選択にルビ
                </button>
                <button onClick={applyRubyToWord} className={plainClass} title="カーソル周辺の単語にルビを付ける">
                  単語にルビ
                </button>
              </div>
            </div>
          </ToolbarMenu>

          <ToolbarMenu label="表示" open={openMenu === "view"} onToggle={() => toggleMenu("view")}>
            <button onClick={toggleVertical} className={toolbarMenuItemClass} title="縦書きモードの切替">
              <span className="w-4">{verticalWriting ? "✓" : ""}</span>
              縦書き
            </button>
            <button onClick={() => { toggleFocusMode(); closeMenu(); }} className={toolbarMenuItemClass} title="フォーカスモードの切替 (Escで終了)">
              <span className="w-4">{focusMode ? "✓" : ""}</span>
              フォーカス
            </button>
            <button onClick={toggleDarkMode} className={toolbarMenuItemClass} title="ダークモードの切替">
              <span className="w-4">{darkMode ? "✓" : ""}</span>
              ダーク
            </button>
            <div className={toolbarMenuDividerClass} />
            <div className="flex items-center gap-1 px-2 py-1">
              <button onClick={zoomOut} disabled={zoom <= ZOOM_MIN} className={plainClass} title="表示倍率を縮小 (Ctrl+-)" aria-label="表示倍率を縮小">
                −
              </button>
              <button onClick={resetZoom} className={plainClass + " min-w-12 text-center tabular-nums"} title="表示倍率を100%に戻す (Ctrl+0)">
                {formatZoom(zoom)}
              </button>
              <button onClick={zoomIn} disabled={zoom >= ZOOM_MAX} className={plainClass} title="表示倍率を拡大 (Ctrl++)" aria-label="表示倍率を拡大">
                ＋
              </button>
            </div>
            <div className="px-2 py-1">
              <label className="block text-xs text-gray-500 dark:text-gray-400">ウィンドウサイズ</label>
              <select
                value={windowPreset}
                onChange={(e) => setWindowPreset(e.target.value as WindowPresetName)}
                className="mt-1 w-full px-2 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
                title="ウィンドウサイズ"
                aria-label="ウィンドウサイズ"
              >
                {(Object.entries(WINDOW_PRESETS) as [WindowPresetName, (typeof WINDOW_PRESETS)[WindowPresetName]][]).map(([name, preset]) => (
                  <option key={name} value={name}>
                    {preset.label}（{preset.width}×{preset.height}）
                  </option>
                ))}
                {windowPreset === "custom" && <option value="custom">カスタム</option>}
              </select>
            </div>
          </ToolbarMenu>

          <ToolbarMenu label="ボード" open={openMenu === "board"} onToggle={() => toggleMenu("board")}>
            <button
              onClick={() => {
                if (!plotEnabled) setShowPlotDialog(true);
                else setActiveView(activeView === "plot" ? "write" : "plot");
                closeMenu();
              }}
              className={toolbarMenuItemClass}
              title="プロット管理の表示/非表示"
            >
              <span className="w-4">{plotEnabled && activeView === "plot" ? "✓" : ""}</span>
              {plotEnabled ? (activeView === "plot" ? "執筆に戻る" : "プロット") : "プロットを有効化"}
            </button>
            <button onClick={() => { setActiveView(activeView === "idea" ? "write" : "idea"); closeMenu(); }} className={toolbarMenuItemClass} title="アイデアボードの表示/非表示">
              <span className="w-4">{activeView === "idea" ? "✓" : ""}</span>
              アイデア
            </button>
          </ToolbarMenu>
        </div>

        <div className="flex items-center shrink-0">
          <button onClick={() => setShowSearch(true)} className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 whitespace-nowrap" title="全文検索">
            検索
          </button>
        </div>
      </header>

      {showExport && <ExportDialog onClose={() => setShowExport(false)} />}
      {showSearch && <SearchDialog onClose={() => setShowSearch(false)} />}
      {showSync && <SyncDialog onClose={() => setShowSync(false)} />}

      {showPlotDialog && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50">
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 w-96 space-y-3">
            <h3 className="font-semibold">プロット機能を有効化しますか？</h3>
            <p className="text-sm text-gray-600 dark:text-gray-300">
              章立てツリー・シーンカード・キャラクター・相関図・伏線管理などの
              プロット管理を使えるようにします。有効化しない場合は、執筆のみの
              シンプルな画面のままです。あとから無効化もできます。
            </p>
            <div className="flex justify-end gap-2">
              <button
                onClick={() => setShowPlotDialog(false)}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
              >
                キャンセル
              </button>
              <button
                onClick={() => {
                  setShowPlotDialog(false);
                  setPlotEnabled(true);
                  setActiveView("plot");
                }}
                className="px-3 py-1 text-xs rounded bg-blue-600 text-white"
              >
                有効化する
              </button>
            </div>
          </div>
        </div>
      )}
      {showProjectDialog && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50">
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 w-96 space-y-3">
            <h3 className="font-semibold">新規プロジェクト</h3>
            <input
              className="w-full px-3 py-2 border rounded dark:bg-gray-700 dark:border-gray-600"
              placeholder="タイトル"
              value={projectTitle}
              onChange={(e) => setProjectTitle(e.target.value)}
            />
            <input
              className="w-full px-3 py-2 border rounded dark:bg-gray-700 dark:border-gray-600"
              placeholder="著者"
              value={projectAuthor}
              onChange={(e) => setProjectAuthor(e.target.value)}
            />
            <p className="text-xs text-gray-500">
              次にフォルダ選択ダイアログが開きます。
            </p>
            <div className="flex justify-end gap-2">
              <button
                onClick={() => setShowProjectDialog(false)}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
              >
                キャンセル
              </button>
              <button
                onClick={handleCreateProject}
                className="px-3 py-1 text-xs rounded bg-blue-600 text-white"
              >
                作成
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}