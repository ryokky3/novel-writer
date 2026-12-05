import { useEffect } from "react";
import { useEditor, EditorContent } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import Placeholder from "@tiptap/extension-placeholder";
import Typography from "@tiptap/extension-typography";
import Underline from "@tiptap/extension-underline";
import { useEditorStore } from "../stores/editorStore";

export function Editor() {
  const mode = useEditorStore((s) => s.mode);
  const verticalWriting = useEditorStore((s) => s.verticalWriting);
  const focusMode = useEditorStore((s) => s.focusMode);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const setQuickWriteContent = useEditorStore((s) => s.setQuickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const setChapterContent = useEditorStore((s) => s.setChapterContent);
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);

  const isQuick = mode === "quick-write";
  const value = isQuick ? quickWriteContent : activeChapterContent;
  const onChange = isQuick ? setQuickWriteContent : setChapterContent;

  const placeholder = isQuick
    ? "ここに書き始めてください…"
    : activeChapterFile
      ? "章の本文を入力…"
      : "左のサイドバーから章を選択、または「新規」で作成してください";

  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        // 履歴（Undo/Redo）は StarterKit に含まれる
      }),
      Markdown,
      Placeholder.configure({ placeholder }),
      Typography,
      Underline,
    ],
    content: value,
    contentType: "markdown",
    onUpdate: ({ editor }) => {
      const md = editor.getMarkdown();
      onChange(md);
    },
    editorProps: {
      attributes: {
        class:
          "prose prose-sm dark:prose-invert max-w-none focus:outline-none min-h-full px-6 py-6",
      },
    },
  });

  // 外部からの内容変更（ファイルオープン等）をエディタに反映
  useEffect(() => {
    if (!editor) return;
    const current = editor.getMarkdown();
    if (value !== current) {
      editor.commands.setContent(value || "", { contentType: "markdown" });
    }
  }, [value, editor]);

  // プレースホルダー更新
  useEffect(() => {
    if (!editor) return;
    // placeholder extension の更新は再生成が必要なため、ここでは何もしない
  }, [placeholder, editor]);

  const containerStyle: React.CSSProperties = verticalWriting
    ? {
        writingMode: "vertical-rl",
        textOrientation: "mixed",
        height: "100%",
        maxHeight: "100%",
      }
    : {};

  return (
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
        <span className="text-xs text-gray-400">Markdown</span>
      </div>
      <div className="flex-1 min-h-0 overflow-auto" style={containerStyle}>
        <EditorContent editor={editor} className="h-full" />
      </div>
    </main>
  );
}