// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import {
  buildExportText,
  countExportChars,
  loadExportProfiles,
  rubyToAozora,
  rubyToPixiv,
  saveExportProfiles,
  toAozora,
  toPixivInline,
  toWritening,
  toPlainText,
  type ExportChapterInput,
  type ExportProfile,
} from "./exporter";

const chapters: ExportChapterInput[] = [
  {
    fileName: "001_prologue.md",
    title: "序章",
    content: "# 序章\n\n彼は<ruby>鍵<rt>かぎ</rt></ruby>を握った。**決意**と*希望*が固まった。",
  },
  {
    fileName: "002_chapter.md",
    title: "第一章",
    content: "# 第一章\n\n旅が始まった。\n\n---\n\n彼は笑った。",
  },
];

const project = { title: "テスト小説", author: "作者名" };
const opts = { includeHeader: true, keepRuby: true };

describe("Pixiv記法エクスポータ", () => {
  it("ルビを [[rb:漢字 > かんじ]] 形式に変換する", () => {
    expect(rubyToPixiv("<ruby>漢字<rt>かんじ</rt></ruby>を開く")).toBe(
      "[[rb:漢字 > かんじ]]を開く",
    );
  });

  it("作品タイトル・[newpage]・[chapter:]・新記法の装飾を含む本文を作る", () => {
    const text = buildExportText("pixiv", project, chapters, opts);
    expect(text).toContain("# テスト小説");
    expect(text).toContain("[newpage]");
    expect(text).toContain("[chapter:序章]");
    expect(text).toContain("[chapter:第一章]");
    expect(text).toContain("[[rb:鍵 > かぎ]]");
    expect(text).toContain("[b:決意]");
    expect(text).toContain("[i:希望]");
    expect(text).not.toContain("[toc]");
    expect(text).not.toContain("[page]");
  });

  it("太字・斜体・リンク・画像を特殊タグへ変換する", () => {
    const converted = toPixivInline(
      "**太字**と*斜体*と[リンク](https://example.com)と![挿絵](https://pixiv.net/artworks/12345678)",
    );
    expect(converted).toContain("[b:太字]");
    expect(converted).toContain("[i:斜体]");
    expect(converted).toContain("[[jumpuri:リンク > https://example.com]]");
    expect(converted).toContain("[pixivimage:12345678]");
    expect(toPixivInline("a\n\n---\n\nb")).toContain("a\n\n***\n\nb");
  });
});

describe("Writeningエクスポータ", () => {
  it("見出しは[head]、太字は[strong]タグに変換される", () => {
    const text = buildExportText("writening", project, chapters, opts);
    expect(text).toContain("[head] テスト小説");
    expect(text).toContain("[head] 序章");
    expect(text).toContain("[strong]決意[/strong]");
    expect(text).toContain("希望");
    expect(text).not.toContain("**");
    expect(text).not.toContain("# 序章");
  });

  it("ルビ保持時は《》形式、除去時は基底文字列だけになる", () => {
    const kept = buildExportText("writening", project, chapters, opts);
    expect(kept).toContain("鍵《かぎ》");
    const stripped = buildExportText("writening", project, chapters, {
      ...opts,
      keepRuby: false,
    });
    expect(stripped).not.toContain("かぎ");
    expect(stripped).toContain("鍵を握った");
  });

  it("引用は[blockquote]で囲まれる", () => {
    const converted = toWritening("> 引用文です\n\n通常文です。");
    expect(converted).toContain("[blockquote]");
    expect(converted).toContain("引用文です");
    expect(converted).toContain("[/blockquote]");
  });
});

describe("青空文庫エクスポータ", () => {
  it("ルビを ｜漢字《かんじ》 形式に変換する", () => {
    expect(rubyToAozora("<ruby>漢字<rt>かんじ</rt></ruby>")).toBe("｜漢字《かんじ》");
  });

  it("タイトル・著者行と傍点変換を含む", () => {
    const text = buildExportText("aozora", project, chapters, opts);
    expect(text.startsWith("テスト小説\n作者名")).toBe(true);
    expect(text).toContain("決意［＃「決意」に傍点］");
    expect(text).toContain("* * *");
  });

  it("見出しレベルに応じた行頭処理をする", () => {
    const aozora = toAozora("# 大見出し\n\n## 中見出し\n\n### 小見出し\n\n本文");
    expect(aozora).toContain("大見出し［＃「大見出し」は大見出し］");
    expect(aozora).toContain("中見出し［＃「中見出し」は中見出し］");
    expect(aozora).toContain("小見出し［＃「小見出し」は小見出し］");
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
        options: { includeHeader: true, keepRuby: true },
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