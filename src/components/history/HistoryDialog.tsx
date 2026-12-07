import { useEffect, useState } from "react";
import { useEditorStore } from "../../stores/editorStore";
import * as tauri from "../../lib/tauri";

export function HistoryDialog({
  fileName,
  onClose,
}: {
  fileName: string;
  onClose: () => void;
}) {
  const projectPath = useEditorStore((s) => s.projectPath);
  const openChapter = useEditorStore((s) => s.openChapter);
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);
  const [entries, setEntries] = useState<tauri.HistoryEntry[]>([]);
  const [selectedId, setSelectedId] = useState<string>("");
  const [preview, setPreview] = useState("");
  const [confirming, setConfirming] = useState(false);
  const [message, setMessage] = useState("");

  const loadList = async () => {
    if (!projectPath) return;
    try {
      const list = await tauri.listHistory(projectPath, fileName);
      setEntries(list);
      if (list.length === 0) {
        setSelectedId("");
        setPreview("");
      }
    } catch (e) {
      setMessage(`履歴の読み込みに失敗しました: ${String(e)}`);
    }
  };

  useEffect(() => {
    void loadList();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [projectPath, fileName]);

  const selectEntry = async (id: string) => {
    if (!projectPath) return;
    setSelectedId(id);
    setConfirming(false);
    try {
      setPreview(await tauri.readHistory(projectPath, id));
    } catch (e) {
      setMessage(`履歴の読み込みに失敗しました: ${String(e)}`);
    }
  };

  const handleRestore = async () => {
    if (!projectPath || !selectedId) return;
    if (!confirming) {
      setConfirming(true);
      return;
    }
    try {
      await tauri.restoreHistory(projectPath, fileName, selectedId);
      await openChapter(fileName);
      setStatusMessage("履歴から復元しました");
      onClose();
    } catch (e) {
      setMessage(`復元に失敗しました: ${String(e)}`);
      setConfirming(false);
    }
  };

  const formatDate = (iso: string) => iso.replace("T", " ").slice(0, 19);

  return (
    <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
      <div className="bg-white dark:bg-gray-800 rounded-lg w-[min(820px,96vw)] max-h-[92vh] flex flex-col">
        <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
          <h3 className="font-semibold text-sm truncate">履歴: {fileName}</h3>
          <button onClick={onClose} className="text-gray-400 hover:text-gray-600 px-1" title="閉じる">
            ×
          </button>
        </div>
        <div className="flex-1 min-h-0 grid md:grid-cols-[240px_1fr] overflow-hidden">
          <div className="overflow-auto border-r border-gray-200 dark:border-gray-700 p-2">
            {entries.length === 0 ? (
              <p className="text-xs text-gray-500 p-2">
                履歴はありません。章を上書き保存すると、保存前の内容が自動で残ります（最大20世代）。
              </p>
            ) : (
              <ul className="space-y-1">
                {entries.map((e) => (
                  <li key={e.id}>
                    <button
                      onClick={() => void selectEntry(e.id)}
                      className={`w-full text-left rounded px-2 py-1.5 text-xs ${
                        selectedId === e.id
                          ? "bg-blue-600 text-white"
                          : "hover:bg-gray-100 dark:hover:bg-gray-700"
                      }`}
                    >
                      <span className="block">{formatDate(e.createdAt)}</span>
                      <span className={selectedId === e.id ? "text-blue-100" : "text-gray-400"}>
                        {e.size} バイト
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
          <div className="flex flex-col min-h-0">
            <pre className="flex-1 min-h-0 overflow-auto p-3 text-xs whitespace-pre-wrap break-words bg-gray-50 dark:bg-gray-900">
              {preview || "左から履歴を選ぶと内容を確認できます。"}
            </pre>
            {message && <p className="px-3 py-1 text-xs text-gray-500">{message}</p>}
            <div className="px-3 py-2 border-t border-gray-200 dark:border-gray-700 flex items-center justify-between gap-2">
              <span className="text-xs text-gray-500">
                {confirming
                  ? "現在の内容も履歴に保存したうえで復元します。よろしいですか？"
                  : ""}
              </span>
              <div className="flex gap-2 shrink-0">
                {confirming && (
                  <button
                    onClick={() => setConfirming(false)}
                    className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
                  >
                    やめる
                  </button>
                )}
                <button
                  onClick={() => void handleRestore()}
                  disabled={!selectedId}
                  className="px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40"
                >
                  {confirming ? "復元を実行" : "この内容に復元"}
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}