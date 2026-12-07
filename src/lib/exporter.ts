// エクスポート変換（Phase 4）。Markdown本文から各プラットフォーム記法への変換を行う純粋ロジック。
// 記法は公式仕様（pixivヘルプセンター、pixiv「小説記法アップデート」2026-04-02、
// 青空文庫作業マニュアル入力編）に準拠する。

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
  /** writening: ルビを残すかどうか（falseなら漢字のみ） */
  keepRuby: boolean;
};

export const DEFAULT_EXPORT_OPTIONS: ExportOptions = {
  includeHeader: true,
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

/**
 * Writening記法への変換（https://writening.net/tag の独自タグ仕様に準拠）。
 * - 見出し: 行頭 `[head]`
 * - 太字: `[strong]...[/strong]`
 * - 引用: `[blockquote]...[/blockquote]`
 * - ルビ: 保持時は `漢字《かんじ》`、除去時は基底文字列のみ
 * - 斜体・リンク・コードなどのMarkdown記法は除去する
 */
export function toWritening(content: string, keepRuby = true): string {
  const convertInline = (text: string): string => {
    let result = keepRuby
      ? convertRuby(text, (base, ruby) => `${base}《${ruby}》`)
      : stripRuby(text);
    result = result
      .replace(/\*\*([^*]+)\*\*/g, "[strong]$1[/strong]")
      .replace(/__([^_]+)__/g, "[strong]$1[/strong]")
      .replace(/!\[([^\]]*)\]\([^)]*\)/g, "$1")
      .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
      .replace(/\*([^*]+)\*/g, "$1")
      .replace(/_([^_]+)_/g, "$1")
      .replace(/~~([^~]+)~~/g, "$1")
      .replace(/`([^`]+)`/g, "$1")
      .replace(/<[^>]+>/g, "");
    return result;
  };

  const out: string[] = [];
  let inQuote = false;
  const closeQuote = () => {
    if (inQuote) {
      out.push("[/blockquote]");
      inQuote = false;
    }
  };

  for (const line of content.split("\n")) {
    const heading = /^#{1,6}\s+(.*)$/.exec(line);
    if (heading) {
      closeQuote();
      out.push("[head] " + convertInline(heading[1]));
      continue;
    }
    const quote = /^\s*>\s?(.*)$/.exec(line);
    if (quote) {
      if (!inQuote) {
        out.push("[blockquote]");
        inQuote = true;
      }
      out.push(convertInline(quote[1]));
      continue;
    }
    closeQuote();
    out.push(convertInline(line));
  }
  closeQuote();

  return out.join("\n").replace(/\n{3,}/g, "\n\n").trim();
}
// --- Pixiv記法（公式特殊タグ準拠） ---

/** インライン装飾（太字・斜体・リンクなど）をPixiv記法へ変換する。 */
function formatInlineForPixiv(text: string): string {
  return text
    .replace(/\*\*([^*]+)\*\*/g, "[b:$1]")
    .replace(/__([^_]+)__/g, "[b:$1]")
    .replace(/\*([^*]+)\*/g, "[i:$1]")
    .replace(/_([^_]+)_/g, "[i:$1]")
    .replace(/\[([^\]]+)\]\((https?:[^)\s]+)\)/g, "[[jumpuri:$1 > $2]]")
    .replace(/~~([^~]+)~~/g, "$1")
    .replace(/`([^`]+)`/g, "$1");
}

/**
 * 本文のインライン要素をPixiv記法へ変換する。
 * - ルビ: [[rb:漢字 > かんじ]]
 * - 太字: [b:テキスト] / 斜体: [i:テキスト]（2026年4月追加の特殊タグ）
 * - リンク: [[jumpuri:テキスト > URL]]
 * - 画像: URL中の数値IDがあれば [pixivimage:ID]、なければ代替テキスト
 * - 区切り線（--- など）: ***
 */
export function toPixivInline(content: string): string {
  let result = content.replace(/^[ \t]*(-{3,}|\*{3,}|_{3,})[ \t]*$/gm, "***");
  result = result.replace(
    /!\[([^\]]*)\]\(([^)]+)\)/g,
    (_m, alt: string, url: string) => {
      const id = /(\d{5,})/.exec(url)?.[1];
      return id ? `[pixivimage:${id}]` : alt;
    },
  );
  result = convertRuby(
    result,
    (base, ruby) => `[[rb:${formatInlineForPixiv(base)} > ${formatInlineForPixiv(ruby)}]]`,
  );
  result = formatInlineForPixiv(result);
  result = result.replace(/<[^>]+>/g, "");
  return result;
}

/** 先頭の見出し行（あれば）を章タイトルとして取り出す。 */
function splitFirstHeading(
  content: string,
  fallbackTitle: string,
): { title: string; body: string } {
  const lines = content.split("\n");
  let i = 0;
  while (i < lines.length && lines[i].trim() === "") i++;
  const match = i < lines.length ? /^#{1,6}\s+(.*)$/.exec(lines[i].trim()) : null;
  if (match) {
    return {
      title: match[1].trim(),
      body: lines.slice(i + 1).join("\n").replace(/^\n+/, ""),
    };
  }
  return { title: fallbackTitle, body: content };
}

// --- 青空文庫記法（青空文庫作業マニュアル入力編準拠） ---

/**
 * 青空文庫記法への変換。
 * - ルビ: ｜漢字《かんじ》
 * - 傍点（太字）: text［＃「text」に傍点］（入力者注・前方参照型）
 * - 見出し: text［＃「text」は大/中/小見出し］（4段階以下は注記なし）
 * - リスト: ・ を付ける
 * - 水平線: * * *
 * - リンク/画像/斜体などの記法は除去する
 */
export function toAozora(content: string): string {
  const lines = content.split("\n");
  const out: string[] = [];

  const convertInline = (text: string): string =>
    rubyToAozora(text)
      .replace(/\*\*([^*]+)\*\*/g, "$1［＃「$1」に傍点］")
      .replace(/__([^_]+)__/g, "$1［＃「$1」に傍点］")
      .replace(/!\[([^\]]*)\]\([^)]*\)/g, "")
      .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
      .replace(/\*([^*]+)\*/g, "$1")
      .replace(/_([^_]+)_/g, "$1")
      .replace(/`([^`]+)`/g, "$1")
      .replace(/<[^>]+>/g, "");

  for (const line of lines) {
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (heading) {
      const level = heading[1].length;
      const rawText = heading[2];
      const display = convertInline(rawText);
      // 注記の対象にはルビを含めない（マニュアル4-1参照）
      const target = stripRuby(rawText).replace(/[*_`]/g, "").trim();
      if (level === 1) {
        out.push("", `${display}［＃「${target}」は大見出し］`, "");
      } else if (level === 2) {
        out.push("", `${display}［＃「${target}」は中見出し］`);
      } else if (level === 3) {
        out.push(`${display}［＃「${target}」は小見出し］`);
      } else {
        out.push(display);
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

  // 連続する空行を最大1つに圧縮する（行頭の字下げは保持するため改行のみ除去）
  const result: string[] = [];
  for (const line of out) {
    if (line === "" && result[result.length - 1] === "") continue;
    result.push(line);
  }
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
      : format === "writening"
        ? `[head] ${project.title}\n\n`
        : `# ${project.title}\n\n`
    : "";

  switch (format) {
    case "pixiv": {
      const parts = chapters.map((c, index) => {
        const { title, body } = splitFirstHeading(c.content, c.title);
        const prefix = index > 0 || options.includeHeader ? "[newpage]\n" : "";
        const converted = toPixivInline(body).trim();
        return `${prefix}[chapter:${title}]${converted ? `\n${converted}` : ""}`;
      });
      return `${header}${parts.join("\n\n")}`.trim() + "\n";
    }
    case "writening": {
      const body = chapters
        .map((c) => toWritening(c.content, options.keepRuby))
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