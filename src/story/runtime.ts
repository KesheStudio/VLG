import type {
  StoryBranch,
  StoryConditionalSideQuest,
  StoryMain,
  StoryOption,
  StoryPosition,
  StoryPositionStep,
  StoryProgress,
  StoryUnit,
} from "@/types/story";

/** 嵌套深度上限：`per` / `suffix` / 支线都算一层 */
export const maxNestingDepth = 16;

export type StoryFinishReason = "end" | "error";

type SequenceKind = StoryPositionStep["list"];

/**
 * 演出呈现方。调度器只负责「按什么顺序执行哪些单元」，
 * 具体把背景、音乐、立绘、对话画到屏幕上由呈现方（story store）完成。
 */
export interface StoryPresenter {
  begin(init: StoryMain["init"]): Promise<void>;
  background(target: string, startFunc?: string, endFunc?: string): Promise<void>;
  audio(target: string, startFunc?: string, endFunc?: string): Promise<void>;
  sfx(target: string): Promise<void>;
  dialogue(unit: StoryUnit): Promise<void>;
  character(unit: StoryUnit, mode: "show" | "change"): Promise<void>;
  hideCharacter(slot: number, exit?: number): Promise<void>;
  transition(effect?: string, blur?: boolean): Promise<void>;
  pip(images: string[], fps?: number): Promise<void>;
  mask(images: string[], fps?: number): Promise<void>;
  depth(effect?: string): Promise<void>;
  choice(options: StoryOption[]): Promise<StoryOption | null>;
  video(target: string, skippable?: boolean): Promise<void>;
  note(message: string): void;
  finish(reason: StoryFinishReason, detail?: unknown): Promise<void> | void;
  /** 静默快进开关：换语言重载时先快进到记录的位置 */
  setFastForward?(active: boolean): void | Promise<void>;
  /** 上报当前执行到的单元位置 */
  onPosition?(position: StoryPosition): void;
}

type Outcome =
  | { kind: "next" }
  | { kind: "jump"; branchID: number }
  | { kind: "end" };

const nextOutcome: Outcome = { kind: "next" };
const endOutcome: Outcome = { kind: "end" };

function sameStep(a: StoryPositionStep, b: StoryPositionStep): boolean {
  return (
    a.list === b.list &&
    a.index === b.index &&
    (a.branchID ?? 0) === (b.branchID ?? 0)
  );
}

function isSamePath(path: StoryPosition, target: StoryPosition): boolean {
  return path.length === target.length && path.every((step, i) => sameStep(step, target[i]));
}

/** 同一单元内的子序列执行顺序：per → 主体 → suffix → branch */
function sequenceRank(list: StoryPositionStep["list"]): number {
  if (list === "per") return 0;
  if (list === "suffix") return 1;
  if (list === "branch") return 2;
  return 3;
}

/**
 * 当前路径是否仍在「通往记录位置」的路上。
 * 按深度优先顺序逐层比较：同层下标更小或同单元内更早的子序列都算在路上。
 */
function isOnTrack(path: StoryPosition, target: StoryPosition): boolean {
  const depth = Math.min(path.length, target.length);
  for (let i = 0; i < depth; i += 1) {
    const current = path[i];
    const wanted = target[i];
    if (
      current.list === wanted.list &&
      (current.branchID ?? 0) === (wanted.branchID ?? 0)
    ) {
      if (current.index === wanted.index) continue;
      // 同一序列里还没走到目标单元
      return current.index < wanted.index;
    }
    // 同一个单元里更早的子序列（如目标在 suffix，当前还在 per）
    return sequenceRank(current.list) < sequenceRank(wanted.list);
  }
  return true;
}

/**
 * 演出调度器。
 *
 * 执行顺序（设计文档 7.1）：
 *   per 子单元 → 单元主体 → suffix 子单元 → Next
 *
 * Next 去向（设计文档 7.2）：
 *   单元显式跳转（branch / jump） > END 判定（条件支线） > 顺序执行下一个单元 > 章节结束
 *
 * 选区：`play` 可传入记录的位置，先静默快进到该单元，再恢复正常播放（用于换语言重载）。
 */
export class StoryScheduler {
  private stopped = false;
  private main: StoryMain = { MainStoryline: [] };
  private stack: StoryPositionStep[] = [];
  private seekTarget: StoryPosition | null = null;
  private seeking = false;

  public constructor(private readonly presenter: StoryPresenter) {}

  public stop(): void {
    this.stopped = true;
  }

  public async play(
    main: StoryMain,
    progress: StoryProgress = { unlockedSideStory: [] },
    seek?: StoryPosition,
  ): Promise<void> {
    this.stopped = false;
    this.main = main;
    this.stack = [];
    this.seekTarget = seek && seek.length > 0 ? seek.map((step) => ({ ...step })) : null;
    this.seeking = Boolean(this.seekTarget);

    try {
      if (this.seeking) await this.presenter.setFastForward?.(true);
      await this.presenter.begin(main?.init);
      await this.runSequence(main?.MainStoryline, 0, "main");
      if (this.stopped) return;

      if (this.seeking) {
        console.warn("[Story] 未找到记录的演出位置，按整章结束处理");
        this.seeking = false;
        this.seekTarget = null;
        await this.presenter.setFastForward?.(false);
      }

      // 主线结束（或命中 END）：按存档进度匹配条件支线
      const sideQuest = this.matchConditionalSideQuest(progress);
      if (sideQuest) {
        await this.runSequence(sideQuest.storyline, 0, "main");
        if (this.stopped) return;
      }

      await this.presenter.finish("end");
    } catch (error) {
      if (this.stopped) return;
      console.error("[Story] 演出中断:", error);
      await this.presenter.finish("error", error);
    }
  }

  private matchConditionalSideQuest(
    progress: StoryProgress,
  ): StoryConditionalSideQuest | undefined {
    const quests = this.main?.ConditionalSideQuest;
    if (!Array.isArray(quests)) return undefined;
    return quests.find((quest) => {
      if (!quest || !Array.isArray(quest.storyline)) return false;
      if (quest.requireUnlocked === undefined) return true;
      return progress.unlockedSideStory.includes(quest.requireUnlocked);
    });
  }

  private async runSequence(
    units: StoryUnit[] | undefined,
    depth: number,
    kind: SequenceKind,
    branchID?: number,
  ): Promise<Outcome> {
    if (!Array.isArray(units) || units.length === 0) return nextOutcome;

    let index = 0;
    while (index < units.length) {
      if (this.stopped) return nextOutcome;

      const step: StoryPositionStep = { list: kind, index };
      if (branchID !== undefined) step.branchID = branchID;
      this.stack.push(step);
      const path = this.stack.slice();
      this.presenter.onPosition?.(path);
      await this.updateSeek(path);

      const outcome = await this.runUnit(units[index], depth);
      this.stack.pop();

      if (outcome.kind === "end") return endOutcome;

      if (outcome.kind === "jump") {
        const branch = this.findBranch(outcome.branchID);
        const branchOutcome = await this.runBranch(branch, depth);
        if (branchOutcome.kind === "end") return endOutcome;

        if (typeof branch.jumpBack === "number" && Number.isFinite(branch.jumpBack)) {
          index = Math.min(units.length, Math.max(0, Math.floor(branch.jumpBack)));
          continue;
        }
      }

      index += 1;
    }

    return nextOutcome;
  }

  private async updateSeek(path: StoryPosition): Promise<void> {
    const target = this.seekTarget;
    if (!target) return;

    if (isSamePath(path, target)) {
      this.seekTarget = null;
      this.seeking = false;
      await this.presenter.setFastForward?.(false);
      return;
    }

    if (!isOnTrack(path, target)) {
      // 记录的路径与当前剧本不一致：不再静默，按正常演出继续
      this.seekTarget = null;
      this.seeking = false;
      await this.presenter.setFastForward?.(false);
    }
  }

  private async runUnit(unit: StoryUnit, depth: number): Promise<Outcome> {
    if (!unit || typeof unit !== "object") {
      throw new Error("剧情单元必须是对象");
    }
    if (depth > maxNestingDepth) {
      throw new Error(`剧情嵌套超过 ${maxNestingDepth} 层，请检查 per/suffix 是否循环嵌套`);
    }
    if (typeof unit.types !== "string" || unit.types.trim() === "") {
      throw new Error("剧情单元缺少 types 字段");
    }

    const pre = await this.runSequence(unit.per, depth + 1, "per");
    if (pre.kind === "end") return endOutcome;

    const body = await this.runBody(unit);
    if (body.kind === "end") return endOutcome;

    const post = await this.runSequence(unit.suffix, depth + 1, "suffix");
    if (post.kind === "end") return endOutcome;

    return body;
  }

  private seekBranchID(): number | undefined {
    const next = this.seekTarget?.[this.stack.length];
    return next && next.list === "branch" ? next.branchID : undefined;
  }

  private async runBody(unit: StoryUnit): Promise<Outcome> {
    switch (unit.types) {
      case "dialogue": {
        await this.presenter.dialogue(unit);
        return nextOutcome;
      }
      case "upBackground": {
        await this.presenter.background(
          this.requireTarget(unit),
          unit.startFunc,
          unit.endFunc,
        );
        return nextOutcome;
      }
      case "upAudio": {
        await this.presenter.audio(
          this.requireTarget(unit),
          unit.startFunc,
          unit.endFunc,
        );
        return nextOutcome;
      }
      case "sfx": {
        await this.presenter.sfx(this.requireTarget(unit));
        return nextOutcome;
      }
      case "showCharacter": {
        await this.presenter.character(unit, "show");
        return nextOutcome;
      }
      case "changeCharacter": {
        await this.presenter.character(unit, "change");
        return nextOutcome;
      }
      case "hideCharacter": {
        await this.presenter.hideCharacter(
          typeof unit.slot === "number" ? unit.slot : 0,
          unit.exit,
        );
        return nextOutcome;
      }
      case "transition": {
        await this.presenter.transition(unit.effect, unit.blur);
        return nextOutcome;
      }
      case "pip": {
        await this.presenter.pip(this.optionalImages(unit), unit.fps);
        return nextOutcome;
      }
      case "mask": {
        await this.presenter.mask(this.optionalImages(unit), unit.fps);
        return nextOutcome;
      }
      case "depthDialogue": {
        await this.presenter.depth(unit.effect);
        return nextOutcome;
      }
      case "video": {
        await this.presenter.video(this.requireTarget(unit), unit.skippable);
        return nextOutcome;
      }
      case "branch": {
        const options = Array.isArray(unit.options) ? unit.options : [];
        if (options.length === 0) throw new Error("branch 单元缺少 options");

        if (this.seeking) {
          // 快进阶段不弹选项，按记录下来的分支直接走
          const wanted = this.seekBranchID();
          const picked =
            options.find((option) => option.branchID === wanted) ??
            options.find((option) => !option.isEnd);
          if (!picked) return nextOutcome;
          if (picked.isEnd) return endOutcome;
          if (typeof picked.branchID === "number") {
            return { kind: "jump", branchID: picked.branchID };
          }
          return nextOutcome;
        }

        const option = await this.presenter.choice(options);
        if (!option) return nextOutcome;
        if (option.isEnd) return endOutcome;
        if (typeof option.branchID === "number") {
          return { kind: "jump", branchID: option.branchID };
        }
        return nextOutcome;
      }
      case "jump": {
        if (this.seeking) {
          const wanted = this.seekBranchID();
          if (typeof wanted === "number") {
            return { kind: "jump", branchID: wanted };
          }
        }
        if (typeof unit.jumpID !== "number" || !Number.isFinite(unit.jumpID)) {
          throw new Error("jump 单元缺少 jumpID");
        }
        return { kind: "jump", branchID: unit.jumpID };
      }
      default:
        throw new Error(`未知的剧情单元类型 '${unit.types}'`);
    }
  }

  private async runBranch(branch: StoryBranch, depth: number): Promise<Outcome> {
    if (depth + 1 > maxNestingDepth) {
      throw new Error(`支线嵌套超过 ${maxNestingDepth} 层`);
    }
    return this.runSequence(branch.storyline, depth + 1, "branch", branch.id);
  }

  private findBranch(branchID: number): StoryBranch {
    const branches = this.main?.branchQueue;
    const branch = Array.isArray(branches)
      ? branches.find((item) => item && item.id === branchID)
      : undefined;
    if (!branch) throw new Error(`找不到 ID 为 ${branchID} 的支线（main.branchQueue）`);
    return branch;
  }

  private requireTarget(unit: StoryUnit): string {
    const target = unit.target;
    if (typeof target !== "string" || target.trim() === "") {
      throw new Error(`${unit.types} 单元缺少 target`);
    }
    return target;
  }

  /** pip / mask 允许传空数组，用于清除当前叠加层 */
  private optionalImages(unit: StoryUnit): string[] {
    if (!Array.isArray(unit.images)) {
      throw new Error(`${unit.types} 单元缺少 images`);
    }
    return unit.images.filter((item) => typeof item === "string" && item.trim() !== "");
  }
}
