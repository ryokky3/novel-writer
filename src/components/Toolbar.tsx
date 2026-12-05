import { useState } from "react";
import { useEditorStore } from "../stores/editorStore";
import * as tauri from "../lib/tauri";

export function Toolbar() {
  const mode = useEditorStore((s) => s.mode);
  const setMode = useEditorStore((s) => s.setMode);
  const newQuickWrite = useEditorStore((s) => s.newQuickWrite);
  const openQuickWrite = useEditorStore((s) => s.openQuickWrite);
  const createProject = useEditorStore((s) => s.createProject);
  const openProject = useEditorStore((s) => s.openProject);
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);

  const [showProjectDialog, setShowProjectDialog] = useState(false);
  const [projectTitle, setProjectTitle] = useState("");
  const [projectAuthor, setProjectAuthor] = useState("");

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

  return (
    <>
      <header className="h-12 shrink-0 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900 flex items-center justify-between px-4">
        <div className="flex items-center gap-2">
          <span className="font-semibold text-sm">Novel Writer</span>
          <div className="ml-4 flex items-center gap-1">
            <button
              onClick={() => {
                setMode("quick-write");
                newQuickWrite();
              }}
              className={`px-3 py-1 text-xs rounded ${
                mode === "quick-write"
                  ? "bg-blue-600 text-white"
                  : "bg-gray-200 dark:bg-gray-700"
              }`}
            >
              Quick Write
            </button>
            <button
              onClick={() => setMode("project")}
              className={`px-3 py-1 text-xs rounded ${
                mode === "project"
                  ? "bg-blue-600 text-white"
                  : "bg-gray-200 dark:bg-gray-700"
              }`}
            >
              プロジェクト
            </button>
          </div>
        </div>
        <div className="flex items-center gap-2">
          {mode === "quick-write" ? (
            <>
              <button
                onClick={handleNewFile}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              >
                新規
              </button>
              <button
                onClick={handleOpenFile}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              >
                開く
              </button>
            </>
          ) : (
            <>
              <button
                onClick={handleOpenProject}
                className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              >
                開く
              </button>
              <button
                onClick={() => setShowProjectDialog(true)}
                className="px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700"
              >
                新規プロジェクト
              </button>
            </>
          )}
        </div>
      </header>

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
