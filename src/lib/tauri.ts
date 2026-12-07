import { invoke } from "@tauri-apps/api/core";
import { open as dialogOpen, save as dialogSave } from "@tauri-apps/plugin-dialog";

export type ProjectMeta = {
  schemaVersion: number;
  title: string;
  author: string;
  createdAt: string;
  updatedAt: string;
};

export type ChapterMeta = {
  fileName: string;
  title: string;
  charCount: number;
};

export type Chapter = {
  meta: ChapterMeta;
  content: string;
};

// --- Phase 2: プロット管理 ---

export type PlotCharacter = {
  id: string;
  name: string;
  role: string;
  description: string;
  appearanceChapters: string[];
  tags: string[];
};

export type PlotScene = {
  id: string;
  title: string;
  chapterFile: string | null;
  summary: string;
  characterIds: string[];
  location: string;
  timeframe: string;
};

export type PlotForeshadowing = {
  id: string;
  title: string;
  description: string;
  status: string; // "unresolved" | "resolved"
  chapterPlanted: string | null;
  chapterResolved: string | null;
  tags: string[];
};

export type PlotRelationship = {
  id: string;
  fromId: string;
  toId: string;
  label: string;
  description: string;
};

export type PlotData = {
  characters: PlotCharacter[];
  scenes: PlotScene[];
  foreshadowings: PlotForeshadowing[];
  relationships: PlotRelationship[];
};

// --- Phase 3: アイデアボード ---

export type IdeaCard = {
  id: string;
  content: string;
  category: string;
  tags: string[];
  status: string; // "new" | "writing" | "promoted"
};

export type WorkspaceState = {
  lastProjectPath: string | null;
  quickWritePath: string | null;
};

// --- プロジェクト系 ---

export function createProject(path: string, title: string, author = "") {
  return invoke<ProjectMeta>("create_project", { path, title, author });
}

export function openProject(path: string) {
  return invoke<ProjectMeta>("open_project", { path });
}

export function saveProjectMeta(path: string, title: string, author: string) {
  return invoke<ProjectMeta>("save_project_meta", { path, title, author });
}

export function listChapters(path: string) {
  return invoke<ChapterMeta[]>("list_chapters", { path });
}

export function readChapter(path: string, fileName: string) {
  return invoke<Chapter>("read_chapter", { path, fileName });
}

export function saveChapter(path: string, fileName: string, content: string) {
  return invoke<ChapterMeta>("save_chapter", { path, fileName, content });
}

export function createChapter(path: string, title: string) {
  return invoke<Chapter>("create_chapter", { path, title });
}

export function deleteChapter(path: string, fileName: string) {
  return invoke<void>("delete_chapter", { path, fileName });
}

export function reorderChapters(path: string, fileNames: string[]) {
  return invoke<ChapterMeta[]>("reorder_chapters", { path, fileNames });
}

export function getPlotData(path: string) {
  return invoke<PlotData>("get_plot_data", { path });
}

export function savePlotData(path: string, data: PlotData) {
  return invoke<void>("save_plot_data", { path, data });
}

export function getIdeas(path: string) {
  return invoke<IdeaCard[]>("get_ideas", { path });
}

export function saveIdeas(path: string, ideas: IdeaCard[]) {
  return invoke<void>("save_ideas", { path, ideas });
}

// --- Phase 4: エクスポート ---

export type EpubChapterInput = {
  title: string;
  content: string;
};

export function exportEpub(
  path: string,
  title: string,
  author: string,
  chapters: EpubChapterInput[],
) {
  return invoke<void>("export_epub", { path, title, author, chapters });
}

// --- Phase 5: 履歴・フォルダ同期 ---

export type HistoryEntry = {
  id: string;
  fileName: string;
  createdAt: string;
  size: number;
};

export function listHistory(path: string, fileName: string) {
  return invoke<HistoryEntry[]>("list_history", { path, fileName });
}

export function readHistory(path: string, historyId: string) {
  return invoke<string>("read_history", { path, historyId });
}

export function restoreHistory(path: string, fileName: string, historyId: string) {
  return invoke<ChapterMeta>("restore_history", { path, fileName, historyId });
}

export function getSyncConflicts(sourcePath: string, targetPath: string) {
  return invoke<string[]>("get_sync_conflicts", { sourcePath, targetPath });
}

export function syncToFolder(sourcePath: string, targetPath: string) {
  return invoke<number>("sync_to_folder", { sourcePath, targetPath });
}

export function importFromSyncFolder(
  sourcePath: string,
  targetPath: string,
  relPaths: string[],
) {
  return invoke<number>("import_from_sync_folder", { sourcePath, targetPath, relPaths });
}

// --- Quick Write / 単一ファイル系 ---

export function openSingleFile(path: string) {
  return invoke<Chapter>("open_single_file", { path });
}

export function saveSingleFile(path: string, content: string) {
  return invoke<number>("save_single_file", { path, content });
}

export function createSingleFile(path: string) {
  return invoke<Chapter>("create_single_file", { path });
}

// --- ワークスペース状態 ---

export function getWorkspaceState() {
  return invoke<WorkspaceState>("get_workspace_state");
}

export function setWorkspaceState(state: WorkspaceState) {
  return invoke<void>("set_workspace_state", { state });
}

// --- ダイアログ ---

export async function pickProjectFolder(): Promise<string | null> {
  const res = await dialogOpen({ directory: true, multiple: false });
  if (typeof res !== "string") return null;
  return res;
}

export async function pickOpenFile(): Promise<string | null> {
  const res = await dialogOpen({
    multiple: false,
    filters: [{ name: "Markdown", extensions: ["md", "markdown"] }],
  });
  if (typeof res !== "string") return null;
  return res;
}

export async function pickSaveFile(defaultName = "untitled.md"): Promise<string | null> {
  const res = await dialogSave({
    defaultPath: defaultName,
    filters: [{ name: "Markdown", extensions: ["md", "markdown"] }],
  });
  if (typeof res !== "string") return null;
  return res;
}

/** エクスポート先ファイルを選ぶ（拡張子ごとにフィルタ）。 */
export async function pickSaveExportFile(
  defaultName: string,
  extension: string,
  displayName: string,
): Promise<string | null> {
  const res = await dialogSave({
    defaultPath: defaultName,
    filters: [{ name: displayName, extensions: [extension] }],
  });
  if (typeof res !== "string") return null;
  return res;
}
