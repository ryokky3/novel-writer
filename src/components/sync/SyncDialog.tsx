import { useState } from "react";
import { useEditorStore } from "../../stores/editorStore";
import * as tauri from "../../lib/tauri";

type ConflictChoice = { relPath: string; choice: "local" | "sync" };

export function SyncDialog({ onClose }: { onClose: () => void }) {
  const projectPath = useEditorStore((s) => s.projectPath);
  const mode = useEditorStore((s) => s.mode);
  const syncFolder = useEditorStore((s) => s.syncFolder);
  const setSyncFolder = useEditorStore((s) => s.setSyncFolder);
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);
  const setMode = useEditorStore((s) => s.setMode);
  const [conflicts, setConflicts] = useState<ConflictChoice[]>([]);
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);

  const hasProject = Boolean(projectPath) && mode === "project";

  const pickFolder = async () => {
    const path = await tauri.pickProjectFolder();
    if (path) {
      setSyncFolder(path);
      setConflicts([]);
      setMessage("");
    }
  };

  const checkConflicts = async () => {
    if (!projectPath || !syncFolder) return;
    setBusy(true);
    try {
      const rels = await tauri.getSyncConflicts(projectPath, syncFolder);
      setConflicts(rels.map((relPath) => ({ relPath, choice: "local" as const })));
      setMessage(
        rels.length === 0
          ? "競合はありません"
          : `${rels.length}件の競合候補があります。各ファイルの扱いを選んでください`,
      );
    } catch (e) {
      setMessage(`競合チェックに失敗しました: ${String(e)}`);
    }
    setBusy(false);
  };

  const runSync = async () => {
    if (!projectPath || !syncFolder) return;
    setBusy(true);
    try {
      const toImport = conflicts
        .filter((c) => c.choice === "sync")
        .map((c) => c.relPath);
      let imported = 0;
      if (toImport.length > 0) {
        imported = await tauri.importFromSyncFolder(projectPath, syncFolder, toImport);
      }
      const copied = await tauri.syncToFolder(projectPath, syncFolder);
      const msg = `同期しました（コピー ${copied} ファイル${imported > 0 ? ` / 取り込み ${imported} ファイル` : ""}）`;
      setStatusMessage(msg);
      setMessage(msg);
      setConflicts([]);
    } catch (e) {
      setMessage(`同期に失敗しました: ${String(e)}`);
    }
    setBusy(false);
  };

  const setChoice = (relPath: string, choice: "local" | "sync") => {
    setConflicts((prev) =>
      prev.map((c) => (c.relPath === relPath ? { ...c, choice } : c)),
    );
  };

  const smallBtn =
    "px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 shrink-0 disabled:opacity-40";

  return (
    <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
      <div className="bg-white dark:bg-gray-800 rounded-lg w-[min(680px,96vw)] max-h-[92vh] flex flex-col">
        <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
          <h3 className="font-semibold text-sm">フォルダ同期</h3>
          <button onClick={onClose} className="text-gray-400 hover:text-gray-600 px-1" title="閉じる">
            ×
          </button>
        </div>

        {!hasProject ? (
          <div className="p-4 space-y-3">
            <p className="text-sm text-gray-600 dark:text-gray-300">
              同期はプロジェクトを開いてから使えます。
            </p>
            <div className="flex gap-2">
              <button onClick={() => setMode("project")} className="px-3 py-1 text-xs rounded bg-blue-600 text-white">
                プロジェクトモードへ
              </button>
              <button onClick={onClose} className={smallBtn}>
                閉じる
              </button>
            </div>
          </div>
        ) : (
          <>
            <div className="px-4 py-3 space-y-3 overflow-auto">
              <p className="text-xs text-gray-500 leading-relaxed">
                プロジェクトを同期先フォルダへコピーします。同期先にDropbox / OneDrive /
                Google Driveの同期フォルダを指定すれば、クラウド同期として使えます。
                同期先の方が新しく内容が異なるファイルは競合として表示されます。
              </p>
              <div>
                <p className="text-xs font-semibold text-gray-500 mb-1">同期先フォルダ</p>
                <p className="text-xs break-all mb-2">{syncFolder ?? "（未選択）"}</p>
                <div className="flex gap-2">
                  <button onClick={() => void pickFolder()} className={smallBtn}>
                    フォルダを選ぶ
                  </button>
                  {syncFolder && (
                    <button onClick={() => setSyncFolder(null)} className={smallBtn}>
                      解除
                    </button>
                  )}
                </div>
              </div>

              {conflicts.length > 0 && (
                <div className="space-y-1">
                  <p className="text-xs font-semibold text-gray-500">競合候補（ファイルごとの扱い）</p>
                  {conflicts.map((c) => (
                    <div
                      key={c.relPath}
                      className="rounded border border-amber-300 dark:border-amber-700 px-3 py-2 space-y-1"
                    >
                      <p className="text-xs font-medium break-all">{c.relPath}</p>
                      <div className="flex gap-4">
                        <label className="flex items-center gap-1.5 text-xs">
                          <input
                            type="radio"
                            name={`conflict-${c.relPath}`}
                            checked={c.choice === "local"}
                            onChange={() => setChoice(c.relPath, "local")}
                          />
                          ローカルを優先（上書き）
                        </label>
                        <label className="flex items-center gap-1.5 text-xs">
                          <input
                            type="radio"
                            name={`conflict-${c.relPath}`}
                            checked={c.choice === "sync"}
                            onChange={() => setChoice(c.relPath, "sync")}
                          />
                          同期先を取り込む
                        </label>
                      </div>
                    </div>
                  ))}
                </div>
              )}

              {message && <p className="text-xs text-gray-500">{message}</p>}
            </div>
            <div className="px-4 py-3 border-t border-gray-200 dark:border-gray-700 flex justify-end gap-2">
              <button onClick={onClose} className={smallBtn}>
                閉じる
              </button>
              <button
                onClick={() => void checkConflicts()}
                disabled={busy || !syncFolder}
                className={smallBtn}
              >
                競合をチェック
              </button>
              <button
                onClick={() => void runSync()}
                disabled={busy || !syncFolder}
                className="px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40 shrink-0"
              >
                同期を実行
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}