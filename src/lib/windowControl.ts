import {
  availableMonitors,
  getCurrentWindow,
  LogicalPosition,
  LogicalSize,
} from "@tauri-apps/api/window";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  parseSavedWindow,
  resolveWindowPlacement,
  WINDOW_STORAGE_KEY,
  type LogicalRect,
  type SavedWindowState,
} from "./displaySettings";

/** Tauri環境で動いているか（ブラウザ単体プレビューでは偽）。 */
export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** 保存済みのウィンドウ状態を読み取る（なければ null）。 */
export function loadSavedWindowState(): SavedWindowState | null {
  try {
    return parseSavedWindow(localStorage.getItem(WINDOW_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistWindowState(state: SavedWindowState): void {
  try {
    localStorage.setItem(WINDOW_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // ignore
  }
}

/**
 * 表示倍率を適用する。
 * Tauri環境ではWebViewのズームを使い、ブラウザプレビューでは
 * ルートの文字サイズ（rem基準）を変えて代用する。
 */
export async function applyDisplayZoom(zoom: number): Promise<void> {
  if (isTauriRuntime()) {
    try {
      await getCurrentWebview().setZoom(zoom);
    } catch {
      // ignore
    }
  } else if (typeof document !== "undefined") {
    document.documentElement.style.fontSize = String(16 * zoom) + "px";
  }
}

/** 前回保存したウィンドウサイズ・位置・最大化状態を復元する。 */
export async function restoreSavedWindow(): Promise<void> {
  if (!isTauriRuntime()) return;
  const saved = loadSavedWindowState();
  if (!saved) return;
  const win = getCurrentWindow();
  try {
    if (saved.maximized) {
      await win.maximize();
      return;
    }
    await win.setSize(new LogicalSize(saved.width, saved.height));
    const monitors = await availableMonitors();
    const logicalMonitors: LogicalRect[] = monitors.map((m) => {
      const p = m.position.toLogical(m.scaleFactor);
      const s = m.size.toLogical(m.scaleFactor);
      return { x: p.x, y: p.y, width: s.width, height: s.height };
    });
    const placement = resolveWindowPlacement(saved, logicalMonitors);
    if (placement.x !== null && placement.y !== null) {
      await win.setPosition(new LogicalPosition(placement.x, placement.y));
    } else {
      await win.center();
    }
  } catch {
    // ignore
  }
}

/** ウィンドウを指定サイズへ変更し、現在の画面中央へ配置する。 */
export async function applyWindowPresetSize(size: {
  width: number;
  height: number;
}): Promise<void> {
  if (!isTauriRuntime()) return;
  const win = getCurrentWindow();
  if (await win.isMaximized()) await win.unmaximize();
  await win.setSize(new LogicalSize(size.width, size.height));
  await win.center();
}

/**
 * ウィンドウの移動・リサイズを監視し、状態（論理ピクセル）へ保存し続ける。
 * 最大化中は直前の非最大化サイズを保持し、最大化フラグだけを立てる。
 * 戻り値は監視解除用の関数。
 */
export async function watchWindowState(
  onChange?: (state: SavedWindowState) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const win = getCurrentWindow();
  let lastNormal: SavedWindowState | null = loadSavedWindowState();
  let timer: ReturnType<typeof setTimeout> | null = null;

  const captureAndSave = async () => {
    try {
      const factor = await win.scaleFactor();
      const size = (await win.outerSize()).toLogical(factor);
      const pos = (await win.outerPosition()).toLogical(factor);
      const maximized = await win.isMaximized();
      if (!maximized) {
        lastNormal = {
          width: size.width,
          height: size.height,
          x: pos.x,
          y: pos.y,
          maximized: false,
        };
      }
      const toSave: SavedWindowState = lastNormal
        ? { ...lastNormal, maximized }
        : {
            width: size.width,
            height: size.height,
            x: pos.x,
            y: pos.y,
            maximized,
          };
      persistWindowState(toSave);
      onChange?.(toSave);
    } catch {
      // ignore
    }
  };

  const schedule = () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => {
      void captureAndSave();
    }, 400);
  };

  const unlistenResize = await win.onResized(schedule);
  const unlistenMove = await win.onMoved(schedule);
  return () => {
    if (timer) clearTimeout(timer);
    unlistenResize();
    unlistenMove();
  };
}
