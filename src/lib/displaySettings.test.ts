import { describe, expect, it } from "vitest";
import {
  clampZoom,
  formatZoom,
  MIN_WINDOW_HEIGHT,
  MIN_WINDOW_WIDTH,
  parseSavedWindow,
  parseStoredZoom,
  presetNameForSize,
  resolveWindowPlacement,
  zoomInValue,
  zoomOutValue,
  ZOOM_MAX,
  ZOOM_MIN,
} from "./displaySettings";

describe("表示倍率", () => {
  it("範囲内に収め、最寄りの倍率レベルへ丸める", () => {
    expect(clampZoom(3)).toBe(ZOOM_MAX);
    expect(clampZoom(0.1)).toBe(ZOOM_MIN);
    expect(clampZoom(Number.NaN)).toBe(1);
    expect(clampZoom(Number.POSITIVE_INFINITY)).toBe(1);
    expect(clampZoom(1.24)).toBe(1.25);
    expect(clampZoom(1.02)).toBe(1);
  });

  it("段階的に拡大・縮小する", () => {
    expect(zoomInValue(1)).toBe(1.1);
    expect(zoomInValue(1.1)).toBe(1.25);
    expect(zoomInValue(1.25)).toBe(1.5);
    expect(zoomInValue(ZOOM_MAX)).toBe(ZOOM_MAX);
    expect(zoomOutValue(1)).toBe(0.9);
    expect(zoomOutValue(1.25)).toBe(1.1);
    expect(zoomOutValue(ZOOM_MIN)).toBe(ZOOM_MIN);
  });

  it("保存値の読み取りで不正値を100%にする", () => {
    expect(parseStoredZoom(null)).toBe(1);
    expect(parseStoredZoom("")).toBe(1);
    expect(parseStoredZoom("abc")).toBe(1);
    expect(parseStoredZoom("1.5")).toBe(1.5);
    expect(parseStoredZoom("9")).toBe(ZOOM_MAX);
    expect(parseStoredZoom("0.01")).toBe(ZOOM_MIN);
  });

  it("パーセント表示にする", () => {
    expect(formatZoom(1)).toBe("100%");
    expect(formatZoom(1.25)).toBe("125%");
    expect(formatZoom(0.5)).toBe("50%");
  });
});

describe("ウィンドウプリセット", () => {
  it("サイズからプリセット名を求める", () => {
    expect(presetNameForSize(800, 600)).toBe("small");
    expect(presetNameForSize(1100, 800)).toBe("medium");
    expect(presetNameForSize(1400, 950)).toBe("large");
    expect(presetNameForSize(1024, 768)).toBe("custom");
  });
});

describe("保存ウィンドウ状態", () => {
  const monitors = [{ x: 0, y: 0, width: 1920, height: 1080 }];

  it("JSONを検証して読み取る", () => {
    const s = parseSavedWindow(
      JSON.stringify({ width: 1100, height: 800, x: 100, y: 80, maximized: false }),
    );
    expect(s).toEqual({ width: 1100, height: 800, x: 100, y: 80, maximized: false });
    expect(parseSavedWindow("not json")).toBeNull();
    expect(parseSavedWindow(null)).toBeNull();
    expect(parseSavedWindow(JSON.stringify({ width: "x", height: 800 }))).toBeNull();
  });

  it("最小サイズ未満は切り上げる", () => {
    const s = parseSavedWindow(
      JSON.stringify({ width: 320, height: 200, x: 0, y: 0, maximized: false }),
    );
    expect(s?.width).toBe(MIN_WINDOW_WIDTH);
    expect(s?.height).toBe(MIN_WINDOW_HEIGHT);
  });

  it("画面外の位置は中心配置へ寄せる", () => {
    const offscreen = resolveWindowPlacement(
      { width: 800, height: 600, x: 5000, y: 5000, maximized: false },
      monitors,
    );
    expect(offscreen.x).toBeNull();
    expect(offscreen.y).toBeNull();

    const onsite = resolveWindowPlacement(
      { width: 800, height: 600, x: 100, y: 100, maximized: false },
      monitors,
    );
    expect(onsite.x).toBe(100);
    expect(onsite.y).toBe(100);
  });

  it("最大化時は位置を引き継がない", () => {
    const s = resolveWindowPlacement(
      { width: 800, height: 600, x: 100, y: 100, maximized: true },
      monitors,
    );
    expect(s.maximized).toBe(true);
    expect(s.x).toBeNull();
    expect(s.y).toBeNull();
  });
});
