import { useEffect } from "react";
import { Tiptap, useEditor } from "@tiptap/react";
import { createEditorExtensions } from "./lib/editorExtensions";
import { Toolbar } from "./components/Toolbar";
import { Sidebar } from "./components/Sidebar";
import { Editor } from "./components/Editor";
import { StatusBar } from "./components/StatusBar";
import { PlotBoard } from "./components/plot/PlotBoard";
import { IdeaBoard } from "./components/idea/IdeaBoard";
import { useEditorStore } from "./stores/editorStore";
import * as tauri from "./lib/tauri";
import {
  applyDisplayZoom,
  restoreSavedWindow,
  watchWindowState,
} from "./lib/windowControl";
import { presetNameForSize } from "./lib/displaySettings";

function App() {
  const openQuickWrite = useEditorStore((s) => s.openQuickWrite);
  const openProject = useEditorStore((s) => s.openProject);
  const darkMode = useEditorStore((s) => s.darkMode);
  const focusMode = useEditorStore((s) => s.focusMode);
  const activeView = useEditorStore((s) => s.activeView);
  const mode = useEditorStore((s) => s.mode);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);
  const zoom = useEditorStore((s) => s.zoom);

  const isQuick = mode === "quick-write";
  const initialContent = isQuick ? quickWriteContent : activeChapterContent;
  const placeholder = isQuick
    ? "ここに書き始めてください…"
    : activeChapterFile
      ? "章の本文を入力…"
      : "左のサイドバーから章を選択、または「新規」で作成してください";

  // エディタインスタンスは App で生成し、Tiptap コンテキスト経由で各部品から参照する
  const editor = useEditor({
    extensions: createEditorExtensions(placeholder),
    content: initialContent,
    contentType: "markdown",
    onUpdate: ({ editor }) => {
      const md = editor.getMarkdown();
      const s = useEditorStore.getState();
      if (s.mode === "quick-write") s.setQuickWriteContent(md);
      else s.setChapterContent(md);
    },
    editorProps: {
      attributes: {
        class:
          "prose prose-sm dark:prose-invert max-w-none focus:outline-none min-h-full px-6 py-6",
      },
    },
  });

  // 起動時にワークスペース状態を復帰（Quick Write をデフォルト）
  useEffect(() => {
    (async () => {
      try {
        const state = await tauri.getWorkspaceState();
        if (state.quickWritePath) {
          await openQuickWrite(state.quickWritePath);
        } else if (state.lastProjectPath) {
          await openProject(state.lastProjectPath);
        }
      } catch {
        // 初回起動時は何もしない（Quick Write の空エディタ）
      }
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // テーマ切替: <html> へ .dark クラスを付与/除去する
  useEffect(() => {
    document.documentElement.classList.toggle("dark", darkMode);
  }, [darkMode]);

  // 表示倍率の適用（起動時にも保存済み倍率が反映される）
  useEffect(() => {
    void applyDisplayZoom(zoom);
  }, [zoom]);

  // ウィンドウ状態の復元と、手動変更の保存・プリセット判定
  useEffect(() => {
    let cleanup: (() => void) | undefined;
    let cancelled = false;
    (async () => {
      await restoreSavedWindow();
      const stop = await watchWindowState((s) => {
        useEditorStore
          .getState()
          .setWindowPresetField(presetNameForSize(s.width, s.height));
      });
      if (cancelled) stop();
      else cleanup = stop;
    })();
    return () => {
      cancelled = true;
      cleanup?.();
    };
  }, []);

  // キーボードショートカット: Ctrl+S / Esc（フォーカス終了）
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const s = useEditorStore.getState();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (s.mode === "quick-write") s.saveQuickWrite();
        else s.saveChapter();
      } else if ((e.ctrlKey || e.metaKey) && (e.key === "+" || e.key === "=")) {
        e.preventDefault();
        s.zoomIn();
      } else if ((e.ctrlKey || e.metaKey) && (e.key === "-" || e.key === "_")) {
        e.preventDefault();
        s.zoomOut();
      } else if ((e.ctrlKey || e.metaKey) && e.key === "0") {
        e.preventDefault();
        s.resetZoom();
      } else if (e.key === "Escape" && s.focusMode) {
        s.toggleFocusMode();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  if (!editor) {
    return (
      <div className="h-full flex items-center justify-center bg-white dark:bg-gray-950 text-gray-900 dark:text-gray-100">
        <span className="text-sm text-gray-500">読み込み中…</span>
      </div>
    );
  }

  return (
    <Tiptap editor={editor}>
      <div className="h-full flex flex-col bg-white dark:bg-gray-950 text-gray-900 dark:text-gray-100">
        <Toolbar />
        <div className="flex-1 flex min-h-0">
          {!focusMode && activeView !== "plot" && activeView !== "idea" && <Sidebar />}
          <div
            className={`flex-1 flex min-w-0 ${activeView === "write" ? "" : "hidden"}`}
          >
            <Editor editor={editor} />
          </div>
          {activeView === "plot" && <PlotBoard />}
          {activeView === "idea" && <IdeaBoard />}
        </div>
        {!focusMode && <StatusBar />}
      </div>
    </Tiptap>
  );
}

export default App;