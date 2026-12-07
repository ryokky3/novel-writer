import { Extension } from "@tiptap/core";
import { Plugin, TextSelection } from "@tiptap/pm/state";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import Placeholder from "@tiptap/extension-placeholder";
import Typography from "@tiptap/extension-typography";
import RubyText from "@tiptap/extension-ruby-text";

/**
 * 一括入力された Markdown 見出し記法（`## ` など）を見出しノードへ変換する。
 *
 * Heading 拡張の InputRule は1文字ずつの入力で発火するが、日本語IMEの
 * 変換確定や貼り付けのように文字列がまとめて入る場合には発火しないため、
 * 段落の先頭にある `#{1,6}` + 空白 をトランザクション後に変換する。
 * （空白なしの `#tag` のような行は変換しない。）
 */
const MarkdownHeadingConversion = Extension.create({
  name: "markdownHeadingConversion",
  addProseMirrorPlugins() {
    const editor = this.editor;
    return [
      new Plugin({
        appendTransaction(transactions, _oldState, newState) {
          if (!transactions.some((tr) => tr.docChanged)) return null;
          if (editor.view.composing) return null;

          const headingType = newState.schema.nodes.heading;
          if (!headingType) return null;

          const targets: Array<{ pos: number; level: number; prefixLength: number }> = [];
          newState.doc.descendants((node, pos) => {
            if (node.type.name !== "paragraph") return;
            const match = /^(#{1,6})[ \t]+/.exec(node.textContent);
            if (!match) return;
            const hashes = match[1];
            if (!hashes) return;
            targets.push({ pos, level: hashes.length, prefixLength: match[0].length });
          });
          if (targets.length === 0) return null;

          const tr = newState.tr;
          for (let i = targets.length - 1; i >= 0; i--) {
            const target = targets[i];
            if (!target) continue;
            tr.setNodeMarkup(target.pos, headingType, { level: target.level });
            tr.delete(target.pos + 1, target.pos + 1 + target.prefixLength);
          }
          const mappedFrom = tr.mapping.map(newState.selection.from);
          const mappedTo = tr.mapping.map(newState.selection.to);
          tr.setSelection(TextSelection.create(tr.doc, mappedFrom, mappedTo));
          return tr;
        },
      }),
    ];
  },
});

/** エディタで使う拡張の一覧（App とテストで共有する）。 */
export function createEditorExtensions(placeholder: string) {
  return [
    StarterKit.configure({
      // 履歴（Undo/Redo）は StarterKit に含まれる
    }),
    Markdown,
    Placeholder.configure({ placeholder }),
    Typography,
    RubyText.configure({ allowClickToEdit: true }),
    MarkdownHeadingConversion,
  ];
}