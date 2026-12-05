import { create } from "zustand";
import * as tauri from "../lib/tauri";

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

  // --- アクション ---
  setMode: (mode: Mode) => void;
  setStatusMessage: (msg: string) => void;

  // Phase 1 アクション
  toggleVertical: () => void;
  toggleFocusMode: () => void;
  setCharGoal: (n: number | null) => void;
  toggleDarkMode: () => void;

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

  setMode: (mode) => set({ mode }),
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
