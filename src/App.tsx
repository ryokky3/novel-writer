import { useEffect } from "react";
import { Tiptap, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import Placeholder from "@tiptap/extension-placeholder";
import Typography from "@tiptap/extension-typography";
import Underline from "@tiptap/extension-underline";
import RubyText from "@tiptap/extension-ruby-text";
import { Toolbar } from "./components/Toolbar";
import { Sidebar } from "./components/Sidebar";
import { Editor } from "./components/Editor";
import { StatusBar } from "./components/StatusBar";
import { useEditorStore } from "./stores/editorStore";
import * as tauri from "./lib/tauri";

function App() {
  const openQuickWrite = useEditorStore((s) => s.openQuickWrite);
  const openProject = useEditorStore((s) => s.openProject);
  const darkMode = useEditorStore((s) => s.darkMode);
  const focusMode = useEditorStore((s) => s.focusMode);
  const mode = useEditorStore((s) => s.mode);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);

  const isQuick = mode === "quick-write";
  const initialContent = isQuick ? quickWriteContent : activeChapterContent;
  const placeholder = isQuick
    ? "ここに書き始めてください…"
    : activeChapterFile
      ? "章の本文を入力…"
      : "左のサイドバーから章を選択、または「新規」で作成してください";

  // エディタインスタンスは App で生成し、Tiptap コンテキスト経由で各部品から参照する
  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        // 履歴（Undo/Redo）は StarterKit に含まれる
      }),
      Markdown,
      Placeholder.configure({ placeholder }),
      Typography,
      Underline,
      RubyText.configure({ allowClickToEdit: true }),
    ],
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

  // キーボードショートカット: Ctrl+S / Esc（フォーカス終了）
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const s = useEditorStore.getState();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (s.mode === "quick-write") s.saveQuickWrite();
        else s.saveChapter();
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
          {!focusMode && <Sidebar />}
          <Editor editor={editor} />
        </div>
        {!focusMode && <StatusBar />}
      </div>
    </Tiptap>
  );
}

export default App;