import { describe, expect, it } from "vitest";
import {
  IDEA_CATEGORIES,
  filterIdeas,
  generateRandomPrompt,
} from "./ideaBoard";
import type { IdeaCard } from "./tauri";

const ideas: IdeaCard[] = [
  { id: "1", content: "月でパン屋を開く話", category: "設定", tags: ["SF", "日常"], status: "new" },
  { id: "2", content: "月から逃げる話", category: "プロット", tags: ["SF"], status: "writing" },
  { id: "3", content: "雨の日のセリフ集", category: "セリフ", tags: ["日常"], status: "new" },
];

describe("アイデアボード", () => {
  it("カテゴリで絞り込める", () => {
    expect(IDEA_CATEGORIES).toContain("キャラ");
    const result = filterIdeas(ideas, { category: "設定", tag: "", query: "" });
    expect(result.map((i) => i.id)).toEqual(["1"]);
    expect(filterIdeas(ideas, { category: "all", tag: "", query: "" })).toHaveLength(3);
  });

  it("タグで絞り込める", () => {
    const result = filterIdeas(ideas, { category: "all", tag: "日常", query: "" });
    expect(result.map((i) => i.id)).toEqual(["1", "3"]);
  });

  it("キーワードで本文を検索できる（複合条件）", () => {
    const result = filterIdeas(ideas, { category: "all", tag: "SF", query: "逃げる" });
    expect(result.map((i) => i.id)).toEqual(["2"]);
  });

  it("カテゴリ一覧にPLAN記載の区分が含まれる", () => {
    expect(IDEA_CATEGORIES).toEqual(["キャラ", "プロット", "設定", "セリフ", "世界観"]);
  });

  it("ランダムプロンプトが生成でき、プレースホルダーが残らない", () => {
    for (const rngValue of [0, 0.25, 0.5, 0.99]) {
      const prompt = generateRandomPrompt(() => rngValue);
      expect(prompt.length).toBeGreaterThan(0);
      expect(prompt).not.toContain("{");
      expect(prompt).toContain("？");
    }
  });

  it("rng固定で決定的なプロンプトが生成される", () => {
    const a = generateRandomPrompt(() => 0);
    const b = generateRandomPrompt(() => 0);
    expect(a).toBe(b);
    // rng=0 のときは各リストの先頭が選ばれる
    expect(a).toContain("海底の図書館");
  });
});