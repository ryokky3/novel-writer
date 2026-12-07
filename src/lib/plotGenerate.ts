// プロット逆生成（Phase 2 §5.2.1）の純粋ロジック。
//! 章テキストからキャラ候補・シーン要約・伏線候補をヒューリスティクスで抽出する（AI不使用）。

export type ChapterText = {
  fileName: string;
  title: string;
  content: string;
};

export type CharacterCandidate = {
  name: string;
  count: number;
  chapterFiles: string[];
};

export type SceneDraft = {
  title: string;
  chapterFile: string;
  summary: string;
};

export type ForeshadowingCandidate = {
  title: string;
  description: string;
  chapterFile: string;
  kind: "question" | "keyword";
  count: number;
};

const NAME_STOPWORDS = new Set([
  "今日", "明日", "昨日", "今朝", "今夜", "毎朝", "毎晩", "本当", "本当に",
  "私", "彼", "彼女", "僕", "俺", "あたし", "みんな", "誰", "何", "自分",
  "相手", "男", "女", "人", "声", "目", "手", "足", "頭", "顔", "心",
  "朝", "夜", "昼", "午前", "午後", "部屋", "家", "駅", "学校",
  "それ", "これ", "あれ", "ここ", "そこ", "あそこ", "少し", "少々",
  "何も", "誰も", "誰か", "何か", "とても", "本当に", "やっぱり",
  "コーヒー", "アパート", "マンション", "コンビニ", "テレビ", "スマホ",
]);

const KEYWORD_STOPWORDS = new Set([
  "今日", "明日", "昨日", "本当", "日本", "日本語", "時間", "場所",
  "自分", "相手", "誰か", "何か", "少し", "今回", "前回", "次回",
  "午前", "午後", "午前中", "気持ち", "表情", "声", "目", "手",
]);

function stripTrailingParticles(name: string): string {
  let result = name;
  const particles = "はがもにをへとやねよ";
  while (result.length > 2 && particles.includes(result[result.length - 1])) {
    result = result.slice(0, -1);
  }
  return result;
}

function isValidCandidateName(name: string): boolean {
  return (
    name.length >= 2 &&
    name.length <= 8 &&
    !NAME_STOPWORDS.has(name) &&
    !/^\d+$/.test(name)
  );
}

/**
 * 章本文から登場人物候補を抽出する。
 * 会話の言及パターン（「…」とXは言った）と主語+動詞パターン（Xは言った等）、
 * 繰り返し現れるカタカナ語を手がかりにする。
 */
export function extractCharacterCandidates(
  chapters: ChapterText[],
  existingNames: string[],
): CharacterCandidate[] {
  const existing = new Set(existingNames);
  const counts = new Map<string, number>();
  const chaptersOf = new Map<string, Set<string>>();
  const katakanaCounts = new Map<string, number>();

  const add = (rawName: string, fileName: string) => {
    // 捕捉が助詞や動詞の開始まで伸びている場合は名前の部分だけを取り出す
    let name = rawName.trim();
    const cutAt = name.search(/[はがもにをへ言答笑叫見聞走歩立座振]/);
    if (cutAt === 0) return;
    if (cutAt > 0) name = name.slice(0, cutAt);
    name = stripTrailingParticles(name);
    if (/^[とをはがもにをへ]/.test(name)) return;
    if (!isValidCandidateName(name) || existing.has(name)) return;
    counts.set(name, (counts.get(name) ?? 0) + 1);
    if (!chaptersOf.has(name)) chaptersOf.set(name, new Set());
    chaptersOf.get(name)?.add(fileName);
  };

  for (const chapter of chapters) {
    const { content, fileName } = chapter;
    // 「…」とX（は言った等）
    for (const m of content.matchAll(/「[^」]{1,80}」\s*と\s*([ぁ-んァ-ヶ一-龠々]{2,6})/g)) {
      if (m[1]) add(m[1], fileName);
    }
    // Xは/が 言った・答えた・笑った…
    for (const m of content.matchAll(
      /([ぁ-んァ-ヶ一-龠々]{2,6})(?:は|が|も)(?:言っ|答え|叫ん|うなず|笑っ|聞い|見上げ|振り返|首を|目を|走っ|歩い|立っ|座っ)/g,
    )) {
      if (m[1]) add(m[1], fileName);
    }
    // カタカナ語（3回以上で候補にする）
    for (const m of content.matchAll(/([ァ-ヶー]{2,10})/g)) {
      const name = m[1];
      if (!name || !isValidCandidateName(name) || existing.has(name)) continue;
      katakanaCounts.set(name, (katakanaCounts.get(name) ?? 0) + 1);
      if (!chaptersOf.has(name)) chaptersOf.set(name, new Set());
      chaptersOf.get(name)?.add(fileName);
    }
  }

  for (const [name, count] of katakanaCounts) {
    if (count >= 3 && !counts.has(name)) {
      counts.set(name, count);
    }
  }

  return [...counts.entries()]
    .filter(([, count]) => count >= 2)
    .map(([name, count]) => ({
      name,
      count,
      chapterFiles: [...(chaptersOf.get(name) ?? [])],
    }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name))
    .slice(0, 12);
}

/** 章冒頭の本文（見出し・空行を除く最初の2行）を要約として切り出す。 */
export function summarizeChapter(content: string): string {
  const lines = content
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l.length > 0 && !l.startsWith("#") && !/^[-*]{3,}$/.test(l));
  const summary = lines.slice(0, 2).join(" ");
  return summary.length > 140 ? `${summary.slice(0, 140)}…` : summary;
}

/** 章ごとにシーン下書きを生成する（既にシーンがある章は除外）。 */
export function generateScenes(
  chapters: ChapterText[],
  existingChapterFiles: string[],
): SceneDraft[] {
  const existing = new Set(existingChapterFiles);
  return chapters
    .filter((c) => !existing.has(c.fileName))
    .map((c) => ({
      title: c.title || c.fileName,
      chapterFile: c.fileName,
      summary: summarizeChapter(c.content),
    }));
}

/**
 * 伏線候補を検出する: 疑問文（？で終わる文）と、繰り返し現れる漢字語。
 */
export function extractForeshadowingCandidates(
  chapters: ChapterText[],
): ForeshadowingCandidate[] {
  const candidates: ForeshadowingCandidate[] = [];
  const seenTitles = new Set<string>();

  // 疑問文
  for (const chapter of chapters) {
    if (candidates.length >= 8) break;
    for (const m of chapter.content.matchAll(/[^。！？\n「」]{3,60}？/g)) {
      const sentence = m[0].trim().replace(/^[「『"“\s]+/, "");
      const title = sentence.length > 40 ? `${sentence.slice(0, 40)}…` : sentence;
      if (!title || seenTitles.has(title)) continue;
      seenTitles.add(title);
      candidates.push({
        title,
        description: sentence,
        chapterFile: chapter.fileName,
        kind: "question",
        count: 1,
      });
      if (candidates.length >= 8) break;
    }
  }

  // 繰り返し現れる漢字語
  const counts = new Map<string, number>();
  const firstChapterOf = new Map<string, string>();
  for (const chapter of chapters) {
    for (const m of chapter.content.matchAll(/([一-龠]{2,6})/g)) {
      const word = m[1];
      if (!word || KEYWORD_STOPWORDS.has(word)) continue;
      counts.set(word, (counts.get(word) ?? 0) + 1);
      if (!firstChapterOf.has(word)) firstChapterOf.set(word, chapter.fileName);
    }
  }
  const keywords = [...counts.entries()]
    .filter(([, count]) => count >= 3)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 8);
  for (const [word, count] of keywords) {
    if (seenTitles.has(word)) continue;
    seenTitles.add(word);
    candidates.push({
      title: word,
      description: `「${word}」が繰り返し登場します（${count}回）`,
      chapterFile: firstChapterOf.get(word) ?? "",
      kind: "keyword",
      count,
    });
  }

  return candidates;
}

export type PlotTemplateScene = { title: string; summary: string };

export type PlotTemplate = {
  id: string;
  name: string;
  description: string;
  scenes: PlotTemplateScene[];
};

export const PLOT_TEMPLATES: PlotTemplate[] = [
  {
    id: "three-act",
    name: "三幕構成",
    description: "導入・対立・解決の3幕で物語を組み立てる基本形",
    scenes: [
      { title: "第一幕（導入）", summary: "主人公の日常と物語のフックを提示する" },
      { title: "第二幕（対立）", summary: "障害や敵対勢力との対立を深め、転機を作る" },
      { title: "第三幕（解決）", summary: "対立を解決し、変化した主人公の姿で締める" },
    ],
  },
  {
    id: "kishotenketsu",
    name: "起承転結",
    description: "日本の物語構成の基本形（起・承・転・結）",
    scenes: [
      { title: "起", summary: "出来事の発端と主人公の置かれた状況" },
      { title: "承", summary: "発端を受けて展開する出来事" },
      { title: "転", summary: "意外な転換点。状況が反転させる事件" },
      { title: "結", summary: "転換を受けた結末と余韻" },
    ],
  },
  {
    id: "heros-journey",
    name: "英雄の旅",
    description: "主人公が日常から旅立ち、試練を経て帰還する型",
    scenes: [
      { title: "日常世界", summary: "主人公の日常と不満・欠落" },
      { title: "冒険への誘い", summary: "日常を変える事件や呼びかけ" },
      { title: "試練", summary: "困難や仲間との出会いを経る過程" },
      { title: "最大の試練", summary: "物語のクライマックスとなる対決" },
      { title: "帰還", summary: "成長して日常へ戻る。新しい日常の提示" },
    ],
  },
];

/** テンプレートIDからシーン下書き一覧を取り出す（未知のIDは空）。 */
export function templateScenes(templateId: string): PlotTemplateScene[] {
  const template = PLOT_TEMPLATES.find((t) => t.id === templateId);
  if (!template) return [];
  return template.scenes.map((s) => ({ ...s }));
}