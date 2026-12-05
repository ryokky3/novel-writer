import { useState } from "react";
import { useEditorStore } from "../stores/editorStore";

export function Sidebar() {
  const mode = useEditorStore((s) => s.mode);
  const projectPath = useEditorStore((s) => s.projectPath);
  const projectTitle = useEditorStore((s) => s.projectTitle);
  const chapters = useEditorStore((s) => s.chapters);
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);
  const openChapter = useEditorStore((s) => s.openChapter);
  const newChapter = useEditorStore((s) => s.newChapter);
  const deleteChapter = useEditorStore((s) => s.deleteChapter);

  const [pendingDelete, setPendingDelete] = useState<string | null>(null);
  const pendingDeleteChapter = chapters.find((c) => c.fileName === pendingDelete);

  if (mode === "quick-write") {
    return (
      <aside className="w-64 shrink-0 border-r border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 p-4">
        <h2 className="text-sm font-semibold text-gray-500 dark:text-gray-400 mb-3">
          Quick Write
        </h2>
        <p className="text-xs text-gray-500 dark:text-gray-400 leading-relaxed">
          単一の Markdown ファイルを直接編集するモードです。
          プロジェクト概念は介在しません。
        </p>
      </aside>
    );
  }

  return (
    <aside className="w-64 shrink-0 border-r border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 flex flex-col">
      <div className="p-4 border-b border-gray-200 dark:border-gray-700">
        <h2 className="text-sm font-semibold truncate">
          {projectTitle || "無題のプロジェクト"}
        </h2>
        <p className="text-xs text-gray-500 dark:text-gray-400 truncate mt-1">
          {projectPath ?? "未保存"}
        </p>
      </div>
      <div className="flex-1 overflow-auto p-2">
        <div className="flex items-center justify-between mb-2 px-2">
          <span className="text-xs font-semibold text-gray-500 dark:text-gray-400">
            章一覧
          </span>
          <button
            onClick={() => newChapter()}
            disabled={!projectPath}
            className="text-xs px-2 py-0.5 rounded bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
            title={projectPath ? "新しい章" : "プロジェクトを開くと作成できます"}
          >
            + 新規
          </button>
        </div>
        <ul className="space-y-1">
          {chapters.map((c) => (
            <li key={c.fileName}>
              <button
                onClick={() => openChapter(c.fileName)}
                className={`w-full text-left px-2 py-1.5 rounded text-sm truncate ${
                  activeChapterFile === c.fileName
                    ? "bg-blue-100 dark:bg-blue-900/40 text-blue-700 dark:text-blue-300"
                    : "hover:bg-gray-200 dark:hover:bg-gray-800"
                }`}
                title={c.fileName}
              >
                {c.title}
                <span className="ml-2 text-xs text-gray-400">{c.charCount}字</span>
              </button>
              <button
                onClick={() => setPendingDelete(c.fileName)}
                className="ml-1 text-xs text-gray-400 hover:text-red-500"
                title="削除"
              >
                ×
              </button>
            </li>
          ))}
          {chapters.length === 0 && (
            <li className="text-xs text-gray-400 px-2 py-1">章がありません</li>
          )}
        </ul>
      </div>

      {pendingDelete && pendingDeleteChapter && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50">
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 w-96 space-y-3">
            <h3 className="font-semibold">章を削除</h3>
            <p className="text-sm">
              「{pendingDeleteChapter.title}」を削除します。よろしいですか？
            </p>
            <div className="flex justify-end gap-2">
              <button
                onClick={() => setPendingDelete(null)}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
              >
                キャンセル
              </button>
              <button
                onClick={() => {
                  setPendingDelete(null);
                  deleteChapter(pendingDeleteChapter.fileName);
                }}
                className="px-3 py-1 text-xs rounded bg-red-600 text-white hover:bg-red-700"
              >
                削除
              </button>
            </div>
          </div>
        </div>
      )}
    </aside>
  );
}
