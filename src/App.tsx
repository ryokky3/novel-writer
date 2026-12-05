import { useEffect } from "react";
import { Toolbar } from "./components/Toolbar";
import { Sidebar } from "./components/Sidebar";
import { Editor } from "./components/Editor";
import { StatusBar } from "./components/StatusBar";
import { useEditorStore } from "./stores/editorStore";
import * as tauri from "./lib/tauri";

function App() {
  const openQuickWrite = useEditorStore((s) => s.openQuickWrite);
  const openProject = useEditorStore((s) => s.openProject);

  // 起動時にワークスペース状態を復帰（Quick Write をデフォルト）
  useEffect(() => {
    (async () => {
      try {
        const state = await tauri.getWorkspaceState();
        if (state.quickWritePath) {
          await openQuickWrite(state.quickWritePath);
        } else if (state.lastProjectPath) {
          await openProject(state.lastProjectPath);
        }
      } catch {
        // 初回起動時は何もしない（Quick Write の空エディタ）
      }
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // キーボードショートカット: Ctrl+S
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        const s = useEditorStore.getState();
        if (s.mode === "quick-write") s.saveQuickWrite();
        else s.saveChapter();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  return (
    <div className="h-full flex flex-col bg-white dark:bg-gray-950 text-gray-900 dark:text-gray-100">
      <Toolbar />
      <div className="flex-1 flex min-h-0">
        <Sidebar />
        <Editor />
      </div>
      <StatusBar />
    </div>
  );
}

export default App;
