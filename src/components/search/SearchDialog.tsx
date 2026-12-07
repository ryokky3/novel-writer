import { useEffect, useMemo, useState } from "react";
import { useEditorStore } from "../../stores/editorStore";
import * as tauri from "../../lib/tauri";
import { searchInChapters, type SearchHit } from "../../lib/search";
import type { ChapterText } from "../../lib/plotGenerate";

export function SearchDialog({ onClose }: { onClose: () => void }) {
  const [texts, setTexts] = useState<ChapterText[]>([]);
  const [loaded, setLoaded] = useState(false);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<SearchHit[]>([]);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      const s = useEditorStore.getState();
      if (s.mode === "project" && s.projectPath) {
        const loadedTexts: ChapterText[] = [];
        for (const meta of s.chapters) {
          try {
            const full = await tauri.readChapter(s.projectPath, meta.fileName);
            loadedTexts.push({
              fileName: meta.fileName,
              title: full.meta.title,
              content: full.content,
            });
          } catch {
            // 読めなかった章はスキップ
          }
          if (cancelled) return;
        }
        if (!cancelled) {
          setTexts(loadedTexts);
          setLoaded(true);
        }
      } else {
        const baseName = s.quickWritePath
          ? (s.quickWritePath.split(/[\\/]/).pop()?.replace(/\.md$/i, "") ?? "無題")
          : "無題";
        setTexts([{ fileName: baseName, title: baseName, content: s.quickWriteContent }]);
        setLoaded(true);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!loaded) return;
    if (!query.trim()) {
      setResults([]);
      return;
    }
    setResults(searchInChapters(texts, query));
  }, [query, texts, loaded]);

  const totalChars = useMemo(
    () => texts.reduce((sum, t) => sum + t.content.replace(/\s/g, "").length, 0),
    [texts],
  );

  const jumpToHit = (hit: SearchHit) => {
    const s = useEditorStore.getState();
    s.setActiveView("write");
    if (s.mode === "project") {
      void s.openChapter(hit.fileName);
    }
    s.setPendingJump({ fileName: hit.fileName, query: hit.matchedText });
    onClose();
  };

  const highlight = (hit: SearchHit) => {
    const idx = hit.snippet.indexOf(hit.matchedText);
    if (idx < 0) return hit.snippet;
    return (
      <>
        {hit.snippet.slice(0, idx)}
        <mark className="bg-yellow-200 dark:bg-yellow-800 rounded-sm px-0.5">
          {hit.matchedText}
        </mark>
        {hit.snippet.slice(idx + hit.matchedText.length)}
      </>
    );
  };

  return (
    <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
      <div className="bg-white dark:bg-gray-800 rounded-lg w-[min(760px,96vw)] max-h-[92vh] flex flex-col">
        <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
          <h3 className="font-semibold text-sm">全文検索</h3>
          <button onClick={onClose} className="text-gray-400 hover:text-gray-600 px-1" title="閉じる">
            ×
          </button>
        </div>
        <div className="px-4 py-3 space-y-2">
          <input
            autoFocus
            className="w-full px-3 py-2 text-sm border rounded dark:bg-gray-700 dark:border-gray-600"
            placeholder={loaded ? "検索ワード（部分一致）" : "章を読み込み中…"}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            disabled={!loaded}
          />
          <p className="text-xs text-gray-500">
            {loaded
              ? `対象: ${texts.length}ファイル / ${totalChars}字（空白除く）${
                  query.trim() ? ` / ${results.length}件ヒット` : ""
                }`
              : "章を読み込んでいます…"}
          </p>
        </div>
        <div className="flex-1 min-h-0 overflow-auto px-4 pb-4">
          {loaded && query.trim() && results.length === 0 && (
            <p className="text-sm text-gray-500">一致する箇所はありませんでした。</p>
          )}
          <ul className="space-y-1">
            {results.map((hit, i) => (
              <li key={`${hit.fileName}-${hit.lineNumber}-${i}`}>
                <button
                  onClick={() => jumpToHit(hit)}
                  className="w-full text-left rounded border border-gray-200 dark:border-gray-700 px-3 py-2 hover:bg-gray-50 dark:hover:bg-gray-700/50"
                >
                  <span className="block text-xs text-gray-400 mb-0.5">
                    {hit.title}（{hit.lineNumber}行目）
                  </span>
                  <span className="block text-sm whitespace-pre-wrap break-words">
                    {highlight(hit)}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </div>
        <div className="px-4 py-3 border-t border-gray-200 dark:border-gray-700 flex justify-end">
          <button
            onClick={onClose}
            className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700"
          >
            閉じる
          </button>
        </div>
      </div>
    </div>
  );
}