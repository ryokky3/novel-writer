import { useEffect, useMemo, useState } from "react";
import { marked } from "marked";
import { useEditorStore, newId } from "../../stores/editorStore";
import * as tauri from "../../lib/tauri";
import {
  DEFAULT_EXPORT_OPTIONS,
  buildExportText,
  countExportChars,
  loadExportProfiles,
  saveExportProfiles,
  type ExportChapterInput,
  type ExportFormatId,
  type ExportOptions,
  type ExportProfile,
} from "../../lib/exporter";

const FORMAT_LABELS: Array<{ id: ExportFormatId; label: string }> = [
  { id: "pixiv", label: "Pixiv記法" },
  { id: "writening", label: "Writening記法" },
  { id: "aozora", label: "青空文庫" },
  { id: "epub", label: "EPUB" },
  { id: "pdf", label: "PDF（印刷から保存）" },
  { id: "markdown", label: "Markdown" },
  { id: "text", label: "プレーンテキスト" },
];

const FORMAT_EXTENSIONS: Record<
  Exclude<ExportFormatId, "pdf">,
  { ext: string; name: string }
> = {
  pixiv: { ext: "txt", name: "Pixiv記法" },
  writening: { ext: "md", name: "Writening(Markdown)" },
  aozora: { ext: "txt", name: "青空文庫" },
  markdown: { ext: "md", name: "Markdown" },
  text: { ext: "txt", name: "プレーンテキスト" },
  epub: { ext: "epub", name: "EPUB電子書籍" },
};

function sanitizeFileBase(title: string): string {
  const cleaned = title.replace(/[\/:*?"<>|]/g, "_").trim();
  return cleaned.length > 0 ? cleaned : "untitled";
}

export function ExportDialog({ onClose }: { onClose: () => void }) {
  const setStatusMessage = useEditorStore((s) => s.setStatusMessage);
  const [format, setFormat] = useState<ExportFormatId>("pixiv");
  const [options, setOptions] = useState<ExportOptions>({ ...DEFAULT_EXPORT_OPTIONS });
  const [chapterTexts, setChapterTexts] = useState<ExportChapterInput[]>([]);
  const [selectedNames, setSelectedNames] = useState<string[]>([]);
  const [profiles, setProfiles] = useState<ExportProfile[]>(() => loadExportProfiles());
  const [selectedProfileId, setSelectedProfileId] = useState("");
  const [profileName, setProfileName] = useState("");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");

  // 書き出し対象の取得（プロジェクト章 or Quick Writeの単一ファイル）
  useEffect(() => {
    let cancelled = false;
    (async () => {
      const s = useEditorStore.getState();
      if (s.mode === "project" && s.projectPath) {
        const texts: ExportChapterInput[] = [];
        for (const meta of s.chapters) {
          try {
            const full = await tauri.readChapter(s.projectPath, meta.fileName);
            texts.push({ fileName: meta.fileName, title: full.meta.title, content: full.content });
          } catch {
            // 読めなかった章はスキップ
          }
          if (cancelled) return;
        }
        if (!cancelled) {
          setChapterTexts(texts);
          setSelectedNames(texts.map((t) => t.fileName));
        }
      } else {
        const baseName = s.quickWritePath
          ? (s.quickWritePath.split(/[\\/]/).pop()?.replace(/\.md$/i, "") ?? "無題")
          : "無題";
        const texts: ExportChapterInput[] = [
          { fileName: baseName, title: baseName, content: s.quickWriteContent },
        ];
        setChapterTexts(texts);
        setSelectedNames(texts.map((t) => t.fileName));
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const project = useMemo(() => {
    const s = useEditorStore.getState();
    if (s.mode === "project") {
      return { title: s.projectTitle || "無題", author: s.projectAuthor };
    }
    const baseName = s.quickWritePath
      ? (s.quickWritePath.split(/[\\/]/).pop()?.replace(/\.md$/i, "") ?? "無題")
      : "無題";
    return { title: baseName, author: "" };
  }, []);

  const selectedChapters = useMemo(
    () => chapterTexts.filter((c) => selectedNames.includes(c.fileName)),
    [chapterTexts, selectedNames],
  );

  const { previewText, pdfHtml } = useMemo(() => {
    if (format === "epub") {
      const lines = selectedChapters.map((c, i) => `${i + 1}. ${c.title}`);
      return {
        previewText: `${project.title}（EPUB）\n\n${lines.join("\n")}`,
        pdfHtml: "",
      };
    }
    const textFormat: Exclude<ExportFormatId, "epub" | "pdf"> =
      format === "pdf" ? "markdown" : format;
    const text = buildExportText(textFormat, project, selectedChapters, options);
    let html = "";
    if (format === "pdf") {
      try {
        html = marked.parse(text, { async: false }) as string;
      } catch {
        html = "";
      }
    }
    return { previewText: text, pdfHtml: html };
  }, [format, project, selectedChapters, options]);

  const toggleChapter = (fileName: string) => {
    setSelectedNames((prev) =>
      prev.includes(fileName) ? prev.filter((n) => n !== fileName) : [...prev, fileName],
    );
  };

  const applyProfile = (id: string) => {
    setSelectedProfileId(id);
    const profile = profiles.find((p) => p.id === id);
    if (!profile) return;
    setFormat(profile.format);
    setOptions({ ...DEFAULT_EXPORT_OPTIONS, ...profile.options });
  };

  const handleSaveProfile = () => {
    const name = profileName.trim();
    if (!name) return;
    const profile: ExportProfile = {
      id: newId(),
      name,
      format,
      options,
    };
    const next = [...profiles, profile];
    setProfiles(next);
    saveExportProfiles(next);
    setSelectedProfileId(profile.id);
    setProfileName("");
    setMessage(`プロファイルを保存しました: ${name}`);
  };

  const handleDeleteProfile = () => {
    if (!selectedProfileId) return;
    const next = profiles.filter((p) => p.id !== selectedProfileId);
    setProfiles(next);
    saveExportProfiles(next);
    setSelectedProfileId("");
    setMessage("プロファイルを削除しました");
  };

  const runExport = async () => {
    if (selectedChapters.length === 0) {
      setMessage("エクスポートする章を選択してください");
      return;
    }
    if (format === "pdf") {
      setMessage("印刷ダイアログで「PDFとして保存」を選んでください");
      window.print();
      return;
    }
    setBusy(true);
    setMessage("");
    try {
      const { ext, name } = FORMAT_EXTENSIONS[format];
      const path = await tauri.pickSaveExportFile(
        `${sanitizeFileBase(project.title)}.${ext}`,
        ext,
        name,
      );
      if (!path) {
        setBusy(false);
        return;
      }
      if (format === "epub") {
        await tauri.exportEpub(
          path,
          project.title,
          project.author,
          selectedChapters.map((c) => ({ title: c.title, content: c.content })),
        );
      } else {
        await tauri.saveSingleFile(path, previewText);
      }
      const label = path.split(/[\\/]/).pop() ?? path;
      const msg = `エクスポートしました: ${label}`;
      setStatusMessage(msg);
      setMessage(msg);
    } catch (e) {
      setMessage(`エクスポート失敗: ${String(e)}`);
    }
    setBusy(false);
  };

  const checkboxCls = "flex items-center gap-2 text-xs";

  return (
    <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
      <div className="bg-white dark:bg-gray-800 rounded-lg w-[min(900px,96vw)] max-h-[92vh] flex flex-col">
        <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
          <h3 className="font-semibold text-sm">エクスポート</h3>
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-gray-600 px-1"
            title="閉じる"
          >
            ×
          </button>
        </div>

        <div className="flex-1 min-h-0 grid md:grid-cols-[300px_1fr] gap-0 overflow-hidden">
          {/* 設定側 */}
          <div className="p-4 space-y-4 overflow-auto border-r border-gray-200 dark:border-gray-700">
            <div>
              <label className="block text-xs font-semibold text-gray-500 mb-1">形式</label>
              <select
                className="w-full px-2 py-1 text-sm border rounded dark:bg-gray-700 dark:border-gray-600"
                value={format}
                onChange={(e) => setFormat(e.target.value as ExportFormatId)}
              >
                {FORMAT_LABELS.map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="space-y-1.5">
              <p className="text-xs font-semibold text-gray-500">オプション</p>
              <label className={checkboxCls}>
                <input
                  type="checkbox"
                  checked={options.includeHeader}
                  disabled={format === "epub" || format === "pdf"}
                  onChange={(e) => setOptions({ ...options, includeHeader: e.target.checked })}
                />
                作品タイトルを含める
              </label>
              <label className={checkboxCls}>
                <input
                  type="checkbox"
                  checked={options.includeToc}
                  disabled={format !== "pixiv"}
                  onChange={(e) => setOptions({ ...options, includeToc: e.target.checked })}
                />
                [toc]（目次）を含める（Pixiv）
              </label>
              <label className={checkboxCls}>
                <input
                  type="checkbox"
                  checked={options.keepRuby}
                  disabled={format !== "writening"}
                  onChange={(e) => setOptions({ ...options, keepRuby: e.target.checked })}
                />
                ルビを残す（Writening）
              </label>
            </div>

            <div className="space-y-1.5">
              <p className="text-xs font-semibold text-gray-500">対象の章</p>
              {chapterTexts.length === 0 ? (
                <p className="text-xs text-gray-400">読み込み中…</p>
              ) : (
                chapterTexts.map((c) => (
                  <label key={c.fileName} className={checkboxCls}>
                    <input
                      type="checkbox"
                      checked={selectedNames.includes(c.fileName)}
                      onChange={() => toggleChapter(c.fileName)}
                    />
                    <span className="truncate flex-1">{c.title}</span>
                    <span className="text-gray-400 shrink-0">
                      {countExportChars(c.content)}字
                    </span>
                  </label>
                ))
              )}
            </div>

            <div className="space-y-1.5">
              <p className="text-xs font-semibold text-gray-500">プロファイル</p>
              <div className="flex gap-1">
                <select
                  className="flex-1 px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 min-w-0"
                  value={selectedProfileId}
                  onChange={(e) => applyProfile(e.target.value)}
                >
                  <option value="">（選択）</option>
                  {profiles.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
                <button
                  onClick={handleDeleteProfile}
                  disabled={!selectedProfileId}
                  className="px-2 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-40 shrink-0"
                  title="選択中のプロファイルを削除"
                >
                  削除
                </button>
              </div>
              <div className="flex gap-1">
                <input
                  className="flex-1 px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 min-w-0"
                  placeholder="プロファイル名"
                  value={profileName}
                  onChange={(e) => setProfileName(e.target.value)}
                />
                <button
                  onClick={handleSaveProfile}
                  disabled={!profileName.trim()}
                  className="px-2 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-40 shrink-0"
                >
                  保存
                </button>
              </div>
            </div>
          </div>

          {/* プレビュー側 */}
          <div className="p-4 flex flex-col min-h-0">
            <p className="text-xs text-gray-500 mb-2 shrink-0">
              {FORMAT_LABELS.find((f) => f.id === format)?.label} / {selectedChapters.length}
              章 / {countExportChars(previewText)}字（空白除く）
            </p>
            {format === "pdf" ? (
              <div className="flex-1 min-h-0 overflow-auto border rounded dark:border-gray-600 p-4 bg-white">
                <div
                  id="export-print-area"
                  className="prose prose-sm dark:prose-invert max-w-none"
                  // 変換対象はユーザー自身の原稿のみ
                  dangerouslySetInnerHTML={{ __html: pdfHtml }}
                />
              </div>
            ) : (
              <pre className="flex-1 min-h-0 overflow-auto border rounded dark:border-gray-600 p-3 text-xs whitespace-pre-wrap break-words bg-gray-50 dark:bg-gray-900">
                {previewText}
              </pre>
            )}
          </div>
        </div>

        <div className="px-4 py-3 border-t border-gray-200 dark:border-gray-700 flex items-center justify-between gap-2">
          <span className="text-xs text-gray-500 truncate">{message}</span>
          <div className="flex gap-2 shrink-0">
            <button
              onClick={onClose}
              className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
            >
              閉じる
            </button>
            <button
              onClick={() => void runExport()}
              disabled={busy || selectedChapters.length === 0}
              className="px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-40"
            >
              {format === "pdf" ? "印刷してPDF保存" : "エクスポート"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}