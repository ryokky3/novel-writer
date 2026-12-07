import { describe, expect, it } from "vitest";
import {
  extractCharacterCandidates,
  extractForeshadowingCandidates,
  generateScenes,
  summarizeChapter,
  templateScenes,
  PLOT_TEMPLATES,
  type ChapterText,
} from "./plotGenerate";

const ch1: ChapterText = {
  fileName: "001_prologue.md",
  title: "序章",
  content:
    "# 序章\n\n朝、ケンジは駅へ向かった。ケンジは言った。「行こう」とユウスケは言った。ユウスケは笑った。ケンジが答えた。",
};

describe("プロット逆生成", () => {
  it("会話と主語パターンからキャラ候補を抽出する", () => {
    const candidates = extractCharacterCandidates([ch1], []);
    const names = candidates.map((c) => c.name);
    expect(names).toContain("ケンジ");
    expect(names).toContain("ユウスケ");
    const kenji = candidates.find((c) => c.name === "ケンジ");
    expect(kenji?.chapterFiles).toContain("001_prologue.md");
  });

  it("既存キャラクターは候補から除外する", () => {
    const candidates = extractCharacterCandidates([ch1], ["ケンジ"]);
    expect(candidates.map((c) => c.name)).not.toContain("ケンジ");
  });

  it("章の要約は冒頭の本文2行を切り出す", () => {
    expect(summarizeChapter("# 章題\n\n最初の文です。\n次の文です。\n三つ目です。")).toBe(
      "最初の文です。 次の文です。",
    );
  });

  it("シーン下書きは既存シーンのある章を除外する", () => {
    const scenes = generateScenes([ch1], ["001_prologue.md"]);
    expect(scenes).toEqual([]);
    const drafts = generateScenes([ch1], []);
    expect(drafts[0]?.chapterFile).toBe("001_prologue.md");
    expect(drafts[0]?.title).toBe("序章");
  });

  it("疑問文と繰り返し語から伏線候補を検出する", () => {
    const ch: ChapterText = {
      fileName: "002_chapter.md",
      title: "第二章",
      content:
        "秘密の鍵はどこにあるの？彼らは秘密の鍵を手に取った。秘密の鍵が光った。秘密の鍵をしまった。",
    };
    const candidates = extractForeshadowingCandidates([ch]);
    expect(candidates.some((c) => c.kind === "question")).toBe(true);
    expect(candidates.some((c) => c.title === "秘密")).toBe(true);
  });

  it("テンプレートを適用するとシーン下書きが得られる", () => {
    expect(PLOT_TEMPLATES.length).toBeGreaterThanOrEqual(3);
    const scenes = templateScenes("three-act");
    expect(scenes.length).toBe(3);
    expect(scenes[0]?.title).toContain("第一幕");
    expect(templateScenes("unknown-id")).toEqual([]);
  });
});