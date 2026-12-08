# Novel Writer

Windows / macOS / Linux 向けのデスクトップ小説執筆アプリです。
Tauri 2（Rust）+ React + TypeScript + Vite + Tailwind CSS で構築されています。

**「プロット不要」を第一級の利用形態**として設計されており、思いついたときに1話だけ書く
「Quick Write」でも、章立て・キャラクター・伏線を管理する本格執筆でも、どちらでも使えます。

## 起動方法

前提: Node.js 22+（推奨: 24 LTS）と Rust ツールチェーン（rustup）

```bash
npm install          # 初回のみ
npm run tauri dev    # 開発モードでアプリを起動（ホットリロード付き）
```

`npm run dev` だけでもブラウザでUIを確認できますが、ファイル保存などの
Tauri機能は動きません。動作確認には `npm run tauri dev` を使ってください。

配布用インストーラー（MSI / NSIS / dmg / AppImage等）は
`npm run tauri build` で生成されます（`src-tauri/target/release/bundle/`）。

## 機能

### 執筆エディタ（Core）
- TipTap ベースのMarkdownエディタ（見出し・リスト・強調などに対応。`## ` と打つと見出しになります）
- 字数カウントと字数目標の設定（目標との差分・進捗バー表示）
- 縦書き／横書き切替、フォーカスモード（Escで終了）
- ルビ挿入（選択範囲・カーソル周辺の単語）
- 元に戻す／やり直し、ライト／ダークテーマ（設定は自動保存）
- 自動保存（1.5秒デバウンス）、`Ctrl+S` 保存

### Quick Write モード（デフォルト）
- 単一の `.md` ファイルを直接開いて編集します。プロジェクト概念は介在しません。

### プロジェクトモード（プロット管理はオプション）
プロット機能は初期状態では表示されず、「プロットを有効化」の確認ダイアログを経て有効になります。

- **章立てツリー**: ドラッグ＆ドロップで章の並び替え（ファイル名の連番も自動で付け直されます）
- **シーンカード**: 章への紐付け・要約・場所・時間・登場キャラクター
- **キャラクター管理**: 名前・役割・説明・タグ・登場章
- **相関図**: React Flow によるキャラクター関係図（ドラッグ可能）
- **伏線管理**: 未回収／回収済みの状態と、張った章・回収した章の記録
- **プロット逆生成**: 章本文からキャラ候補・シーン要約・伏線候補（疑問文・キーワード）を検出し、確認して取り込みます
- **プロットテンプレート**: 三幕構成／起承転結／英雄の旅をシーン雛形として適用

### アイデアボード
- アイデアカードの追加・編集・削除（カテゴリ: キャラ／プロット／設定／セリフ／世界観）
- カテゴリチップ・タグ・キーワードで絞り込み
- 「もし〜なら？」形式のランダムプロンプト生成
- カードから「章として書き始める」で執筆へ昇格

### 検索・履歴
- **全文検索**: プロジェクト横断（またはQuick Writeファイル内）で部分一致検索。結果をクリックすると該当箇所がエディタで選択状態になります
- **自動バックアップ・履歴**: 章の上書き保存のたびに前内容が `.novel/history/` に保存されます（章ごとに最大20世代）。エディタ上部の「履歴」から閲覧・復元できます

### 同期
- **フォルダ同期**: プロジェクトを指定フォルダへコピーします。Dropbox / OneDrive /
  Google Drive の同期フォルダを指定すれば、そのままクラウド同期として使えます
  （OAuth方式の直接API同期は実装していません）
- **競合解決**: 内容が異なり同期先の方が新しいファイルを競合候補として検出し、
  ファイルごとに「ローカルを優先（上書き）」か「同期先を取り込む」かを選べます

### エクスポート（ツールバー「エクスポート」）
対象章の選択・オプション・プレビューの確認・プロファイル保存ができます。

| 形式 | 内容 |
| --- | --- |
| Pixiv記法 | `[newpage]` 改ページ、`[chapter:タイトル]` 章見出し（章一覧が目次になります）、ルビ `[[rb:漢字 > かんじ]]`、太字 `[b:]`・斜体 `[i:]`、リンク `[[jumpuri:]]`、画像 `[pixivimage:]` |
| Writening記法 | 独自タグ形式（`[head]` 見出し、`[strong]` 太字、`[blockquote]` 引用）。ルビは保持（`漢字《かんじ》`）／除去を切替可能 |
| 青空文庫 | ルビ `｜漢字《かんじ》`、傍点 `text［＃「text」に傍点］`、見出し注記 `［＃「text」は大/中/小見出し］`、タイトル・著者行 |
| EPUB | EPUB3形式（タイトルページ・目次・章ごとのXHTML）をRust側で生成 |
| PDF | プレビューを印刷エリアとして描画し、印刷ダイアログからPDFとして保存 |
| Markdown / テキスト | 素のMarkdown／記法を除去したプレーンテキスト |

## データ構造（プロジェクト）

```
MyNovel/
├── project.json          # タイトル・著者など
├── chapters/             # 章ファイル（001_タイトル.md 形式、Markdown）
│   ├── 001_序章.md
│   └── 002_第一章.md
├── plot/                 # Phase 2（プロット管理）
│   ├── characters.json
│   ├── scenes.json
│   ├── foreshadowing.json
│   └── relationships.json
├── ideas/
│   └── brainstorm.json   # Phase 3（アイデアカード）
└── .novel/               # アプリ内部データ
    └── history/          # 自動バックアップ履歴（最大20世代/章）
```

## 開発

```bash
npm test                                   # フロント単体テスト（Vitest）
npx tsc --noEmit                           # 型チェック
npm run build                              # フロントのビルド
cargo test --manifest-path src-tauri/Cargo.toml  # Rust単体テスト
npm run tauri dev                          # アプリ起動（開発）
npm run tauri build                        # インストーラー生成
```

### GitHub Actions

- **CI**（push / プルリクエスト）: フロントエンド（型チェック・テスト・ビルド）と
  Rust（`cargo test`）を実行します
- **Release**（`v*` タグ）: Windows / macOS（Universal）/ Linux のインストーラーを
  ビルドし、ドラフトリリースを作成します

```bash
git tag v0.2.0
git push origin v0.2.0   # リリースが作成される
```

開発版（dev）を出したいときは、GitHub Actions の Release ワークフローを
手動実行（workflow_dispatch）します。タグ入力（例: v0.1.0-dev.1）と
「開発版として公開」にチェックすると、Windows / macOS / Linux の
インストーラーを含むプレリリースが作成されます。タグを空欄にすると
v0.1.0-dev.YYYYMMDD.<実行番号> が自動生成されます。
## 技術スタック

- フロントエンド: React 19 / TypeScript / Vite / Tailwind CSS v4 / TipTap / Zustand /
  @dnd-kit / React Flow（@xyflow/react）/ Marked
- バックエンド: Tauri 2 / Rust（serde / zip / pulldown-cmark）