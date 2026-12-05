import { useEffect } from "react";
import { useEditorStore } from "../stores/editorStore";

export function StatusBar() {
  const dirty = useEditorStore((s) => s.dirty);
  const saving = useEditorStore((s) => s.saving);
  const charCount = useEditorStore((s) => s.charCount);
  const statusMessage = useEditorStore((s) => s.statusMessage);
  const lastSavedAt = useEditorStore((s) => s.lastSavedAt);
  const mode = useEditorStore((s) => s.mode);
  const quickWritePath = useEditorStore((s) => s.quickWritePath);
  const projectPath = useEditorStore((s) => s.projectPath);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const saveQuickWrite = useEditorStore((s) => s.saveQuickWrite);
  const saveChapter = useEditorStore((s) => s.saveChapter);

  const isQuick = mode === "quick-write";
  const hasPath = isQuick ? !!quickWritePath : !!projectPath;

  // 自動保存（デバウンス 1.5s）
  useEffect(() => {
    if (!dirty || !hasPath) return;
    const timer = setTimeout(() => {
      if (isQuick) saveQuickWrite();
      else saveChapter();
    }, 1500);
    return () => clearTimeout(timer);
  }, [dirty, hasPath, isQuick, saveQuickWrite, saveChapter, quickWriteContent, activeChapterContent]);

  const savedLabel = lastSavedAt
    ? `最終保存: ${new Date(lastSavedAt).toLocaleTimeString()}`
    : "未保存";

  return (
    <footer className="h-8 shrink-0 border-t border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 flex items-center justify-between px-4 text-xs text-gray-500 dark:text-gray-400">
      <div className="flex items-center gap-3">
        <span>{statusMessage}</span>
        {dirty && <span className="text-amber-500">● 未保存の変更</span>}
        {saving && <span className="text-blue-500">保存中…</span>}
      </div>
      <div className="flex items-center gap-3">
        <span>{charCount} 字</span>
        <span>{savedLabel}</span>
        <button
          onClick={() => (isQuick ? saveQuickWrite() : saveChapter())}
          className="px-2 py-0.5 rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
        >
          保存 (Ctrl+S)
        </button>
      </div>
    </footer>
  );
}


