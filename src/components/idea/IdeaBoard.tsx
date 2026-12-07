import { useEffect, useMemo, useState } from "react";
import { useEditorStore, newId } from "../../stores/editorStore";
import {
  IDEA_CATEGORIES,
  IDEA_STATUSES,
  filterIdeas,
  generateRandomPrompt,
} from "../../lib/ideaBoard";

const inputCls =
  "px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-full";
const smallBtn =
  "px-2 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 shrink-0";
const primaryBtn =
  "px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700 shrink-0 disabled:opacity-40";

function parseTags(text: string): string[] {
  return text
    .split(",")
    .map((t) => t.trim())
    .filter((t) => t.length > 0);
}

export function IdeaBoard() {
  const projectPath = useEditorStore((s) => s.projectPath);
  const mode = useEditorStore((s) => s.mode);
  const projectTitle = useEditorStore((s) => s.projectTitle);
  const ideas = useEditorStore((s) => s.ideas);
  const loadIdeas = useEditorStore((s) => s.loadIdeas);
  const addIdea = useEditorStore((s) => s.addIdea);
  const updateIdea = useEditorStore((s) => s.updateIdea);
  const deleteIdea = useEditorStore((s) => s.deleteIdea);
  const promoteIdea = useEditorStore((s) => s.promoteIdea);
  const setActiveView = useEditorStore((s) => s.setActiveView);
  const setMode = useEditorStore((s) => s.setMode);

  const [newContent, setNewContent] = useState("");
  const [newCategory, setNewCategory] = useState<string>("プロット");
  const [newTags, setNewTags] = useState("");
  const [filterCategory, setFilterCategory] = useState("all");
  const [filterTag, setFilterTag] = useState("");
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (projectPath && mode === "project") {
      void loadIdeas(projectPath);
    }
  }, [projectPath, mode, loadIdeas]);

  const filtered = useMemo(
    () => filterIdeas(ideas, { category: filterCategory, tag: filterTag, query }),
    [ideas, filterCategory, filterTag, query],
  );

  if (!projectPath || mode !== "project") {
    return (
      <main className="flex-1 flex flex-col items-center justify-center gap-3 p-6 text-center">
        <h2 className="font-semibold">アイデアボード</h2>
        <p className="text-sm text-gray-500">
          アイデアカードはプロジェクトごとに保存されます。
          プロジェクトを開くと使えます。
        </p>
        <div className="flex gap-2">
          <button onClick={() => setMode("project")} className={primaryBtn}>
            プロジェクトを開く
          </button>
          <button onClick={() => setActiveView("write")} className={smallBtn}>
            執筆に戻る
          </button>
        </div>
      </main>
    );
  }

  const handleAdd = () => {
    const content = newContent.trim();
    if (!content) return;
    addIdea({
      id: newId(),
      content,
      category: newCategory,
      tags: parseTags(newTags),
      status: "new",
    });
    setNewContent("");
    setNewTags("");
  };

  const handleRandomPrompt = () => {
    setNewContent(generateRandomPrompt());
    setNewCategory("プロット");
  };

  return (
    <main className="flex-1 flex flex-col min-w-0 bg-white dark:bg-gray-950">
      <div className="px-6 py-3 border-b border-gray-200 dark:border-gray-800 flex items-center justify-between gap-2 flex-wrap">
        <h1 className="text-base font-medium truncate">
          アイデアボード
          <span className="ml-2 text-xs text-gray-400">{projectTitle}</span>
        </h1>
        <button onClick={() => setActiveView("write")} className={smallBtn}>
          執筆に戻る
        </button>
      </div>

      <div className="flex-1 min-h-0 overflow-auto p-4 space-y-4">
        {/* 追加フォーム */}
        <div className="max-w-2xl rounded border border-gray-200 dark:border-gray-700 p-3 space-y-2 bg-gray-50 dark:bg-gray-900">
          <textarea
            className={inputCls}
            rows={3}
            placeholder="アイデアの内容（例: 月でパン屋を開く話）"
            value={newContent}
            onChange={(e) => setNewContent(e.target.value)}
          />
          <div className="flex gap-2 flex-wrap items-center">
            <select
              className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 shrink-0"
              value={newCategory}
              onChange={(e) => setNewCategory(e.target.value)}
              title="カテゴリ"
            >
              {IDEA_CATEGORIES.map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </select>
            <input
              className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-44"
              placeholder="タグ（カンマ区切り）"
              value={newTags}
              onChange={(e) => setNewTags(e.target.value)}
            />
            <button onClick={handleRandomPrompt} className={smallBtn} title="「もし〜なら？」形式のランダムプロンプトを入れる">
              ランダムプロンプト
            </button>
            <button onClick={handleAdd} disabled={!newContent.trim()} className={primaryBtn}>
              アイデアを追加
            </button>
          </div>
        </div>

        {/* フィルタ */}
        <div className="flex gap-2 flex-wrap items-center max-w-3xl">
          <button
            onClick={() => setFilterCategory("all")}
            className={`px-3 py-1 text-xs rounded ${
              filterCategory === "all"
                ? "bg-blue-600 text-white"
                : "bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
            }`}
          >
            すべて
          </button>
          {IDEA_CATEGORIES.map((c) => (
            <button
              key={c}
              onClick={() => setFilterCategory(c)}
              className={`px-3 py-1 text-xs rounded ${
                filterCategory === c
                  ? "bg-blue-600 text-white"
                  : "bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
              }`}
            >
              {c}
            </button>
          ))}
          <input
            className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-40"
            placeholder="タグで絞り込み"
            value={filterTag}
            onChange={(e) => setFilterTag(e.target.value)}
          />
          <input
            className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-48"
            placeholder="キーワード検索"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>

        {/* カード一覧 */}
        {ideas.length === 0 ? (
          <p className="text-sm text-gray-500">
            アイデアがありません。上のフォームから追加するか、ランダムプロンプトを試してください。
          </p>
        ) : filtered.length === 0 ? (
          <p className="text-sm text-gray-500">絞り込み条件に合うアイデアがありません。</p>
        ) : (
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {filtered.map((idea) => (
              <div
                key={idea.id}
                className="rounded border border-amber-200 dark:border-amber-800 bg-amber-50 dark:bg-gray-900 p-3 space-y-2"
              >
                <textarea
                  className={inputCls}
                  rows={3}
                  value={idea.content}
                  onChange={(e) => updateIdea(idea.id, { content: e.target.value })}
                />
                <div className="flex gap-1">
                  <select
                    className={inputCls}
                    value={idea.category}
                    onChange={(e) => updateIdea(idea.id, { category: e.target.value })}
                    title="カテゴリ"
                  >
                    {IDEA_CATEGORIES.map((c) => (
                      <option key={c} value={c}>
                        {c}
                      </option>
                    ))}
                    {!IDEA_CATEGORIES.includes(idea.category as (typeof IDEA_CATEGORIES)[number]) &&
                      idea.category && <option value={idea.category}>{idea.category}</option>}
                  </select>
                  <select
                    className={inputCls}
                    value={idea.status}
                    onChange={(e) => updateIdea(idea.id, { status: e.target.value })}
                    title="状態"
                  >
                    {IDEA_STATUSES.map((s) => (
                      <option key={s.value} value={s.value}>
                        {s.label}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => deleteIdea(idea.id)}
                    className="text-xs text-gray-400 hover:text-red-500 px-1 shrink-0"
                    title="削除"
                  >
                    ×
                  </button>
                </div>
                <input
                  key={`${idea.id}-${idea.tags.join(",")}`}
                  className={inputCls}
                  placeholder="タグ（カンマ区切り）"
                  defaultValue={idea.tags.join(", ")}
                  onBlur={(e) => updateIdea(idea.id, { tags: parseTags(e.target.value) })}
                />
                <div className="flex items-center gap-2">
                  <button
                    onClick={() => void promoteIdea(idea.id)}
                    disabled={idea.status === "promoted"}
                    className={`${primaryBtn} disabled:opacity-40`}
                    title="このアイデアから章を作って執筆を始める"
                  >
                    章として書き始める
                  </button>
                  {idea.status === "promoted" && (
                    <span className="text-xs text-green-600 dark:text-green-400">昇格済み</span>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </main>
  );
}