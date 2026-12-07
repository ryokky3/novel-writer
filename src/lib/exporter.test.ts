// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import {
  buildExportText,
  countExportChars,
  demoteHeadings,
  loadExportProfiles,
  rubyToAozora,
  rubyToPixiv,
  saveExportProfiles,
  stripRuby,
  toAozora,
  toPlainText,
  type ExportChapterInput,
  type ExportProfile,
} from "./exporter";

const chapters: ExportChapterInput[] = [
  {
    fileName: "001_prologue.md",
    title: "序章",
    content: "# 序章\n\n彼は<ruby>鍵<rt>かぎ</rt></ruby>を握った。**決意**が固まった。",
  },
  {
    fileName: "002_chapter.md",
    title: "第一章",
    content: "# 第一章\n\n旅が始まった。\n\n---\n\n彼は笑った。",
  },
];

const project = { title: "テスト小説", author: "作者名" };
const opts = { includeHeader: true, includeToc: true, keepRuby: true };

describe("Pixiv記法エクスポータ", () => {
  it("ルビを [[rb:漢字 > かんじ]] 形式に変換する", () => {
    expect(rubyToPixiv("<ruby>漢字<rt>かんじ</rt></ruby>を開く")).toBe(
      "[[rb:漢字 > かんじ]]を開く",
    );
  });

  it("作品タイトル(#)・[toc]・章見出し(##)・[page]を含む本文を作る", () => {
    const text = buildExportText("pixiv", project, chapters, opts);
    expect(text).toContain("# テスト小説");
    expect(text).toContain("[toc]");
    expect(text).toContain("## 序章");
    expect(text).toContain("## 第一章");
    expect(text).toContain("[page]");
    expect(text).toContain("[[rb:鍵 > かぎ]]");
  });

  it("見出しを1段階深くする", () => {
    expect(demoteHeadings("# A\n\n## B\n\n###### F")).toBe("## A\n\n### B\n\n###### F");
  });
});

describe("Writeningエクスポータ", () => {
  it("ルビ除去オプションで基底文字列だけになる", () => {
    expect(stripRuby("<ruby>漢字<rt>かんじ</rt></ruby>")).toBe("漢字");
    const text = buildExportText("writening", project, chapters, {
      ...opts,
      keepRuby: false,
    });
    expect(text).not.toContain("かぎ");
    expect(text).toContain("鍵を握った");
    expect(text).toContain("# 序章");
  });

  it("ルビ保持オプションでは元の表記を残す", () => {
    const text = buildExportText("writening", project, chapters, opts);
    expect(text).toContain("<ruby>鍵<rt>かぎ</rt></ruby>");
  });
});

describe("青空文庫エクスポータ", () => {
  it("ルビを ｜漢字《かんじ》 形式に変換する", () => {
    expect(rubyToAozora("<ruby>漢字<rt>かんじ</rt></ruby>")).toBe("｜漢字《かんじ》");
  });

  it("タイトル・著者行と傍点変換を含む", () => {
    const text = buildExportText("aozora", project, chapters, opts);
    expect(text.startsWith("テスト小説\n作者名")).toBe(true);
    expect(text).toContain("｜決意《※傍点「・」》");
    expect(text).toContain("* * *");
  });

  it("見出しレベルに応じた行頭処理をする", () => {
    const aozora = toAozora("# 大見出し\n\n## 中見出し\n\n### 小見出し\n\n本文");
    expect(aozora).toContain("　　　　大見出し");
    expect(aozora).toContain("\n\n中見出し");
    expect(aozora).toContain("小見出し");
  });
});

describe("プレーンテキスト/Markdownエクスポータ", () => {
  it("プレーンテキストでは記法が除去される", () => {
    const text = toPlainText("# 章題\n\n**太字**と<ruby>漢字<rt>かんじ</rt></ruby>と[リンク](https://example.com)");
    expect(text).toContain("章題");
    expect(text).toContain("太字と漢字とリンク");
    expect(text).not.toContain("**");
    expect(text).not.toContain("かんじ");
  });

  it("Markdownエクスポータは章を区切り線でつなぐ", () => {
    const text = buildExportText("markdown", project, chapters, opts);
    expect(text).toContain("# 序章");
    expect(text).toContain("---");
    expect(text).toContain("# 第一章");
  });

  it("文字数を数えられる（空白を除く）", () => {
    expect(countExportChars("あ い\nう")).toBe(3);
  });
});

describe("エクスポートプロファイル", () => {
  beforeEach(() => {
    localStorage.clear();
  });

  it("保存と読み込みが往復できる", () => {
    const profiles: ExportProfile[] = [
      {
        id: "p1",
        name: "Pixiv用",
        format: "pixiv",
        options: { includeHeader: true, includeToc: true, keepRuby: true },
      },
    ];
    saveExportProfiles(profiles);
    const loaded = loadExportProfiles();
    expect(loaded).toHaveLength(1);
    expect(loaded[0]?.name).toBe("Pixiv用");
    expect(loaded[0]?.format).toBe("pixiv");
  });

  it("何も保存されていない場合は空配列を返す", () => {
    expect(loadExportProfiles()).toEqual([]);
  });
});