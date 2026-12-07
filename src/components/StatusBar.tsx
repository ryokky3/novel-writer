import { useEffect, useState } from "react";
import { useEditorStore } from "../stores/editorStore";

export function StatusBar() {
  const dirty = useEditorStore((s) => s.dirty);
  const saving = useEditorStore((s) => s.saving);
  const charCount = useEditorStore((s) => s.charCount);
  const charGoal = useEditorStore((s) => s.charGoal);
  const setCharGoal = useEditorStore((s) => s.setCharGoal);
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);
  const statusMessage = useEditorStore((s) => s.statusMessage);
  const lastSavedAt = useEditorStore((s) => s.lastSavedAt);
  const mode = useEditorStore((s) => s.mode);
  const quickWritePath = useEditorStore((s) => s.quickWritePath);
  const projectPath = useEditorStore((s) => s.projectPath);
  const quickWriteContent = useEditorStore((s) => s.quickWriteContent);
  const activeChapterContent = useEditorStore((s) => s.activeChapterContent);
  const saveQuickWrite = useEditorStore((s) => s.saveQuickWrite);
  const saveChapter = useEditorStore((s) => s.saveChapter);

  const [goalText, setGoalText] = useState("");

  useEffect(() => {
    setGoalText(charGoal !== null ? String(charGoal) : "");
  }, [charGoal]);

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

  const applyGoal = () => {
    const text = goalText.trim();
    if (text === "") {
      setCharGoal(null);
      setStatusMessage("字数目標を解除しました");
      return;
    }
    const n = Number.parseInt(text, 10);
    if (!Number.isFinite(n) || n <= 0) {
      setStatusMessage("字数目標には正の数値を入力してください");
      return;
    }
    setCharGoal(n);
    setStatusMessage(`字数目標を設定しました: ${n} 字`);
  };

  const goalProgress =
    charGoal !== null && charGoal > 0
      ? Math.min(100, Math.round((charCount / charGoal) * 100))
      : 0;

  const savedLabel = lastSavedAt
    ? `最終保存: ${new Date(lastSavedAt).toLocaleTimeString()}`
    : "未保存";

  return (
    <footer className="h-8 shrink-0 border-t border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 flex items-center justify-between px-4 text-xs text-gray-500 dark:text-gray-400">
      <div className="flex items-center gap-3 min-w-0">
        <span className="truncate">{statusMessage}</span>
        {dirty && <span className="text-amber-500 shrink-0">● 未保存の変更</span>}
        {saving && <span className="text-blue-500 shrink-0">保存中…</span>}
      </div>
      <div className="flex items-center gap-3 shrink-0">
        <span className="flex items-center gap-1">
          <input
            className="w-20 px-1.5 py-0.5 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 text-gray-700 dark:text-gray-200"
            placeholder="目標字数"
            inputMode="numeric"
            value={goalText}
            onChange={(e) => setGoalText(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                applyGoal();
              }
            }}
            title="Enter で目標を設定（空欄で解除）"
          />
          <button
            onClick={applyGoal}
            className="px-2 py-0.5 rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
          >
            設定
          </button>
          {charGoal !== null && (
            <button
              onClick={() => {
                setCharGoal(null);
                setGoalText("");
              }}
              className="px-1 py-0.5 rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              title="目標を解除"
            >
              ×
            </button>
          )}
        </span>
        {charGoal !== null && (
          <>
            <span className="inline-block w-24 h-2 rounded bg-gray-200 dark:bg-gray-700 overflow-hidden" title={`目標 ${charGoal} 字に対して ${goalProgress}%`}>
              <span className="block h-full bg-blue-500" style={{ width: `${goalProgress}%` }} />
            </span>
            <span className={charCount >= charGoal ? "text-green-600 dark:text-green-400" : ""}>
              {charCount >= charGoal
                ? `目標達成（+${charCount - charGoal}字）`
                : `目標まであと ${charGoal - charCount}字`}
            </span>
          </>
        )}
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