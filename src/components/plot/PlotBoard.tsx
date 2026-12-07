import { useEffect, useMemo, useState } from "react";
import { DndContext, closestCenter, type DragEndEvent } from "@dnd-kit/core";
import {
  SortableContext,
  arrayMove,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { Background, Controls, ReactFlow, type Edge, type Node } from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { useEditorStore, newId } from "../../stores/editorStore";
import { PLOT_TEMPLATES } from "../../lib/plotGenerate";
import type { ChapterMeta } from "../../lib/tauri";

const inputCls =
  "px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-full";
const smallBtn =
  "px-2 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 shrink-0";
const primaryBtn =
  "px-3 py-1 text-xs rounded bg-blue-600 text-white hover:bg-blue-700 shrink-0";

const CHARACTER_ROLES = ["主人公", "ヒロイン", "脇役", "敵役", "その他"] as const;

function chapterTitle(chapters: ChapterMeta[], fileName: string | null): string {
  if (!fileName) return "（未選択）";
  return chapters.find((c) => c.fileName === fileName)?.title ?? fileName;
}

function parseTags(text: string): string[] {
  return text
    .split(",")
    .map((t) => t.trim())
    .filter((t) => t.length > 0);
}

type TabId = "chapters" | "scenes" | "characters" | "graph" | "foreshadowing" | "generate";

const TABS: Array<{ id: TabId; label: string }> = [
  { id: "chapters", label: "章立てツリー" },
  { id: "scenes", label: "シーンカード" },
  { id: "characters", label: "キャラクター" },
  { id: "graph", label: "相関図" },
  { id: "foreshadowing", label: "伏線管理" },
  { id: "generate", label: "逆生成・テンプレート" },
];

export function PlotBoard() {
  const projectPath = useEditorStore((s) => s.projectPath);
  const mode = useEditorStore((s) => s.mode);
  const projectTitle = useEditorStore((s) => s.projectTitle);
  const setActiveView = useEditorStore((s) => s.setActiveView);
  const setPlotEnabled = useEditorStore((s) => s.setPlotEnabled);
  const setMode = useEditorStore((s) => s.setMode);
  const [tab, setTab] = useState<TabId>("chapters");

  if (!projectPath || mode !== "project") {
    return (
      <main className="flex-1 flex flex-col items-center justify-center gap-3 p-6 text-center">
        <h2 className="font-semibold">プロット管理</h2>
        <p className="text-sm text-gray-500">
          プロット機能はプロジェクトを開くと使えます。
          Quick Write では執筆のみで完結します。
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

  return (
    <main className="flex-1 flex flex-col min-w-0 bg-white dark:bg-gray-950">
      <div className="px-6 py-3 border-b border-gray-200 dark:border-gray-800 flex items-center justify-between gap-2 flex-wrap">
        <h1 className="text-base font-medium truncate">
          プロット管理
          <span className="ml-2 text-xs text-gray-400">{projectTitle}</span>
        </h1>
        <div className="flex items-center gap-2 shrink-0">
          <button onClick={() => setActiveView("write")} className={smallBtn}>
            執筆に戻る
          </button>
          <button
            onClick={() => setPlotEnabled(false)}
            className="px-2 py-1 text-xs rounded text-red-500 hover:bg-red-50 dark:hover:bg-red-900/20 shrink-0"
          >
            プロット機能を無効化
          </button>
        </div>
      </div>
      <div className="px-4 py-2 border-b border-gray-200 dark:border-gray-800 flex gap-1 flex-wrap">
        {TABS.map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id)}
            className={`px-3 py-1 text-xs rounded ${
              tab === t.id
                ? "bg-blue-600 text-white"
                : "bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>
      <div className="flex-1 min-h-0 overflow-auto p-4">
        {tab === "chapters" && <ChapterTree />}
        {tab === "scenes" && <ScenesBoard />}
        {tab === "characters" && <CharactersBoard />}
        {tab === "graph" && <GraphBoard />}
        {tab === "foreshadowing" && <ForeshadowingBoard />}
        {tab === "generate" && <GeneratePanel />}
      </div>
    </main>
  );
}

// --- 章立てツリー（DnD） ---

function SortableChapterRow({
  chapter,
  index,
}: {
  chapter: ChapterMeta;
  index: number;
}) {
  const activeChapterFile = useEditorStore((s) => s.activeChapterFile);
  const openChapter = useEditorStore((s) => s.openChapter);
  const setActiveView = useEditorStore((s) => s.setActiveView);
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } =
    useSortable({ id: chapter.fileName });
  const isActive = activeChapterFile === chapter.fileName;

  return (
    <div
      ref={setNodeRef}
      style={{
        transform: CSS.Transform.toString(transform),
        transition,
        opacity: isDragging ? 0.5 : 1,
      }}
      className={`flex items-center gap-2 rounded border px-2 py-2 ${
        isActive
          ? "border-blue-400 bg-blue-50 dark:bg-blue-900/30"
          : "border-gray-200 dark:border-gray-700"
      }`}
    >
      <button
        {...attributes}
        {...listeners}
        className="cursor-grab touch-none text-gray-400 hover:text-gray-600 px-1"
        title="ドラッグして並び替え"
      >
        ⠿
      </button>
      <span className="text-xs text-gray-400 w-8 shrink-0">{index + 1}章</span>
      <button
        className="flex-1 text-left text-sm truncate hover:underline"
        onClick={() => {
          setActiveView("write");
          void openChapter(chapter.fileName);
        }}
        title={chapter.fileName}
      >
        {chapter.title}
      </button>
      <span className="text-xs text-gray-400 shrink-0">{chapter.charCount}字</span>
    </div>
  );
}

function ChapterTree() {
  const chapters = useEditorStore((s) => s.chapters);
  const reorderChapters = useEditorStore((s) => s.reorderChapters);
  const [order, setOrder] = useState<string[]>([]);

  useEffect(() => {
    setOrder(chapters.map((c) => c.fileName));
  }, [chapters]);

  const byFileName = useMemo(() => {
    const map = new Map<string, ChapterMeta>();
    for (const c of chapters) map.set(c.fileName, c);
    return map;
  }, [chapters]);

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over || active.id === over.id) return;
    const oldIndex = order.indexOf(String(active.id));
    const newIndex = order.indexOf(String(over.id));
    if (oldIndex < 0 || newIndex < 0) return;
    const next = arrayMove(order, oldIndex, newIndex);
    setOrder(next);
    void reorderChapters(next);
  };

  if (chapters.length === 0) {
    return <p className="text-sm text-gray-500">章がありません。サイドバーから「新規」で章を作成してください。</p>;
  }

  return (
    <div className="max-w-2xl space-y-2">
      <p className="text-xs text-gray-500">
        ハンドルをドラッグして章の順序を変更できます。ファイル名の連番も自動で付け直されます。
      </p>
      <DndContext collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
        <SortableContext items={order} strategy={verticalListSortingStrategy}>
          <div className="space-y-2">
            {order.map((fileName, i) => {
              const chapter = byFileName.get(fileName);
              if (!chapter) return null;
              return <SortableChapterRow key={fileName} chapter={chapter} index={i} />;
            })}
          </div>
        </SortableContext>
      </DndContext>
    </div>
  );
}

// --- シーンカード ---

function ScenesBoard() {
  const scenes = useEditorStore((s) => s.scenes);
  const chapters = useEditorStore((s) => s.chapters);
  const characters = useEditorStore((s) => s.characters);
  const addScene = useEditorStore((s) => s.addScene);
  const updateScene = useEditorStore((s) => s.updateScene);
  const deleteScene = useEditorStore((s) => s.deleteScene);
  const [newTitle, setNewTitle] = useState("");

  const handleAdd = () => {
    addScene({
      id: newId(),
      title: newTitle.trim() || "新しいシーン",
      chapterFile: null,
      summary: "",
      characterIds: [],
      location: "",
      timeframe: "",
    });
    setNewTitle("");
  };

  return (
    <div className="space-y-3">
      <div className="flex gap-2 max-w-xl">
        <input
          className={inputCls}
          placeholder="新しいシーンのタイトル"
          value={newTitle}
          onChange={(e) => setNewTitle(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              handleAdd();
            }
          }}
        />
        <button onClick={handleAdd} className={primaryBtn}>
          シーンを追加
        </button>
      </div>
      {scenes.length === 0 && <p className="text-sm text-gray-500">シーンがありません。</p>}
      <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {scenes.map((scene) => (
          <div
            key={scene.id}
            className="rounded border border-gray-200 dark:border-gray-700 p-3 space-y-2 bg-gray-50 dark:bg-gray-900"
          >
            <div className="flex gap-1">
              <input
                className={inputCls}
                value={scene.title}
                onChange={(e) => updateScene(scene.id, { title: e.target.value })}
              />
              <button
                onClick={() => deleteScene(scene.id)}
                className="text-xs text-gray-400 hover:text-red-500 px-1 shrink-0"
                title="削除"
              >
                ×
              </button>
            </div>
            <select
              className={inputCls}
              value={scene.chapterFile ?? ""}
              onChange={(e) =>
                updateScene(scene.id, { chapterFile: e.target.value || null })
              }
              title="紐づく章"
            >
              <option value="">（章を選択）</option>
              {chapters.map((c) => (
                <option key={c.fileName} value={c.fileName}>
                  {c.title}
                </option>
              ))}
            </select>
            <textarea
              className={inputCls}
              rows={3}
              placeholder="要約"
              value={scene.summary}
              onChange={(e) => updateScene(scene.id, { summary: e.target.value })}
            />
            <div className="grid grid-cols-2 gap-2">
              <input
                className={inputCls}
                placeholder="場所"
                value={scene.location}
                onChange={(e) => updateScene(scene.id, { location: e.target.value })}
              />
              <input
                className={inputCls}
                placeholder="物語内時間"
                value={scene.timeframe}
                onChange={(e) => updateScene(scene.id, { timeframe: e.target.value })}
              />
            </div>
            {characters.length > 0 && (
              <div className="flex flex-wrap gap-1">
                {characters.map((c) => {
                  const included = scene.characterIds.includes(c.id);
                  return (
                    <button
                      key={c.id}
                      className={`px-2 py-0.5 text-xs rounded ${
                        included
                          ? "bg-blue-600 text-white"
                          : "bg-gray-200 dark:bg-gray-700"
                      }`}
                      onClick={() =>
                        updateScene(scene.id, {
                          characterIds: included
                            ? scene.characterIds.filter((id) => id !== c.id)
                            : [...scene.characterIds, c.id],
                        })
                      }
                    >
                      {c.name}
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

// --- キャラクター ---

function CharactersBoard() {
  const characters = useEditorStore((s) => s.characters);
  const chapters = useEditorStore((s) => s.chapters);
  const addCharacter = useEditorStore((s) => s.addCharacter);
  const updateCharacter = useEditorStore((s) => s.updateCharacter);
  const deleteCharacter = useEditorStore((s) => s.deleteCharacter);
  const [newName, setNewName] = useState("");
  const [newRole, setNewRole] = useState<string>("主人公");

  const handleAdd = () => {
    const name = newName.trim();
    if (!name) return;
    addCharacter({
      id: newId(),
      name,
      role: newRole,
      description: "",
      appearanceChapters: [],
      tags: [],
    });
    setNewName("");
  };

  return (
    <div className="space-y-3">
      <div className="flex gap-2 max-w-xl">
        <input
          className={inputCls}
          placeholder="キャラクター名"
          value={newName}
          onChange={(e) => setNewName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              handleAdd();
            }
          }}
        />
        <select
          className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 shrink-0"
          value={newRole}
          onChange={(e) => setNewRole(e.target.value)}
        >
          {CHARACTER_ROLES.map((r) => (
            <option key={r} value={r}>
              {r}
            </option>
          ))}
        </select>
        <button onClick={handleAdd} className={primaryBtn}>
          追加
        </button>
      </div>
      {characters.length === 0 && <p className="text-sm text-gray-500">キャラクターがいません。</p>}
      <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {characters.map((c) => (
          <div
            key={c.id}
            className="rounded border border-gray-200 dark:border-gray-700 p-3 space-y-2 bg-gray-50 dark:bg-gray-900"
          >
            <div className="flex gap-1">
              <input
                className={inputCls}
                value={c.name}
                onChange={(e) => updateCharacter(c.id, { name: e.target.value })}
              />
              <button
                onClick={() => deleteCharacter(c.id)}
                className="text-xs text-gray-400 hover:text-red-500 px-1 shrink-0"
                title="削除"
              >
                ×
              </button>
            </div>
            <select
              className={inputCls}
              value={c.role}
              onChange={(e) => updateCharacter(c.id, { role: e.target.value })}
            >
              {CHARACTER_ROLES.map((r) => (
                <option key={r} value={r}>
                  {r}
                </option>
              ))}
              {!CHARACTER_ROLES.includes(c.role as (typeof CHARACTER_ROLES)[number]) &&
                c.role && <option value={c.role}>{c.role}</option>}
            </select>
            <textarea
              className={inputCls}
              rows={3}
              placeholder="説明"
              value={c.description}
              onChange={(e) => updateCharacter(c.id, { description: e.target.value })}
            />
            <input
              key={`${c.id}-${c.tags.join(",")}`}
              className={inputCls}
              placeholder="タグ（カンマ区切り）"
              defaultValue={c.tags.join(", ")}
              onBlur={(e) => updateCharacter(c.id, { tags: parseTags(e.target.value) })}
            />
            {c.appearanceChapters.length > 0 && (
              <p className="text-xs text-gray-500">
                登場章: {c.appearanceChapters.map((f) => chapterTitle(chapters, f)).join(", ")}
              </p>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

// --- 相関図 ---

function GraphBoard() {
  const characters = useEditorStore((s) => s.characters);
  const relationships = useEditorStore((s) => s.relationships);
  const addRelationship = useEditorStore((s) => s.addRelationship);
  const deleteRelationship = useEditorStore((s) => s.deleteRelationship);
  const [fromId, setFromId] = useState("");
  const [toId, setToId] = useState("");
  const [label, setLabel] = useState("");

  const nodes = useMemo<Node[]>(() => {
    const radius = 200;
    return characters.map((c, i) => {
      const angle = (2 * Math.PI * i) / Math.max(characters.length, 1);
      return {
        id: c.id,
        position: { x: 320 + radius * Math.cos(angle), y: 230 + radius * Math.sin(angle) },
        data: { label: c.name },
      };
    });
  }, [characters]);

  const edges = useMemo<Edge[]>(() => {
    const ids = new Set(characters.map((c) => c.id));
    return relationships
      .filter((r) => ids.has(r.fromId) && ids.has(r.toId))
      .map((r) => ({
        id: r.id,
        source: r.fromId,
        target: r.toId,
        label: r.label || undefined,
      }));
  }, [characters, relationships]);

  const effectiveFrom = fromId || characters[0]?.id || "";
  const effectiveTo = toId || characters[1]?.id || characters[0]?.id || "";

  const handleAdd = () => {
    if (!effectiveFrom || !effectiveTo || effectiveFrom === effectiveTo) return;
    addRelationship({
      id: newId(),
      fromId: effectiveFrom,
      toId: effectiveTo,
      label: label.trim(),
      description: "",
    });
    setLabel("");
  };

  const nameOf = (id: string) => characters.find((c) => c.id === id)?.name ?? id;

  return (
    <div className="space-y-3">
      <div className="flex gap-2 flex-wrap items-center max-w-2xl">
        <select
          className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600"
          value={effectiveFrom}
          onChange={(e) => setFromId(e.target.value)}
        >
          {characters.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </select>
        <span className="text-xs text-gray-400">→</span>
        <select
          className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600"
          value={effectiveTo}
          onChange={(e) => setToId(e.target.value)}
        >
          {characters.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </select>
        <input
          className="px-2 py-1 text-xs border rounded dark:bg-gray-700 dark:border-gray-600 w-40"
          placeholder="関係ラベル（例: 友人）"
          value={label}
          onChange={(e) => setLabel(e.target.value)}
        />
        <button
          onClick={handleAdd}
          disabled={characters.length < 2}
          className={`${primaryBtn} disabled:opacity-40`}
        >
          関係を追加
        </button>
      </div>

      {characters.length === 0 ? (
        <p className="text-sm text-gray-500">先にキャラクターを追加してください。</p>
      ) : (
        <div className="h-[460px] rounded border border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
          <ReactFlow nodes={nodes} edges={edges} fitView proOptions={{ hideAttribution: true }}>
            <Background />
            <Controls />
          </ReactFlow>
        </div>
      )}

      {relationships.length > 0 && (
        <ul className="space-y-1 max-w-2xl">
          {relationships.map((r) => (
            <li
              key={r.id}
              className="flex items-center gap-2 text-sm border border-gray-200 dark:border-gray-700 rounded px-2 py-1"
            >
              <span className="flex-1 truncate">
                {nameOf(r.fromId)} → {nameOf(r.toId)}
                {r.label && <span className="text-gray-400">（{r.label}）</span>}
              </span>
              <button
                onClick={() => deleteRelationship(r.id)}
                className="text-xs text-gray-400 hover:text-red-500 shrink-0"
                title="削除"
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

// --- 伏線管理 ---

function ForeshadowingBoard() {
  const foreshadowings = useEditorStore((s) => s.foreshadowings);
  const chapters = useEditorStore((s) => s.chapters);
  const addForeshadowing = useEditorStore((s) => s.addForeshadowing);
  const updateForeshadowing = useEditorStore((s) => s.updateForeshadowing);
  const deleteForeshadowing = useEditorStore((s) => s.deleteForeshadowing);
  const [newTitle, setNewTitle] = useState("");

  const handleAdd = () => {
    addForeshadowing({
      id: newId(),
      title: newTitle.trim() || "新しい伏線",
      description: "",
      status: "unresolved",
      chapterPlanted: null,
      chapterResolved: null,
      tags: [],
    });
    setNewTitle("");
  };

  return (
    <div className="space-y-3">
      <div className="flex gap-2 max-w-xl">
        <input
          className={inputCls}
          placeholder="新しい伏線のタイトル"
          value={newTitle}
          onChange={(e) => setNewTitle(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              handleAdd();
            }
          }}
        />
        <button onClick={handleAdd} className={primaryBtn}>
          伏線を追加
        </button>
      </div>
      {foreshadowings.length === 0 && <p className="text-sm text-gray-500">伏線がありません。</p>}
      <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
        {foreshadowings.map((f) => (
          <div
            key={f.id}
            className={`rounded border p-3 space-y-2 bg-gray-50 dark:bg-gray-900 ${
              f.status === "resolved"
                ? "border-gray-200 dark:border-gray-700"
                : "border-amber-300 dark:border-amber-700 border-l-4"
            }`}
          >
            <div className="flex gap-1">
              <input
                className={inputCls}
                value={f.title}
                onChange={(e) => updateForeshadowing(f.id, { title: e.target.value })}
              />
              <button
                onClick={() => deleteForeshadowing(f.id)}
                className="text-xs text-gray-400 hover:text-red-500 px-1 shrink-0"
                title="削除"
              >
                ×
              </button>
            </div>
            <select
              className={inputCls}
              value={f.status}
              onChange={(e) => updateForeshadowing(f.id, { status: e.target.value })}
            >
              <option value="unresolved">未回収</option>
              <option value="resolved">回収済み</option>
            </select>
            <textarea
              className={inputCls}
              rows={2}
              placeholder="説明"
              value={f.description}
              onChange={(e) => updateForeshadowing(f.id, { description: e.target.value })}
            />
            <label className="block text-xs text-gray-500">
              張った章
              <select
                className={inputCls}
                value={f.chapterPlanted ?? ""}
                onChange={(e) =>
                  updateForeshadowing(f.id, { chapterPlanted: e.target.value || null })
                }
              >
                <option value="">（未選択）</option>
                {chapters.map((c) => (
                  <option key={c.fileName} value={c.fileName}>
                    {c.title}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-xs text-gray-500">
              回収した章
              <select
                className={inputCls}
                value={f.chapterResolved ?? ""}
                onChange={(e) =>
                  updateForeshadowing(f.id, { chapterResolved: e.target.value || null })
                }
              >
                <option value="">（未選択）</option>
                {chapters.map((c) => (
                  <option key={c.fileName} value={c.fileName}>
                    {c.title}
                  </option>
                ))}
              </select>
            </label>
            <input
              key={`${f.id}-${f.tags.join(",")}`}
              className={inputCls}
              placeholder="タグ（カンマ区切り）"
              defaultValue={f.tags.join(", ")}
              onBlur={(e) => updateForeshadowing(f.id, { tags: parseTags(e.target.value) })}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

// --- 逆生成・テンプレート ---

function GeneratePanel() {
  const chapters = useEditorStore((s) => s.chapters);
  const characterCandidates = useEditorStore((s) => s.characterCandidates);
  const foreshadowingCandidates = useEditorStore((s) => s.foreshadowingCandidates);
  const generateCharacterCandidates = useEditorStore((s) => s.generateCharacterCandidates);
  const approveCharacterCandidate = useEditorStore((s) => s.approveCharacterCandidate);
  const dismissCharacterCandidate = useEditorStore((s) => s.dismissCharacterCandidate);
  const generateSceneDrafts = useEditorStore((s) => s.generateSceneDrafts);
  const generateForeshadowingCandidates = useEditorStore(
    (s) => s.generateForeshadowingCandidates,
  );
  const approveForeshadowingCandidate = useEditorStore(
    (s) => s.approveForeshadowingCandidate,
  );
  const dismissForeshadowingCandidate = useEditorStore(
    (s) => s.dismissForeshadowingCandidate,
  );
  const applyTemplate = useEditorStore((s) => s.applyTemplate);

  const hasChapters = chapters.length > 0;

  return (
    <div className="space-y-6 max-w-3xl">
      <section className="space-y-2">
        <h2 className="text-sm font-semibold">プロット逆生成（章本文から自動生成）</h2>
        <p className="text-xs text-gray-500">
          執筆済みの章から、登場人物候補・シーン・伏線候補を検出します。
          生成結果は確認してから追加できます。
        </p>
        {!hasChapters && <p className="text-xs text-gray-500">章がありません。</p>}
        <div className="flex gap-2 flex-wrap">
          <button
            onClick={() => void generateCharacterCandidates()}
            disabled={!hasChapters}
            className={`${smallBtn} disabled:opacity-40`}
          >
            キャラ候補を検出
          </button>
          <button
            onClick={() => void generateSceneDrafts()}
            disabled={!hasChapters}
            className={`${smallBtn} disabled:opacity-40`}
          >
            シーンを自動生成
          </button>
          <button
            onClick={() => void generateForeshadowingCandidates()}
            disabled={!hasChapters}
            className={`${smallBtn} disabled:opacity-40`}
          >
            伏線候補を検出
          </button>
        </div>

        {characterCandidates.length > 0 && (
          <div className="space-y-1">
            <h3 className="text-xs font-semibold text-gray-500">キャラ候補</h3>
            {characterCandidates.map((c) => (
              <div
                key={c.name}
                className="flex items-center gap-2 rounded border border-gray-200 dark:border-gray-700 px-2 py-1"
              >
                <span className="text-sm font-medium">{c.name}</span>
                <span className="text-xs text-gray-400 shrink-0">{c.count}回登場</span>
                <span className="flex-1 text-xs text-gray-400 truncate">
                  {c.chapterFiles.map((f) => chapterTitle(chapters, f)).join(", ")}
                </span>
                <button
                  onClick={() => approveCharacterCandidate(c.name)}
                  className={primaryBtn}
                >
                  追加
                </button>
                <button
                  onClick={() => dismissCharacterCandidate(c.name)}
                  className={smallBtn}
                >
                  除外
                </button>
              </div>
            ))}
          </div>
        )}

        {foreshadowingCandidates.length > 0 && (
          <div className="space-y-1">
            <h3 className="text-xs font-semibold text-gray-500">伏線候補</h3>
            {foreshadowingCandidates.map((c, i) => (
              <div
                key={`${c.title}-${i}`}
                className="flex items-center gap-2 rounded border border-gray-200 dark:border-gray-700 px-2 py-1"
              >
                <span className="text-xs px-1.5 py-0.5 rounded bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300 shrink-0">
                  {c.kind === "question" ? "疑問文" : "キーワード"}
                </span>
                <span className="text-sm truncate flex-1" title={c.description}>
                  {c.title}
                </span>
                <span className="text-xs text-gray-400 shrink-0">
                  {chapterTitle(chapters, c.chapterFile || null)}
                </span>
                <button
                  onClick={() => approveForeshadowingCandidate(i)}
                  className={primaryBtn}
                >
                  追加
                </button>
                <button
                  onClick={() => dismissForeshadowingCandidate(i)}
                  className={smallBtn}
                >
                  除外
                </button>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="space-y-2">
        <h2 className="text-sm font-semibold">プロットテンプレート</h2>
        <div className="grid gap-2 md:grid-cols-3">
          {PLOT_TEMPLATES.map((t) => (
            <div
              key={t.id}
              className="rounded border border-gray-200 dark:border-gray-700 p-3 space-y-2 bg-gray-50 dark:bg-gray-900"
            >
              <h3 className="text-sm font-medium">{t.name}</h3>
              <p className="text-xs text-gray-500">{t.description}</p>
              <p className="text-xs text-gray-400">
                {t.scenes.map((s) => s.title).join(" / ")}
              </p>
              <button onClick={() => applyTemplate(t.id)} className={smallBtn}>
                シーンとして適用
              </button>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}