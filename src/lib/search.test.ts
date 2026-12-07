import { describe, expect, it } from "vitest";
import { searchInChapters } from "./search";
import type { ChapterText } from "./plotGenerate";

const chapters: ChapterText[] = [
  {
    fileName: "001_a.md",
    title: "第一章",
    content: "# 第一章\n\n鍵はどこにあるの？\n彼は鍵を使った。鍵、鍵、鍵。",
  },
  {
    fileName: "002_b.md",
    title: "第二章",
    content: "Hello world\nhello again",
  },
];

describe("全文検索", () => {
  it("章横断で一致箇所を行番号付きで返す", () => {
    const hits = searchInChapters(chapters, "鍵");
    // 3行目2件 + 4行目3件
    expect(hits.length).toBe(5);
    expect(hits[0]?.fileName).toBe("001_a.md");
    expect(hits[0]?.lineNumber).toBe(3);
    expect(hits[0]?.matchedText).toBe("鍵");
    expect(hits[0]?.snippet).toContain("鍵はどこ");
  });

  it("英字は大文字小文字を区別しない", () => {
    const hits = searchInChapters(chapters, "HELLO");
    expect(hits.length).toBe(2);
    expect(hits[0]?.matchedText).toBe("Hello");
  });

  it("空クエリや一致なしでは空を返す", () => {
    expect(searchInChapters(chapters, "  ")).toEqual([]);
    expect(searchInChapters(chapters, "存在しない語")).toEqual([]);
  });

  it("上限件数で打ち切る", () => {
    const hits = searchInChapters(chapters, "鍵", 2);
    expect(hits.length).toBe(2);
  });
});