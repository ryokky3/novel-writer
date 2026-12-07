import { useEffect, useState } from "react";
import { EditorContent, type Editor as TiptapEditor } from "@tiptap/react";
import { useEditorStore } from "../stores/editorStore";
import { HistoryDialog } from "./history/HistoryDialog";

export function Editor({ editor }: { editor: TiptapEditor }) {
  const mode = useEditorStore((s) => s.mode);
  const verticalWriting = useEditorStore((s) => s.verticalWriting);
  const focusMode = useEditorStore((s) => s.focusMode);
  const toggleFocusMode = useEditorStore((s) => s.toggleFocusMode);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);
  const pendingJump = useEditorStore((s) => s.pendingJump);
  const clearPendingJump = useEditorStore((s) => s.clearPendingJump);
  const [showHistory, setShowHistory] = useState(false);

  const isQuick = mode === "quick-write";
  const value = isQuick ? quickWriteContent : activeChapterContent;

  // 外部からの内容変更（ファイルオープン等）をエディタに反映
  useEffect(() => {
    if (!editor) return;
    const current = editor.getMarkdown();
    if (value !== current) {
      editor.commands.setContent(value || "", { contentType: "markdown" });
    }
  }, [value, editor]);

  // 検索ジャンプ: 対象の章が開かれたら一致箇所を選択状態にする
  useEffect(() => {
    if (!editor || !pendingJump) return;
    if (!isQuick && pendingJump.fileName !== activeChapterFile) return;
    let found: { from: number; to: number } | null = null;
    editor.state.doc.descendants((node, pos) => {
      if (found || !node.isText || !node.text) return;
      const idx = node.text.indexOf(pendingJump.query);
      if (idx >= 0) {
        found = { from: pos + idx, to: pos + idx + pendingJump.query.length };
      }
    });
    if (found) {
      editor.chain().focus().setTextSelection(found).run();
    }
    clearPendingJump();
  }, [pendingJump, editor, activeChapterFile, isQuick, value, clearPendingJump]);

  const containerStyle: React.CSSProperties = verticalWriting
    ? {
        writingMode: "vertical-rl",
        textOrientation: "mixed",
        height: "100%",
        maxHeight: "100%",
      }
    : {};

  return (
    <>
    <main
      className={`flex-1 flex flex-col min-w-0 bg-white dark:bg-gray-950 ${
        focusMode ? "fixed inset-0 z-40" : ""
      }`}
    >
      <div className="px-6 py-3 border-b border-gray-200 dark:border-gray-800 flex items-center justify-between">
        <h1 className="text-base font-medium truncate">
          {isQuick
            ? "Quick Write"
            : activeChapterFile
              ? activeChapterFile
              : "プロジェクト"}
        </h1>
        <div className="flex items-center gap-2 shrink-0">
          {mode === "project" && activeChapterFile && (
            <button
              onClick={() => setShowHistory(true)}
              className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              title="自動バックアップ履歴"
            >
              履歴
            </button>
          )}
          <span className="text-xs text-gray-400">Markdown</span>
          {focusMode && (
            <button
              onClick={toggleFocusMode}
              className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              title="フォーカスモードを終了 (Esc)"
            >
              フォーカスを終了
            </button>
          )}
        </div>
      </div>
      <div className="flex-1 min-h-0 overflow-auto" style={containerStyle}>
        <EditorContent editor={editor} className="h-full" />
      </div>
    </main>
      {showHistory && mode === "project" && activeChapterFile && (
        <HistoryDialog fileName={activeChapterFile} onClose={() => setShowHistory(false)} />
      )}
    </>
  );
}