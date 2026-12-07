// エクスポート変換（Phase 4）。Markdown本文から各プラットフォーム記法への変換を行う純粋ロジック。

export type ExportChapterInput = {
  fileName: string;
  title: string;
  content: string;
};

export type ExportFormatId =
  | "pixiv"
  | "writening"
  | "aozora"
  | "markdown"
  | "text"
  | "epub"
  | "pdf";

export type ExportOptions = {
  includeHeader: boolean;
  includeToc: boolean;
  /** writening: ルビを残すかどうか（falseなら漢字のみ） */
  keepRuby: boolean;
};

export const DEFAULT_EXPORT_OPTIONS: ExportOptions = {
  includeHeader: true,
  includeToc: true,
  keepRuby: true,
};

export type ExportProfile = {
  id: string;
  name: string;
  format: ExportFormatId;
  options: ExportOptions;
};

const PROFILES_KEY = "novel-writer:export-profiles";

/** エクスポートプロファイル一覧を読み込む。 */
export function loadExportProfiles(): ExportProfile[] {
  try {
    const raw = localStorage.getItem(PROFILES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (p): p is ExportProfile =>
        typeof p === "object" && p !== null && "id" in p && "name" in p && "format" in p,
    );
  } catch {
    return [];
  }
}

/** エクスポートプロファイル一覧を保存する。 */
export function saveExportProfiles(profiles: ExportProfile[]): void {
  try {
    localStorage.setItem(PROFILES_KEY, JSON.stringify(profiles));
  } catch {
    // ignore
  }
}

// --- ルビ変換 ---
// 本文中のルビは TipTap の Markdown 出力で <ruby>漢字<rt>かんじ</rt></ruby> 形式。

const RUBY_WITH_RP =
  /<ruby>(.*?)<rp>\(<\/rp><rt>(.*?)<\/rt><rp>\)<\/rp><\/ruby>/g;
const RUBY_SIMPLE = /<ruby>(.*?)<rt>(.*?)<\/rt><\/ruby>/g;

function convertRuby(content: string, convert: (base: string, ruby: string) => string): string {
  return content
    .replace(RUBY_WITH_RP, (_m, base: string, ruby: string) => convert(base, ruby))
    .replace(RUBY_SIMPLE, (_m, base: string, ruby: string) => convert(base, ruby));
}

/** Pixiv記法ルビ: [[rb:漢字 > かんじ]] */
export function rubyToPixiv(content: string): string {
  return convertRuby(content, (base, ruby) => `[[rb:${base} > ${ruby}]]`);
}

/** ルビを外して基底文字列だけにする。 */
export function stripRuby(content: string): string {
  return convertRuby(content, (base) => base);
}

/** 青空文庫記法ルビ: ｜漢字《かんじ》 */
export function rubyToAozora(content: string): string {
  return convertRuby(content, (base, ruby) => `｜${base}《${ruby}》`);
}

// --- 見出し・装飾の変換 ---

/**
 * Markdown見出しを1段階深くする（# → ##）。
 * Pixivでは作品タイトル(#)と章見出し(##)を使い分けるため。
 */
export function demoteHeadings(content: string): string {
  return content.replace(/^(#{1,5})(\s)/gm, (_m, hashes: string, space: string) => {
    const level = Math.min(hashes.length + 1, 6);
    return `${"#".repeat(level)}${space}`;
  });
}

/**
 * 青空文庫記法への変換。
 * - # 見出し（大見出し）: 全角空白で中央寄せし前後に空行
 * - ## 見出し（中見出し）: 前に空行
 * - ### 見出し（小見出し）: そのまま
 * - **太字**: 傍点（｜text《※傍点「・」》）
 * - リスト: ・ を付ける
 * - 水平線: * * *
 * - リンク/画像/強調記法は除去する
 */
export function toAozora(content: string): string {
  const lines = content.split("\n");
  const out: string[] = [];

  const convertInline = (text: string): string =>
    rubyToAozora(text)
      .replace(/\*\*([^*]+)\*\*/g, "｜$1《※傍点「・」》")
      .replace(/__([^_]+)__/g, "｜$1《※傍点「・」》")
      .replace(/!\[([^\]]*)\]\([^)]*\)/g, "")
      .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
      .replace(/\*([^*]+)\*/g, "$1")
      .replace(/_([^_]+)_/g, "$1")
      .replace(/`([^`]+)`/g, "$1")
      .replace(/<[^>]+>/g, "");

  for (const rawLine of lines) {
    const line = rawLine;
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (heading) {
      const level = heading[1].length;
      const text = convertInline(heading[2]);
      if (level === 1) {
        out.push("", "　　　　" + text, "");
      } else if (level === 2) {
        out.push("", text);
      } else {
        out.push(text);
      }
      continue;
    }
    if (/^\s*(-{3,}|\*{3,}|_{3,})\s*$/.test(line)) {
      out.push("", "* * *", "");
      continue;
    }
    const listItem = /^\s*[-*+]\s+(.*)$/.exec(line) ?? /^\s*\d+\.\s+(.*)$/.exec(line);
    if (listItem) {
      out.push("・" + convertInline(listItem[1]));
      continue;
    }
    if (/^\s*>/.test(line)) {
      out.push(convertInline(line.replace(/^\s*>\s?/, "")));
      continue;
    }
    out.push(convertInline(line));
  }

  // 連続する空行を最大1つに圧縮する
  const result: string[] = [];
  for (const line of out) {
    if (line === "" && result[result.length - 1] === "") continue;
    result.push(line);
  }
  // 全角空白（中央寄せした見出しの字下げ）を消さないよう、改行だけを端から除く
  return result.join("\n").replace(/^\n+/, "").replace(/\n+$/, "");
}

/** プレーンテキスト化（記法を除去し、ルビは基底文字列のみ）。 */
export function toPlainText(content: string): string {
  return stripRuby(content)
    .replace(/^#{1,6}\s+/gm, "")
    .replace(/\*\*([^*]+)\*\*/g, "$1")
    .replace(/__([^_]+)__/g, "$1")
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, "")
    .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
    .replace(/\*([^*]+)\*/g, "$1")
    .replace(/_([^_]+)_/g, "$1")
    .replace(/```[a-zA-Z]*\n?/g, "")
    .replace(/```/g, "")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/^\s*>\s?/gm, "")
    .replace(/^\s*[-*+]\s+/gm, "")
    .replace(/^\s*\d+\.\s+/gm, "")
    .replace(/<[^>]+>/g, "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

export type ExportProject = { title: string; author: string };

function demoteAndRuby(content: string): string {
  return demoteHeadings(rubyToPixiv(content));
}

/** テキスト系フォーマットの書き出し本文を構築する（epub/pdfは対象外）。 */
export function buildExportText(
  format: Exclude<ExportFormatId, "epub" | "pdf">,
  project: ExportProject,
  chapters: ExportChapterInput[],
  options: ExportOptions,
): string {
  const header = options.includeHeader
    ? format === "aozora"
      ? `${project.title}\n${project.author}\n\n`
      : `# ${project.title}\n\n`
    : "";

  switch (format) {
    case "pixiv": {
      const toc = options.includeToc && chapters.length > 1 ? "[toc]\n\n" : "";
      const body = chapters.map((c) => demoteAndRuby(c.content)).join("\n\n[page]\n\n");
      return `${header}${toc}${body}`.trim() + "\n";
    }
    case "writening": {
      const body = chapters
        .map((c) => (options.keepRuby ? c.content : stripRuby(c.content)))
        .join("\n\n---\n\n");
      return `${header}${body}`.trim() + "\n";
    }
    case "aozora": {
      const body = chapters.map((c) => toAozora(c.content)).join("\n\n");
      return `${header}${body}`.trim() + "\n";
    }
    case "markdown": {
      const body = chapters.map((c) => c.content).join("\n\n---\n\n");
      return `${header}${body}`.trim() + "\n";
    }
    case "text": {
      const body = chapters.map((c) => toPlainText(c.content)).join("\n\n");
      return `${header}${body}`.trim() + "\n";
    }
  }
}

/** 書き出し対象の文字数を数える（空白を除く）。 */
export function countExportChars(text: string): number {
  return text.replace(/\s/g, "").length;
}