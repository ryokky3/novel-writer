// 全文検索（Phase 5 §5.6）。章本文からキーワードの一致箇所を列挙する純粋ロジック。

import type { ChapterText } from "./plotGenerate";

export type SearchHit = {
  fileName: string;
  title: string;
  /** 1始まりの行番号 */
  lineNumber: number;
  /** 一致箇所の前後を含む抜粋 */
  snippet: string;
  /** 実際に一致した文字列（原文のまま） */
  matchedText: string;
};

/**
 * 章横断でキーワードを検索する（部分一致、英字は大文字小文字を区別しない）。
 * snippet は一致箇所の前後30文字を含む抜粋（省略時は … 付き）。
 */
export function searchInChapters(
  chapters: ChapterText[],
  query: string,
  limit = 200,
): SearchHit[] {
  const needle = query.trim();
  if (!needle) return [];
  const needleLower = needle.toLowerCase();
  const hits: SearchHit[] = [];

  for (const chapter of chapters) {
    const lines = chapter.content.split("\n");
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i];
      const lowerLine = line.toLowerCase();
      let index = lowerLine.indexOf(needleLower);
      while (index >= 0 && hits.length < limit) {
        const matchedText = line.slice(index, index + needle.length);
        const start = Math.max(0, index - 30);
        const end = Math.min(line.length, index + needle.length + 30);
        const snippet =
          `${start > 0 ? "…" : ""}${line.slice(start, end).trim()}` +
          `${end < line.length ? "…" : ""}`;
        hits.push({
          fileName: chapter.fileName,
          title: chapter.title,
          lineNumber: i + 1,
          snippet,
          matchedText,
        });
        index = lowerLine.indexOf(needleLower, index + needle.length);
      }
      if (hits.length >= limit) return hits;
    }
  }
  return hits;
}