import { create } from "zustand";
import * as tauri from "../lib/tauri";
import {
  clampZoom,
  DEFAULT_ZOOM,
  parseStoredZoom,
  WINDOW_PRESETS,
  zoomInValue,
  zoomOutValue,
  ZOOM_STORAGE_KEY,
  type WindowPresetName,
  type WindowPresetSelection,
} from "../lib/displaySettings";
import { applyWindowPresetSize } from "../lib/windowControl";
import {
  extractCharacterCandidates,
  extractForeshadowingCandidates,
  generateScenes,
  templateScenes,
  type ChapterText,
  type CharacterCandidate,
  type ForeshadowingCandidate,
} from "../lib/plotGenerate";

export type Mode = "quick-write" | "project";

export type EditorState = {
  // --- モード ---
  mode: Mode;

  // --- プロジェクトモード用 ---
  projectPath: string | null;
  projectTitle: string;
  projectAuthor: string;
  chapters: tauri.ChapterMeta[];
  activeChapterFile: string | null;
  activeChapterContent: string;

  // --- Quick Write 用 ---
  quickWritePath: string | null;
  quickWriteContent: string;

  // --- 共通 ---
  dirty: boolean;
  saving: boolean;
  lastSavedAt: number | null;
  charCount: number;
  statusMessage: string;

  // --- Phase 1: 執筆エディタ拡張 ---
  verticalWriting: boolean;
  focusMode: boolean;
  charGoal: number | null;
  darkMode: boolean;

  // --- 表示倍率・ウィンドウサイズ ---
  zoom: number;
  windowPreset: WindowPresetSelection;

  // --- Phase 2: プロット管理（オプション） ---
  plotEnabled: boolean;
  activeView: "write" | "plot" | "idea";
  characters: tauri.PlotCharacter[];
  scenes: tauri.PlotScene[];
  foreshadowings: tauri.PlotForeshadowing[];
  relationships: tauri.PlotRelationship[];
  characterCandidates: CharacterCandidate[];
  foreshadowingCandidates: ForeshadowingCandidate[];

  // --- Phase 3: アイデアボード ---
  ideas: tauri.IdeaCard[];

  // --- Phase 5: 同期・検索ジャンプ ---
  syncFolder: string | null;
  pendingJump: { fileName: string; query: string } | null;

  // --- アクション ---
  setMode: (mode: Mode) => void;
  setStatusMessage: (msg: string) => void;

  // Phase 1 アクション
  toggleVertical: () => void;
  toggleFocusMode: () => void;
  setCharGoal: (n: number | null) => void;
  toggleDarkMode: () => void;

  // 表示倍率・ウィンドウサイズ アクション
  setZoom: (z: number) => void;
  zoomIn: () => void;
  zoomOut: () => void;
  resetZoom: () => void;
  setWindowPreset: (name: WindowPresetName) => void;
  setWindowPresetField: (name: WindowPresetSelection) => void;

  // Phase 2 アクション
  setPlotEnabled: (v: boolean) => void;
  setActiveView: (v: "write" | "plot" | "idea") => void;
  loadPlot: (path: string) => Promise<void>;
  addCharacter: (c: tauri.PlotCharacter) => void;
  updateCharacter: (id: string, patch: Partial<tauri.PlotCharacter>) => void;
  deleteCharacter: (id: string) => void;
  addScene: (s: tauri.PlotScene) => void;
  updateScene: (id: string, patch: Partial<tauri.PlotScene>) => void;
  deleteScene: (id: string) => void;
  addForeshadowing: (f: tauri.PlotForeshadowing) => void;
  updateForeshadowing: (id: string, patch: Partial<tauri.PlotForeshadowing>) => void;
  deleteForeshadowing: (id: string) => void;
  addRelationship: (r: tauri.PlotRelationship) => void;
  deleteRelationship: (id: string) => void;
  reorderChapters: (orderedFileNames: string[]) => Promise<void>;
  generateCharacterCandidates: () => Promise<void>;
  approveCharacterCandidate: (name: string) => void;
  dismissCharacterCandidate: (name: string) => void;
  generateSceneDrafts: () => Promise<void>;
  applyTemplate: (templateId: string) => void;
  generateForeshadowingCandidates: () => Promise<void>;
  approveForeshadowingCandidate: (index: number) => void;
  dismissForeshadowingCandidate: (index: number) => void;

  // Phase 3 アクション
  loadIdeas: (path: string) => Promise<void>;
  addIdea: (idea: tauri.IdeaCard) => void;
  updateIdea: (id: string, patch: Partial<tauri.IdeaCard>) => void;
  deleteIdea: (id: string) => void;
  promoteIdea: (id: string) => Promise<void>;
  setSyncFolder: (path: string | null) => void;
  setPendingJump: (jump: { fileName: string; query: string }) => void;
  clearPendingJump: () => void;

  // Quick Write
  newQuickWrite: () => void;
  openQuickWrite: (path: string) => Promise<void>;
  setQuickWriteContent: (content: string) => void;
  saveQuickWrite: () => Promise<void>;

  // プロジェクト
  createProject: (path: string, title: string, author?: string) => Promise<void>;
  openProject: (path: string) => Promise<void>;
  openChapter: (fileName: string) => Promise<void>;
  setChapterContent: (content: string) => void;
  saveChapter: () => Promise<void>;
  newChapter: (title?: string) => Promise<void>;
  deleteChapter: (fileName: string) => Promise<void>;
};

function countChars(content: string): number {
  return content.replace(/\s/g, "").length;
}


/** プロットエンティティ用のIDを生成する。 */
export function newId(): string {
  try {
    return crypto.randomUUID();
  } catch {
    return `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
  }
}

function currentPlotData(s: EditorState): tauri.PlotData {
  return {
    characters: s.characters,
    scenes: s.scenes,
    foreshadowings: s.foreshadowings,
    relationships: s.relationships,
  };
}

let plotSaveTimer: ReturnType<typeof setTimeout> | null = null;
let pendingPlot: { path: string; data: tauri.PlotData } | null = null;

/** プロット保存をデバウンスする（連続編集でファイル書き込みを間引く）。 */
function persistPlotSoon(
  path: string,
  data: tauri.PlotData,
  onError: (msg: string) => void,
) {
  pendingPlot = { path, data };
  if (plotSaveTimer) clearTimeout(plotSaveTimer);
  plotSaveTimer = setTimeout(() => {
    const pending = pendingPlot;
    pendingPlot = null;
    plotSaveTimer = null;
    if (!pending) return;
    void tauri
      .savePlotData(pending.path, pending.data)
      .catch((e) => onError(`プロット保存失敗: ${String(e)}`));
  }, 800);
}

let ideasSaveTimer: ReturnType<typeof setTimeout> | null = null;
let pendingIdeas: { path: string; ideas: tauri.IdeaCard[] } | null = null;

/** アイデア保存をデバウンスする（連続編集でファイル書き込みを間引く）。 */
function persistIdeasSoon(
  path: string,
  ideas: tauri.IdeaCard[],
  onError: (msg: string) => void,
) {
  pendingIdeas = { path, ideas };
  if (ideasSaveTimer) clearTimeout(ideasSaveTimer);
  ideasSaveTimer = setTimeout(() => {
    const pending = pendingIdeas;
    pendingIdeas = null;
    ideasSaveTimer = null;
    if (!pending) return;
    void tauri
      .saveIdeas(pending.path, pending.ideas)
      .catch((e) => onError(`アイデア保存失敗: ${String(e)}`));
  }, 800);
}
/** 全章テキストを読み込む（逆生成用）。 */
async function readAllChapterTexts(
  path: string,
  chapters: tauri.ChapterMeta[],
): Promise<ChapterText[]> {
  const results: ChapterText[] = [];
  for (const ch of chapters) {
    try {
      const full = await tauri.readChapter(path, ch.fileName);
      results.push({ fileName: ch.fileName, title: full.meta.title, content: full.content });
    } catch {
      // 読めなかった章はスキップする
    }
  }
  return results;
}
export const useEditorStore = create<EditorState>((set, get) => ({
  mode: "quick-write",

  projectPath: null,
  projectTitle: "",
  projectAuthor: "",
  chapters: [],
  activeChapterFile: null,
  activeChapterContent: "",

  quickWritePath: null,
  quickWriteContent: "",

  dirty: false,
  saving: false,
  lastSavedAt: null,
  charCount: 0,
  statusMessage: "準備完了",

  verticalWriting: false,
  focusMode: false,
  charGoal: null,
  darkMode:
    typeof window !== "undefined" &&
    (localStorage.getItem("novel-writer:dark") === "1" ||
      (localStorage.getItem("novel-writer:dark") === null &&
        window.matchMedia("(prefers-color-scheme: dark)").matches)),

  zoom:
    typeof window !== "undefined"
      ? parseStoredZoom(localStorage.getItem(ZOOM_STORAGE_KEY))
      : DEFAULT_ZOOM,
  windowPreset: "small",

  plotEnabled:
    typeof window !== "undefined" && localStorage.getItem("novel-writer:plot") === "1",
  activeView: "write",
  characters: [],
  scenes: [],
  foreshadowings: [],
  relationships: [],
  characterCandidates: [],
  foreshadowingCandidates: [],
  ideas: [],
  syncFolder:
    typeof window !== "undefined" ? localStorage.getItem("novel-writer:syncFolder") : null,
  pendingJump: null,

  setMode: (mode) => set({ mode, activeView: "write" }),
  setStatusMessage: (msg) => set({ statusMessage: msg }),

  toggleVertical: () => set((s) => ({ verticalWriting: !s.verticalWriting })),
  toggleFocusMode: () => set((s) => ({ focusMode: !s.focusMode })),
  setCharGoal: (n) => set({ charGoal: n }),
  toggleDarkMode: () =>
    set((s) => {
      const next = !s.darkMode;
      try {
        localStorage.setItem("novel-writer:dark", next ? "1" : "0");
      } catch {
        // ignore
      }
      return { darkMode: next };
    }),

  // ---------- 表示倍率・ウィンドウサイズ ----------

  setZoom: (z) => {
    const v = clampZoom(z);
    try {
      localStorage.setItem(ZOOM_STORAGE_KEY, String(v));
    } catch {
      // ignore
    }
    set({ zoom: v });
  },
  zoomIn: () => get().setZoom(zoomInValue(get().zoom)),
  zoomOut: () => get().setZoom(zoomOutValue(get().zoom)),
  resetZoom: () => get().setZoom(DEFAULT_ZOOM),
  setWindowPreset: (name) => {
    set({ windowPreset: name });
    void applyWindowPresetSize(WINDOW_PRESETS[name]).catch(() => {
      set({ statusMessage: "ウィンドウサイズを変更できませんでした" });
    });
  },
  setWindowPresetField: (name) => set({ windowPreset: name }),
  // ---------- Phase 2: プロット管理 ----------

  setPlotEnabled: (v) => {
    try {
      localStorage.setItem("novel-writer:plot", v ? "1" : "0");
    } catch {
      // ignore
    }
    set(v ? { plotEnabled: true } : { plotEnabled: false, activeView: "write" });
    const path = get().projectPath;
    if (v && path) void get().loadPlot(path);
  },

  setActiveView: (v) => set({ activeView: v }),

  loadPlot: async (path) => {
    try {
      const data = await tauri.getPlotData(path);
      set({
        characters: data.characters ?? [],
        scenes: data.scenes ?? [],
        foreshadowings: data.foreshadowings ?? [],
        relationships: data.relationships ?? [],
        characterCandidates: [],
        foreshadowingCandidates: [],
      });
    } catch (e) {
      set({ statusMessage: `プロット読み込み失敗: ${String(e)}` });
    }
  },

  addCharacter: (c) => {
    const s = get();
    set({ characters: [...s.characters, c] });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  updateCharacter: (id, patch) => {
    const s = get();
    set({ characters: s.characters.map((c) => (c.id === id ? { ...c, ...patch } : c)) });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  deleteCharacter: (id) => {
    const s = get();
    set({
      characters: s.characters.filter((c) => c.id !== id),
      relationships: s.relationships.filter((r) => r.fromId !== id && r.toId !== id),
      scenes: s.scenes.map((sc) => ({
        ...sc,
        characterIds: sc.characterIds.filter((cid) => cid !== id),
      })),
    });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  addScene: (sc) => {
    const s = get();
    set({ scenes: [...s.scenes, sc] });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  updateScene: (id, patch) => {
    const s = get();
    set({ scenes: s.scenes.map((x) => (x.id === id ? { ...x, ...patch } : x)) });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  deleteScene: (id) => {
    const s = get();
    set({ scenes: s.scenes.filter((x) => x.id !== id) });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  addForeshadowing: (f) => {
    const s = get();
    set({ foreshadowings: [...s.foreshadowings, f] });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  updateForeshadowing: (id, patch) => {
    const s = get();
    set({
      foreshadowings: s.foreshadowings.map((x) => (x.id === id ? { ...x, ...patch } : x)),
    });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  deleteForeshadowing: (id) => {
    const s = get();
    set({ foreshadowings: s.foreshadowings.filter((x) => x.id !== id) });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  addRelationship: (r) => {
    const s = get();
    set({ relationships: [...s.relationships, r] });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  deleteRelationship: (id) => {
    const s = get();
    set({ relationships: s.relationships.filter((x) => x.id !== id) });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
  },

  reorderChapters: async (orderedFileNames) => {
    const s = get();
    if (!s.projectPath || orderedFileNames.length === 0) return;
    try {
      const metas = await tauri.reorderChapters(s.projectPath, orderedFileNames);
      const renameMap = new Map<string, string>(
        orderedFileNames.map((oldName, i) => [oldName, metas[i]?.fileName ?? oldName]),
      );
      const mapFile = (f: string | null) => (f ? (renameMap.get(f) ?? f) : f);
      const st = get();
      set({
        chapters: metas,
        activeChapterFile: st.activeChapterFile
          ? (renameMap.get(st.activeChapterFile) ?? st.activeChapterFile)
          : null,
        scenes: st.scenes.map((sc) => ({ ...sc, chapterFile: mapFile(sc.chapterFile) })),
        foreshadowings: st.foreshadowings.map((f) => ({
          ...f,
          chapterPlanted: mapFile(f.chapterPlanted),
          chapterResolved: mapFile(f.chapterResolved),
        })),
        characters: st.characters.map((c) => ({
          ...c,
          appearanceChapters: c.appearanceChapters.map((f) => renameMap.get(f) ?? f),
        })),
        statusMessage: "章の並び替えを保存しました",
      });
      const st2 = get();
      if (st2.projectPath) {
        persistPlotSoon(st2.projectPath, currentPlotData(st2), (msg) =>
          set({ statusMessage: msg }),
        );
      }
    } catch (e) {
      set({ statusMessage: `章の並び替え失敗: ${String(e)}` });
    }
  },

  generateCharacterCandidates: async () => {
    const s = get();
    if (!s.projectPath) return;
    const texts = await readAllChapterTexts(s.projectPath, s.chapters);
    const candidates = extractCharacterCandidates(
      texts,
      s.characters.map((c) => c.name),
    );
    set({
      characterCandidates: candidates,
      statusMessage: `キャラ候補を ${candidates.length} 件検出しました`,
    });
  },

  approveCharacterCandidate: (name) => {
    const s = get();
    const candidate = s.characterCandidates.find((c) => c.name === name);
    if (!candidate) return;
    get().addCharacter({
      id: newId(),
      name: candidate.name,
      role: "その他",
      description: "",
      appearanceChapters: [...candidate.chapterFiles],
      tags: [],
    });
    set({
      characterCandidates: s.characterCandidates.filter((c) => c.name !== name),
      statusMessage: `キャラクターを追加しました: ${name}`,
    });
  },

  dismissCharacterCandidate: (name) => {
    set({
      characterCandidates: get().characterCandidates.filter((c) => c.name !== name),
    });
  },

  generateSceneDrafts: async () => {
    const s = get();
    if (!s.projectPath) return;
    const texts = await readAllChapterTexts(s.projectPath, s.chapters);
    const existingFiles = s.scenes
      .map((sc) => sc.chapterFile)
      .filter((f): f is string => Boolean(f));
    const drafts = generateScenes(texts, existingFiles);
    if (drafts.length === 0) {
      set({ statusMessage: "追加するシーンはありません（全章にシーンがあります）" });
      return;
    }
    const newScenes: tauri.PlotScene[] = drafts.map((d) => ({
      id: newId(),
      title: d.title,
      chapterFile: d.chapterFile,
      summary: d.summary,
      characterIds: [],
      location: "",
      timeframe: "",
    }));
    set({ scenes: [...get().scenes, ...newScenes] });
    persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    set({ statusMessage: `シーンを ${newScenes.length} 件自動生成しました` });
  },

  applyTemplate: (templateId) => {
    const s = get();
    const drafts = templateScenes(templateId);
    if (drafts.length === 0) return;
    const newScenes: tauri.PlotScene[] = drafts.map((d) => ({
      id: newId(),
      title: d.title,
      chapterFile: null,
      summary: d.summary,
      characterIds: [],
      location: "",
      timeframe: "",
    }));
    set({ scenes: [...s.scenes, ...newScenes] });
    if (s.projectPath) {
      persistPlotSoon(s.projectPath, currentPlotData(get()), (msg) => set({ statusMessage: msg }));
    }
    set({ statusMessage: `テンプレートを適用しました: ${newScenes.length}件のシーンを追加` });
  },

  generateForeshadowingCandidates: async () => {
    const s = get();
    if (!s.projectPath) return;
    const texts = await readAllChapterTexts(s.projectPath, s.chapters);
    const candidates = extractForeshadowingCandidates(texts);
    set({
      foreshadowingCandidates: candidates,
      statusMessage: `伏線候補を ${candidates.length} 件検出しました`,
    });
  },

  approveForeshadowingCandidate: (index) => {
    const s = get();
    const candidate = s.foreshadowingCandidates[index];
    if (!candidate) return;
    get().addForeshadowing({
      id: newId(),
      title: candidate.title,
      description: candidate.description,
      status: "unresolved",
      chapterPlanted: candidate.chapterFile || null,
      chapterResolved: null,
      tags: [],
    });
    set({
      foreshadowingCandidates: s.foreshadowingCandidates.filter((_, i) => i !== index),
      statusMessage: "伏線を追加しました",
    });
  },

  dismissForeshadowingCandidate: (index) => {
    set({
      foreshadowingCandidates: get().foreshadowingCandidates.filter((_, i) => i !== index),
    });
  },
  // ---------- Phase 3: アイデアボード ----------

  loadIdeas: async (path) => {
    try {
      const ideas = await tauri.getIdeas(path);
      set({ ideas: ideas ?? [] });
    } catch (e) {
      set({ statusMessage: `アイデア読み込み失敗: ${String(e)}` });
    }
  },

  addIdea: (idea) => {
    const s = get();
    set({ ideas: [...s.ideas, idea] });
    if (s.projectPath) {
      persistIdeasSoon(s.projectPath, get().ideas, (msg) => set({ statusMessage: msg }));
    }
  },

  updateIdea: (id, patch) => {
    const s = get();
    set({ ideas: s.ideas.map((x) => (x.id === id ? { ...x, ...patch } : x)) });
    if (s.projectPath) {
      persistIdeasSoon(s.projectPath, get().ideas, (msg) => set({ statusMessage: msg }));
    }
  },

  deleteIdea: (id) => {
    const s = get();
    set({ ideas: s.ideas.filter((x) => x.id !== id) });
    if (s.projectPath) {
      persistIdeasSoon(s.projectPath, get().ideas, (msg) => set({ statusMessage: msg }));
    }
  },

  promoteIdea: async (id) => {
    const s = get();
    const idea = s.ideas.find((x) => x.id === id);
    if (!idea) return;
    if (!s.projectPath) {
      set({ statusMessage: "アイデアを章にするにはプロジェクトを開いてください" });
      return;
    }
    const firstLine =
      idea.content
        .split("\n")
        .map((l) => l.trim())
        .find((l) => l.length > 0) ?? "";
    const title = firstLine.replace(/^#+\s*/, "").slice(0, 20) || "新しい章";
    try {
      const created = await tauri.createChapter(s.projectPath, title);
      const fullContent = `# ${title}\n\n${idea.content}`;
      const meta = await tauri.saveChapter(s.projectPath, created.meta.fileName, fullContent);
      const chapters = await tauri.listChapters(s.projectPath);
      set({
        mode: "project",
        chapters,
        activeChapterFile: meta.fileName,
        activeChapterContent: fullContent,
        dirty: false,
        activeView: "write",
        statusMessage: `アイデアを章として書き始めました: ${meta.title}`,
      });
      get().updateIdea(id, { status: "promoted" });
    } catch (e) {
      set({ statusMessage: `アイデアの昇格に失敗しました: ${String(e)}` });
    }
  },

  setSyncFolder: (path) => {
    try {
      if (path) localStorage.setItem("novel-writer:syncFolder", path);
      else localStorage.removeItem("novel-writer:syncFolder");
    } catch {
      // ignore
    }
    set({ syncFolder: path });
  },

  setPendingJump: (jump) => set({ pendingJump: jump }),

  clearPendingJump: () => set({ pendingJump: null }),

  // ---------- Quick Write ----------
  newQuickWrite: () =>
    set({
      mode: "quick-write",
      quickWritePath: null,
      quickWriteContent: "",
      dirty: false,
      charCount: 0,
      statusMessage: "新規ファイル（未保存）",
    }),

  openQuickWrite: async (path) => {
    try {
      const ch = await tauri.openSingleFile(path);
      set({
        mode: "quick-write",
        quickWritePath: path,
        quickWriteContent: ch.content,
        dirty: false,
        charCount: ch.meta.charCount,
        statusMessage: `開きました: ${ch.meta.fileName}`,
      });
      await tauri.setWorkspaceState({
        lastProjectPath: get().projectPath,
        quickWritePath: path,
      });
    } catch (e) {
      set({ statusMessage: `ファイルを開けません: ${String(e)}` });
    }
  },

  setQuickWriteContent: (content) => {
    set({
      quickWriteContent: content,
      dirty: true,
      charCount: countChars(content),
    });
  },

  saveQuickWrite: async () => {
    const s = get();
    if (s.saving) return;
    if (s.quickWritePath === null) {
      // 新規保存: ダイアログでパス決定
      const path = await tauri.pickSaveFile("untitled.md");
      if (!path) return;
      set({ saving: true });
      try {
        await tauri.createSingleFile(path);
        const n = await tauri.saveSingleFile(path, s.quickWriteContent);
        set({
          quickWritePath: path,
          dirty: false,
          saving: false,
          lastSavedAt: Date.now(),
          charCount: n,
          statusMessage: `保存しました: ${path.split(/[\\/]/).pop()}`,
        });
        await tauri.setWorkspaceState({
          lastProjectPath: get().projectPath,
          quickWritePath: path,
        });
      } catch (e) {
        set({ saving: false, statusMessage: `保存失敗: ${String(e)}` });
      }
      return;
    }
    set({ saving: true });
    try {
      const n = await tauri.saveSingleFile(s.quickWritePath, s.quickWriteContent);
      set({
        dirty: false,
        saving: false,
        lastSavedAt: Date.now(),
        charCount: n,
        statusMessage: `保存しました: ${s.quickWritePath.split(/[\\/]/).pop()}`,
      });
    } catch (e) {
      set({ saving: false, statusMessage: `保存失敗: ${String(e)}` });
    }
  },

  // ---------- プロジェクト ----------
  createProject: async (path, title, author = "") => {
    try {
      const meta = await tauri.createProject(path, title, author);
      set({
        mode: "project",
        projectPath: path,
        projectTitle: meta.title,
        projectAuthor: meta.author,
        chapters: [],
        activeChapterFile: null,
        activeChapterContent: "",
        dirty: false,
        charCount: 0,
        statusMessage: `プロジェクト作成: ${meta.title}`,
      });
      await tauri.setWorkspaceState({
        lastProjectPath: path,
        quickWritePath: get().quickWritePath,
      });
    } catch (e) {
      set({ statusMessage: `プロジェクト作成失敗: ${String(e)}` });
    }
  },

  openProject: async (path) => {
    try {
      const meta = await tauri.openProject(path);
      const chapters = await tauri.listChapters(path);
      set({
        mode: "project",
        projectPath: path,
        projectTitle: meta.title,
        projectAuthor: meta.author,
        chapters,
        activeChapterFile: null,
        activeChapterContent: "",
        dirty: false,
        charCount: 0,
        statusMessage: `プロジェクトを開きました: ${meta.title}`,
      });
      await tauri.setWorkspaceState({
        lastProjectPath: path,
        quickWritePath: get().quickWritePath,
      });
      if (get().plotEnabled) await get().loadPlot(path);
      await get().loadIdeas(path);
    } catch (e) {
      set({ statusMessage: `プロジェクトを開けません: ${String(e)}` });
    }
  },

  openChapter: async (fileName) => {
    const s = get();
    if (!s.projectPath) return;
    try {
      const ch = await tauri.readChapter(s.projectPath, fileName);
      set({
        activeChapterFile: fileName,
        activeChapterContent: ch.content,
        dirty: false,
        charCount: ch.meta.charCount,
        statusMessage: `章を開きました: ${ch.meta.title}`,
      });
    } catch (e) {
      set({ statusMessage: `章を開けません: ${String(e)}` });
    }
  },

  setChapterContent: (content) => {
    set({
      activeChapterContent: content,
      dirty: true,
      charCount: countChars(content),
    });
  },

  saveChapter: async () => {
    const s = get();
    if (!s.projectPath || !s.activeChapterFile || s.saving) return;
    set({ saving: true });
    try {
      const meta = await tauri.saveChapter(
        s.projectPath,
        s.activeChapterFile,
        s.activeChapterContent,
      );
      set((state) => ({
        chapters: state.chapters.map((c) =>
          c.fileName === meta.fileName ? meta : c,
        ),
        dirty: false,
        saving: false,
        lastSavedAt: Date.now(),
        charCount: meta.charCount,
        statusMessage: `保存しました: ${meta.title}`,
      }));
    } catch (e) {
      set({ saving: false, statusMessage: `保存失敗: ${String(e)}` });
    }
  },

  newChapter: async (title = "新しい章") => {
    const s = get();
    if (!s.projectPath) return;
    try {
      const ch = await tauri.createChapter(s.projectPath, title);
      const chapters = await tauri.listChapters(s.projectPath);
      set({
        chapters,
        activeChapterFile: ch.meta.fileName,
        activeChapterContent: ch.content,
        dirty: false,
        charCount: ch.meta.charCount,
        statusMessage: `章を作成: ${ch.meta.title}`,
      });
    } catch (e) {
      set({ statusMessage: `章の作成失敗: ${String(e)}` });
    }
  },

  deleteChapter: async (fileName) => {
    const s = get();
    if (!s.projectPath) return;
    try {
      await tauri.deleteChapter(s.projectPath, fileName);
      const chapters = await tauri.listChapters(s.projectPath);
      set({ chapters });
      if (s.activeChapterFile === fileName) {
        set({
          activeChapterFile: null,
          activeChapterContent: "",
          charCount: 0,
          dirty: false,
        });
      }
      set({ statusMessage: `章を削除: ${fileName}` });
    } catch (e) {
      set({ statusMessage: `章の削除失敗: ${String(e)}` });
    }
  },
}));
