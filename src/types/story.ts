/**
 * RJS 剧本在运行时的数据结构。
 * 所有字段名与 `Story System Design Document v1.1.0` 第 5、6 章保持一致，
 * 文档中标记为 `*` 的设计字段在此处一并落地。
 */

/** 角色数据块，对应 `res-dev/text/<language>/level/character/*.rjs` 中 export 的对象 */
export interface StoryCharacter {
  name: string;
  lastName: string;
  imageList: string[];
}

/** 章节初始化数据，对应 `main.init` */
export interface StoryInit {
  background?: {
    image?: string;
    audio?: string;
  };
  title?: string;
  /** 初始立绘路径（注意与对话单元的 character 对象形态不同） */
  character?: string;
}

/** 分支选项 */
export interface StoryOption {
  text: string;
  branchID?: number;
  unlockItem?: string;
  isEnd?: boolean;
}

/** 单元事件。`types` 决定其余字段的含义 */
export interface StoryUnit {
  types: string;
  /** 进入主体前依次执行的子单元 */
  per?: StoryUnit[];
  /** 主体结束后依次执行的子单元 */
  suffix?: StoryUnit[];
  target?: string;
  startFunc?: string;
  endFunc?: string;
  character?: StoryCharacter;
  expression?: number;
  text?: string;
  images?: string[];
  loop?: boolean;
  /** [X, Y, Z, R, HR] */
  position?: number[];
  depth?: number;
  fps?: number;
  slot?: number;
  exit?: number;
  effect?: string;
  blur?: boolean;
  skippable?: boolean;
  options?: StoryOption[];
  jumpID?: number;
  [extra: string]: unknown;
}

/** 支线数据块，挂载在 `main.branchQueue` */
export interface StoryBranch {
  id: number;
  title?: string;
  /**
   * 支线播放完后，在当前单元列表中继续执行的下标。
   * 省略时默认回到触发支线的单元的下一个单元。
   */
  jumpBack?: number;
  storyline: StoryUnit[];
}

/** 条件支线，挂载在 `main.ConditionalSideQuest` */
export interface StoryConditionalSideQuest {
  id: number;
  title?: string;
  /** 需要的已解锁支线 ID；省略时无条件进入（存档系统接入前的占位语义） */
  requireUnlocked?: number;
  storyline: StoryUnit[];
}

/** 入口 RJS 的 `main` 对象 */
export interface StoryMain {
  init?: StoryInit;
  MainStoryline: StoryUnit[];
  branchQueue?: StoryBranch[];
  ConditionalSideQuest?: StoryConditionalSideQuest[];
}

/** 与条件支线匹配的存档进度 */
export interface StoryProgress {
  unlockedSideStory: number[];
}

/** 演出位置的一层：所在单元列表（主线 / per / suffix / 支线）与下标 */
export interface StoryPositionStep {
  list: "main" | "per" | "suffix" | "branch";
  index: number;
  /** list 为 branch 时对应的支线 ID */
  branchID?: number;
}

/** 当前演出位置：从外层到内层的单元下标栈，用于换语言重载后回到同一单元 */
export type StoryPosition = StoryPositionStep[];
