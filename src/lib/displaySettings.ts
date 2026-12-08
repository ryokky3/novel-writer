// 表示倍率とウィンドウサイズ設定の純粋ロジック（Tauri APIに依存しないためテスト可能）

export const ZOOM_MIN = 0.5;
export const ZOOM_MAX = 2.0;
export const DEFAULT_ZOOM = 1;

/** Ctrl+ / Ctrl- で段階移動する倍率レベル（ブラウザ慣習の刻み） */
export const ZOOM_LEVELS: readonly number[] = [
  0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2,
];

export const ZOOM_STORAGE_KEY = "novel-writer:zoom";
export const WINDOW_STORAGE_KEY = "novel-writer:window-state";

export const MIN_WINDOW_WIDTH = 640;
export const MIN_WINDOW_HEIGHT = 480;

/** 範囲内に収め、最も近い倍率レベルへ丸める。不正値（NaN等）は100%へ戻す。 */
export function clampZoom(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_ZOOM;
  const clamped = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, value));
  let best = ZOOM_LEVELS[0];
  for (const level of ZOOM_LEVELS) {
    if (Math.abs(level - clamped) < Math.abs(best - clamped)) best = level;
  }
  return best;
}

/** 次の段階へ拡大する倍率。最大値で頭打ちになる。 */
export function zoomInValue(value: number): number {
  const next = ZOOM_LEVELS.find((l) => l > value + 1e-9);
  return next ?? ZOOM_MAX;
}

/** 前の段階へ縮小する倍率。最小値で頭打ちになる。 */
export function zoomOutValue(value: number): number {
  const prev = [...ZOOM_LEVELS].reverse().find((l) => l < value - 1e-9);
  return prev ?? ZOOM_MIN;
}

/** 倍率を「125%」形式で表示する。 */
export function formatZoom(value: number): string {
  return String(Math.round(value * 100)) + "%";
}

/** 保存済み倍率文字列を検証して読み取る。不正値や空の場合は100%。 */
export function parseStoredZoom(raw: string | null): number {
  if (raw === null || raw === "") return DEFAULT_ZOOM;
  const n = Number(raw);
  return Number.isFinite(n) ? clampZoom(n) : DEFAULT_ZOOM;
}

// --- ウィンドウサイズプリセット ---

export type WindowPresetName = "small" | "medium" | "large";
export type WindowPresetSelection = WindowPresetName | "custom";

export const WINDOW_PRESETS: Record<
  WindowPresetName,
  { label: string; width: number; height: number }
> = {
  small: { label: "小さめ", width: 800, height: 600 },
  medium: { label: "普通", width: 1100, height: 800 },
  large: { label: "大きめ", width: 1400, height: 950 },
};

/** ウィンドウサイズ（論理ピクセル）からプリセット名を求める。一致しなければ "custom"。 */
export function presetNameForSize(width: number, height: number): WindowPresetSelection {
  const w = Math.round(width);
  const h = Math.round(height);
  for (const [name, preset] of Object.entries(WINDOW_PRESETS)) {
    if (preset.width === w && preset.height === h) return name as WindowPresetName;
  }
  return "custom";
}

// --- 保存したウィンドウ状態 ---

export type SavedWindowState = {
  width: number;
  height: number;
  x: number | null;
  y: number | null;
  maximized: boolean;
};

/** 保存済みウィンドウ状態JSONを検証して読み取る。最小サイズ未満は切り上げる。 */
export function parseSavedWindow(raw: string | null): SavedWindowState | null {
  if (!raw) return null;
  try {
    const v = JSON.parse(raw) as Partial<SavedWindowState>;
    const width = Number(v.width);
    const height = Number(v.height);
    if (!Number.isFinite(width) || !Number.isFinite(height)) return null;
    const numOrNull = (n: unknown): number | null =>
      typeof n === "number" && Number.isFinite(n) ? n : null;
    return {
      width: Math.max(MIN_WINDOW_WIDTH, Math.round(width)),
      height: Math.max(MIN_WINDOW_HEIGHT, Math.round(height)),
      x: numOrNull(v.x),
      y: numOrNull(v.y),
      maximized: v.maximized === true,
    };
  } catch {
    return null;
  }
}

export type LogicalRect = { x: number; y: number; width: number; height: number };

/**
 * 矩形がモニター上に十分収まっているか。
 * タイトルバーを掴める程度（幅80px以上・高さ40px以上）の重なりを求める。
 */
export function isRectVisibleOnMonitors(rect: LogicalRect, monitors: LogicalRect[]): boolean {
  return monitors.some((m) => {
    const overlapW = Math.min(rect.x + rect.width, m.x + m.width) - Math.max(rect.x, m.x);
    const overlapH = Math.min(rect.y + rect.height, m.y + m.height) - Math.max(rect.y, m.y);
    return overlapW >= 80 && overlapH >= 40;
  });
}

/**
 * 復元先の位置を決める。保存位置がどのモニター上にもなければ null とし、
 * 呼び出し側で画面中央へ配置させる。最大化時は常に位置を引き継がない。
 */
export function resolveWindowPlacement(
  saved: SavedWindowState,
  monitors: LogicalRect[],
): SavedWindowState {
  if (saved.maximized || saved.x === null || saved.y === null) {
    return { ...saved, x: null, y: null };
  }
  const visible = isRectVisibleOnMonitors(
    { x: saved.x, y: saved.y, width: saved.width, height: saved.height },
    monitors,
  );
  return visible ? saved : { ...saved, x: null, y: null };
}
