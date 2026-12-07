// アイデアボード（Phase 3）のカテゴリ・フィルタ・ランダムプロンプト生成。

import type { IdeaCard } from "./tauri";

/** アイデアのカテゴリ（PLAN.md §5.3）。 */
export const IDEA_CATEGORIES = ["キャラ", "プロット", "設定", "セリフ", "世界観"] as const;

export type IdeaCategory = (typeof IDEA_CATEGORIES)[number];

/** アイデアの状態。 */
export const IDEA_STATUSES = [
  { value: "new", label: "未処理" },
  { value: "writing", label: "執筆中" },
  { value: "promoted", label: "昇格済み" },
] as const;

export type IdeaFilter = {
  category: string; // "all" = すべて
  tag: string;
  query: string;
};

/** カテゴリ・タグ・キーワードでアイデアを絞り込む。 */
export function filterIdeas(ideas: IdeaCard[], filter: IdeaFilter): IdeaCard[] {
  const tag = filter.tag.trim();
  const query = filter.query.trim().toLowerCase();
  return ideas.filter((idea) => {
    if (filter.category !== "all" && idea.category !== filter.category) return false;
    if (tag && !idea.tags.includes(tag)) return false;
    if (query && !idea.content.toLowerCase().includes(query)) return false;
    return true;
  });
}

const PROMPT_PLACES = [
  "海底の図書館", "空を飛ぶ列車", "地下の市場", "誰もいない駅",
  "森の奥の診療所", "月面の観測所", "水没した遊園地", "砂漠のオアシス",
] as const;

const PROMPT_OBJECTS = [
  "喋る鍵", "消えない影", "逆回転する時計", "透明な手紙",
  "重力に逆らう石", "昨日の天気予報", "名前のない本", "歌う植物",
] as const;

const PROMPT_CHARACTERS = [
  "探偵", "魔女", "ロボット", "宇宙飛行士", "図書館員",
  "流れ星ハンター", "水中写真家", "古書修復士",
] as const;

const PROMPT_EVENTS = [
  "世界から色が消えたら", "誰も嘘をつけなくなったら",
  "昨日が今日もう一度繰り返されたら", "名前が誰のものか分からなくなったら",
  "雨が音を立てずに降り始めたら", "星が一つ消えたら",
] as const;

const PROMPT_TEMPLATES = [
  "もし{P}で{O}が見つかったら、物語はどう動き出すか？",
  "「{C}」が{P}に現れたら、何が起きる？",
  "もし{O}が喋り始めたら、{C}はどう反応するか？",
  "もし{E}、人々の暮らしはどう変わるか？",
  "{P}を舞台に、{C}が{O}を追う物語を書くとしたら？",
  "もし{E}、{C}は最初に何をするか？",
] as const;

/**
 * ランダムプロンプトを生成する（「もし〜なら？」形式）。
 * rng を注入できるのでテストでは決定的に検証できる。
 */
export function generateRandomPrompt(rng: () => number = Math.random): string {
  const pick = <T,>(items: readonly T[]): T => items[Math.floor(rng() * items.length) % items.length];
  const template = pick(PROMPT_TEMPLATES);
  return template
    .replace("{P}", pick(PROMPT_PLACES))
    .replace("{O}", pick(PROMPT_OBJECTS))
    .replace("{C}", pick(PROMPT_CHARACTERS))
    .replace("{E}", pick(PROMPT_EVENTS));
}