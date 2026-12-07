// @vitest-environment jsdom
import { afterEach, describe, expect, it } from "vitest";
import { Editor } from "@tiptap/core";
import { createEditorExtensions } from "./editorExtensions";

const editors: Editor[] = [];

function createEditor(content = "") {
  const element = document.createElement("div");
  document.body.appendChild(element);
  const editor = new Editor({
    element,
    extensions: createEditorExtensions("テスト"),
    content,
    contentType: "markdown",
  });
  editors.push(editor);
  return editor;
}

afterEach(() => {
  while (editors.length) {
    editors.pop()?.destroy();
  }
  document.body.innerHTML = "";
});

/** 1文字ずつタイプ入力したときのように InputRule を経由して入力する。 */
function typeText(editor: Editor, text: string) {
  for (const ch of text) {
    const { from, to } = editor.state.selection;
    const handled = editor.view.someProp("handleTextInput", (handler) =>
      handler(editor.view, from, to, ch, () =>
        editor.view.state.tr.insertText(ch, from, to),
      ),
    );
    if (!handled) {
      editor.view.dispatch(editor.state.tr.insertText(ch));
    }
  }
}

describe("Markdownエディタ（見出し含む）", () => {
  it("Markdownの見出しを読み込んで往復変換できる", () => {
    const editor = createEditor("# 大見出し\n\n## 中見出し\n\n### 小見出し\n\n本文です。");
    const levels: number[] = [];
    editor.state.doc.descendants((node) => {
      if (node.type.name === "heading") {
        levels.push((node.attrs.level as number) ?? 1);
      }
    });
    expect(levels).toEqual([1, 2, 3]);

    const md = editor.getMarkdown();
    expect(md).toContain("# 大見出し");
    expect(md).toContain("## 中見出し");
    expect(md).toContain("### 小見出し");
    expect(md).toContain("本文です。");
  });

  it("文字入力で `## ` と打つと見出しに変換される", () => {
    const editor = createEditor("");
    editor.commands.focus();
    typeText(editor, "## ");
    typeText(editor, "見出し");

    const first = editor.state.doc.firstChild;
    expect(first?.type.name).toBe("heading");
    expect(first?.attrs.level).toBe(2);
    expect(editor.getMarkdown()).toContain("## 見出し");
  });

  it("一括入力でも見出しに変換される（IME変換確定時など）", () => {
    const editor = createEditor("");
    editor.commands.focus();
    editor.view.dispatch(editor.state.tr.insertText("## 見出し"));

    const first = editor.state.doc.firstChild;
    expect(first?.type.name).toBe("heading");
    expect(first?.attrs.level).toBe(2);
    expect(editor.getMarkdown()).toContain("## 見出し");
  });

  it("見出し記号だけの一括入力でも見出しになる", () => {
    const editor = createEditor("");
    editor.commands.focus();
    editor.view.dispatch(editor.state.tr.insertText("### "));

    const first = editor.state.doc.firstChild;
    expect(first?.type.name).toBe("heading");
    expect(first?.attrs.level).toBe(3);
  });

  it("H2コマンド（見出しボタン相当）で段落と見出しを切り替えられる", () => {
    const editor = createEditor("章のタイトル");
    editor.commands.selectAll();
    expect(editor.commands.toggleHeading({ level: 2 })).toBe(true);
    expect(editor.getMarkdown()).toContain("## 章のタイトル");

    editor.commands.setTextSelection(2);
    expect(editor.commands.toggleHeading({ level: 2 })).toBe(true);
    expect(editor.getMarkdown()).not.toContain("## 章のタイトル");
    expect(editor.getMarkdown()).toContain("章のタイトル");
  });

  it("空白のない「#tag」は見出しに変換しない", () => {
    const editor = createEditor("");
    editor.commands.focus();
    editor.view.dispatch(editor.state.tr.insertText("#tagのメモ"));

    expect(editor.state.doc.firstChild?.type.name).toBe("paragraph");
  });

  it("リスト・強調などの基本Markdownも往復できる", () => {
    const editor = createEditor("**強調** と通常文\n\n- 項目1\n- 項目2\n");
    const md = editor.getMarkdown();
    expect(md).toContain("**強調**");
    expect(md).toContain("- 項目1");
    expect(md).toContain("- 項目2");
  });

  it("見出しノードが h2 要素として描画される", () => {
    const editor = createEditor("## 中見出し");
    expect(editor.getHTML()).toContain("<h2");
  });

});