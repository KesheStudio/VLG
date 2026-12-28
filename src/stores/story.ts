import { defineStore } from "pinia";
import { ref } from "vue";
import type {
  StoryCharacter,
  StoryInit,
  StoryMain,
  StoryOption,
  StoryPosition,
  StoryProgress,
  StoryUnit,
} from "@/types/story";
import {
  StoryScheduler,
  type StoryFinishReason,
  type StoryPresenter,
} from "@/story/runtime";
import { StoryAssets } from "@/story/assets";
import { StoryBgm } from "@/story/audio";
import type { StoryResources } from "@/story/resources";
import {
  backgroundEffect,
  characterExitDuration,
  depthBlurOf,
  transitionEffect,
} from "@/story/effects";
import { AudioPlayer } from "@/utils/audioPlayer";
import { useDialogueStore } from "@/stores/dialogue";
import { useSettingsStore } from "@/stores/settings";

export interface StorySlot {
  slot: number;
  /** 解密后的 Blob URL 列表 */
  frames: string[];
  /** 对应的资源路径，用于匹配角色数据块 */
  paths: string[];
  url: string;
  /** 上一张立绘，用于切换时交叉淡出 */
  previousUrl?: string;
  position: [number, number, number, number, number];
  depth: number;
  visible: boolean;
  /** 是否为当前说话者 */
  active: boolean;
  fps: number;
}

export interface StoryOverlay {
  url: string;
  urls: string[];
  fps: number;
}

export interface StoryBackground {
  path: string;
  url: string;
  effect: string;
  token: number;
}

export interface StoryTransition {
  effect: string;
  blur: boolean;
  duration: number;
  token: number;
}

export interface StoryVideoState {
  url: string;
  skippable: boolean;
}

const defaultPosition: [number, number, number, number, number] = [50, 50, 0, 0, 0];

function normalizePosition(raw?: number[]): [number, number, number, number, number] {
  const result: [number, number, number, number, number] = [...defaultPosition];
  if (Array.isArray(raw)) {
    for (let index = 0; index < result.length; index += 1) {
      const value = raw[index];
      if (typeof value === "number" && Number.isFinite(value)) result[index] = value;
    }
  }
  return result;
}

function isPath(value: unknown): value is string {
  return typeof value === "string" && value.trim() !== "";
}

/** 对话单元的角色表情按 1 基下标取 `imageList`，越界时回落到首张 */
function expressionIndex(expression: number | undefined, total: number): number {
  if (total <= 0) return 0;
  const raw = typeof expression === "number" && Number.isFinite(expression) ? expression : 1;
  return Math.min(total - 1, Math.max(0, Math.round(raw) - 1));
}

export const useStoryStore = defineStore("story", () => {
  const settingsStore = useSettingsStore();
  const dialogueStore = useDialogueStore();

  const assets = new StoryAssets();
  const bgm = new StoryBgm(() => {
    const music = settingsStore.settings.audio.music;
    return {
      isPlay: Boolean(music.isPlay),
      isFadePlay: Boolean(music.isFadePlay),
      fadeTime: music.fadeTime,
      volume: music.volume,
    };
  });

  const running = ref(false);
  const finished = ref(false);
  const error = ref("");
  const notice = ref("");
  const title = ref("");
  /** 进入章节前的资源预加载状态 */
  const loading = ref(false);
  /** 首帧是否已经就绪，用于进场淡入 */
  const entered = ref(false);
  /** 本次进入章节的剧本是否已经装载（去设置页再回来时用于续播） */
  const sessionActive = ref(false);
  /** 临时离开章节（例如进入设置页）时的暂停标记 */
  const paused = ref(false);
  /** 本章实际装载所用语言；必须随 store 保存，重挂载后才能判断是否需要换语言重载 */
  const sessionLanguage = ref("");
  /** 换语言重载时的静默快进状态 */
  const fastForwarding = ref(false);
  /** 当前演出位置（单元下标栈），换语言重载后据此回到同一单元 */
  const sessionPosition = ref<StoryPosition>([]);

  const background = ref<StoryBackground>({ path: "", url: "", effect: "fade", token: 0 });
  const slots = ref<StorySlot[]>([]);
  const pip = ref<StoryOverlay | null>(null);
  const mask = ref<StoryOverlay | null>(null);
  const depth = ref(0);
  const transition = ref<StoryTransition | null>(null);
  const choices = ref<StoryOption[] | null>(null);
  const video = ref<StoryVideoState | null>(null);

  const timers = new Map<string, ReturnType<typeof setInterval>>();
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  let advanceResolver: (() => void) | null = null;
  let choiceResolver: ((option: StoryOption | null) => void) | null = null;
  let videoResolver: (() => void) | null = null;
  /** 快进时经过的最后一句台词，用于停在选项等非对话单元时仍显示上文 */
  let fastDialogue: { name: string; lastName: string; text: string } | null = null;

  function delay(ms: number): Promise<void> {
    if (ms <= 0) return Promise.resolve();
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  /** 按「动画效果」设置缩放基准时长 */
  function scale(ms: number): number {
    if (!Number.isFinite(ms) || ms <= 0) return 0;
    const level = settingsStore.settings.display.animation;
    if (level === "off") return 0;
    if (level === "simple") return Math.round(ms * 0.5);
    return Math.round(ms);
  }

  function note(message: string): void {
    notice.value = message;
    if (noticeTimer !== undefined) clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => {
      notice.value = "";
      noticeTimer = undefined;
    }, 2400);
  }

  function stopFrames(key: string): void {
    const timer = timers.get(key);
    if (timer !== undefined) clearInterval(timer);
    timers.delete(key);
  }

  function startFrames(
    key: string,
    frames: string[],
    fps: number | undefined,
    apply: (url: string) => void,
  ): void {
    stopFrames(key);
    if (frames.length === 0) return;
    apply(frames[0]);
    if (frames.length === 1) return;

    const rate = Math.min(60, Math.max(1, Math.round(fps && fps > 0 ? fps : 12)));
    let index = 0;
    const timer = setInterval(() => {
      index = (index + 1) % frames.length;
      apply(frames[index]);
    }, Math.round(1000 / rate));
    timers.set(key, timer);
  }

  function stopAllFrames(): void {
    for (const key of [...timers.keys()]) stopFrames(key);
  }

  function releasePending(): void {
    const advance = advanceResolver;
    advanceResolver = null;
    advance?.();

    const choice = choiceResolver;
    choiceResolver = null;
    choice?.(null);

    const finishVideo = videoResolver;
    videoResolver = null;
    finishVideo?.();
  }

  /** 进入章节前一次性预加载图片、背景音乐与特效音 */
  async function preload(resources: StoryResources): Promise<void> {
    loading.value = true;
    try {
      // 只保留本章仍会用到的资源，跨章节共享的部分继续复用
      assets.retain(resources.media);
      await assets.urlList(resources.media);

      if (resources.bgm.length > 0) {
        AudioPlayer.bgm.queue.addMany(resources.bgm);
        await AudioPlayer.bgm.queue.loadAll().catch((loadError: unknown) => {
          console.warn("[Story] 背景音乐预加载失败", loadError);
        });
      }
      if (resources.sfx.length > 0) {
        AudioPlayer.sfx.queue.addMany(resources.sfx);
        await AudioPlayer.sfx.queue.loadAll().catch((loadError: unknown) => {
          console.warn("[Story] 特效音预加载失败", loadError);
        });
      }
    } finally {
      loading.value = false;
    }
  }

  async function begin(init: StoryInit | undefined): Promise<void> {
    running.value = true;
    finished.value = false;
    error.value = "";
    title.value = typeof init?.title === "string" ? init.title : "";
    dialogueStore.startStoryChapter(1);

    const backgroundInit = init?.background;
    if (isPath(backgroundInit?.image)) {
      await setBackground(backgroundInit.image, "fade");
    }
    if (isPath(backgroundInit?.audio)) {
      await setAudio(backgroundInit.audio, "fade", "fade");
    }
    if (isPath(init?.character)) {
      await placeCharacter(
        { images: [init.character], slot: 0, position: [50, 50, 0, 0, 0] },
        "show",
      );
    }

    // 首帧就绪后揭开进场幕布（快进模式下等到达目标单元再揭开）
    if (!fastForwarding.value) entered.value = true;
  }

  /** 静默快进开关：快进期间不等待动画、不追加台词、不弹选项 */
  async function setFastForward(active: boolean): Promise<void> {
    fastForwarding.value = active;
    if (!active) entered.value = true;
  }
  /** 记录当前演出位置，供换语言重载时定位 */
  function recordPosition(position: StoryPosition): void {
    sessionPosition.value = position.map((step) => ({ ...step }));
  }

  async function setBackground(target: string, startFunc?: string): Promise<void> {
    const spec = backgroundEffect(startFunc);
    let url: string;
    try {
      url = await assets.url(target);
    } catch (loadError) {
      console.error(`[Story] 背景加载失败: ${target}`, loadError);
      return;
    }
    background.value = {
      path: target,
      url,
      effect: spec.className,
      token: background.value.token + 1,
    };
    console.info(`[Story] 背景 -> ${target}（${startFunc ?? "fade"}）`);
    await delay(fastForwarding.value ? 0 : scale(spec.duration));
  }

  async function setAudio(
    target: string,
    startFunc?: string,
    endFunc?: string,
  ): Promise<void> {
    // 快进时不做淡入淡出，直接切到记录位置应有的曲目
    await bgm.switchTo(target, fastForwarding.value ? "play" : startFunc, endFunc);
  }

  async function playSfx(target: string): Promise<void> {
    if (fastForwarding.value) return;
    try {
      await AudioPlayer.sfx.play(target);
      console.info(`[Story] 特效音 -> ${target}`);
    } catch (sfxError) {
      console.error(`[Story] 特效音播放失败: ${target}`, sfxError);
    }
  }

  async function placeCharacter(
    input: {
      slot?: number;
      images: string[];
      position?: number[];
      depth?: number;
      fps?: number;
    },
    mode: "show" | "change",
  ): Promise<void> {
    const paths = input.images.filter(isPath);
    if (paths.length === 0) {
      console.warn("[Story] 角色立绘缺少 images，已跳过");
      return;
    }

    const urls = await assets.urlList(paths);
    if (urls.length === 0) return;

    const index =
      typeof input.slot === "number" && Number.isFinite(input.slot)
        ? Math.max(0, Math.floor(input.slot))
        : mode === "change"
          ? 0
          : slots.value.length;
    const existing = slots.value.find((item) => item.slot === index);
    const position = normalizePosition(input.position);
    const nextDepth =
      typeof input.depth === "number" && Number.isFinite(input.depth)
        ? input.depth
        : (existing?.depth ?? 0);

    if (existing) {
      if (!fastForwarding.value && existing.url !== urls[0]) {
        existing.previousUrl = existing.url;
      }
      existing.frames = urls;
      existing.paths = paths;
      existing.position = position;
      existing.depth = nextDepth;
      existing.visible = true;
      existing.active = true;
      existing.fps = input.fps ?? 0;
    } else {
      slots.value = [
        ...slots.value,
        {
          slot: index,
          frames: urls,
          paths,
          url: urls[0],
          position,
          depth: nextDepth,
          visible: true,
          active: true,
          fps: input.fps ?? 0,
        },
      ];
    }

    startFrames(`slot-${index}`, urls, input.fps, (url) => {
      const target = slots.value.find((item) => item.slot === index);
      if (target) target.url = url;
    });

    await delay(fastForwarding.value ? 0 : scale(mode === "show" ? 320 : 260));
  }

  async function presentCharacter(unit: StoryUnit, mode: "show" | "change"): Promise<void> {
    const images = Array.isArray(unit.images) ? unit.images : [];
    await placeCharacter(
      {
        slot: unit.slot,
        images,
        position: unit.position,
        depth: unit.depth,
        fps: unit.fps,
      },
      mode,
    );
  }

  async function hideCharacter(slot: number, exit?: number): Promise<void> {
    const target =
      slots.value.find((item) => item.slot === slot) ??
      (slots.value.length === 1 ? slots.value[0] : undefined);
    if (!target) return;

    target.visible = false;
    target.active = false;
    await delay(fastForwarding.value ? 0 : scale(characterExitDuration(exit)));

    stopFrames(`slot-${target.slot}`);
    slots.value = slots.value.filter((item) => item.slot !== target.slot);
  }

  async function applyExpression(
    character: StoryCharacter | undefined,
    expression: number | undefined,
  ): Promise<void> {
    if (!character || !Array.isArray(character.imageList) || character.imageList.length === 0) {
      for (const item of slots.value) item.active = false;
      return;
    }

    const target =
      slots.value.find((item) =>
        item.paths.some((path) => character.imageList.includes(path)),
      ) ?? slots.value[0];
    if (!target) return;

    const path = character.imageList[expressionIndex(expression, character.imageList.length)];
    try {
      const url = await assets.url(path);
      stopFrames(`slot-${target.slot}`);
      if (!fastForwarding.value && target.url !== url) {
        target.previousUrl = target.url;
      }
      target.frames = [url];
      target.paths = [path];
      target.url = url;
      target.visible = true;
    } catch (loadError) {
      console.error(`[Story] 角色表情加载失败: ${path}`, loadError);
    }

    for (const item of slots.value) item.active = item.slot === target.slot;
  }

  async function presentDialogue(unit: StoryUnit): Promise<void> {
    const character = unit.character;
    // 快进阶段不显示也不追加台词，只记住经过的最后一句，到达目标单元后再恢复正常
    if (fastForwarding.value) {
      fastDialogue = {
        name: character?.name ?? "",
        lastName: character?.lastName ?? "",
        text: typeof unit.text === "string" ? unit.text : "",
      };
      return;
    }

    fastDialogue = null;
    await applyExpression(character, unit.expression);

    dialogueStore.appendStoryLine({
      name: character?.name ?? "",
      lastName: character?.lastName ?? "",
      text: typeof unit.text === "string" ? unit.text : "",
    });

    await new Promise<void>((resolve) => {
      advanceResolver = resolve;
    });
  }

  function handleAdvance(): boolean {
    if (!advanceResolver) return false;
    const resolve = advanceResolver;
    advanceResolver = null;
    resolve();
    return true;
  }

  function askChoice(options: StoryOption[]): Promise<StoryOption | null> {
    // 快进阶段由调度器按记录的分支自行选择，不弹面板
    if (fastForwarding.value) return Promise.resolve(null);

    // 记录位置正好是选项时，台词框里还没有本轮的句子，补上快进经过的最后一句
    if (fastDialogue && dialogueStore.lineIndex < 0) {
      dialogueStore.appendStoryLine(fastDialogue);
    }
    fastDialogue = null;

    choices.value = options.map((option) => ({
      text: typeof option.text === "string" ? option.text : "",
      branchID: option.branchID,
      unlockItem: option.unlockItem,
      isEnd: option.isEnd,
    }));
    return new Promise<StoryOption | null>((resolve) => {
      choiceResolver = resolve;
    });
  }

  function selectOption(option: StoryOption): void {
    const resolve = choiceResolver;
    if (!resolve) return;
    choiceResolver = null;
    choices.value = null;
    resolve(option);
  }

  async function playTransition(effect?: string, blur?: boolean): Promise<void> {
    if (fastForwarding.value) return;

    const spec = transitionEffect(effect);
    const duration = scale(spec.duration);
    transition.value = {
      effect: spec.className,
      blur: Boolean(blur),
      duration,
      token: (transition.value?.token ?? 0) + 1,
    };
    await delay(duration);
    transition.value = null;
  }

  async function showPip(images: string[], fps?: number): Promise<void> {
    if (images.length === 0) {
      stopFrames("pip");
      pip.value = null;
      return;
    }
    const urls = await assets.urlList(images);
    if (urls.length === 0) return;
    pip.value = { url: urls[0], urls, fps: fps ?? 0 };
    startFrames("pip", urls, fps, (url) => {
      if (pip.value) pip.value.url = url;
    });
    await delay(fastForwarding.value ? 0 : scale(240));
  }

  async function showMask(images: string[], fps?: number): Promise<void> {
    if (images.length === 0) {
      stopFrames("mask");
      mask.value = null;
      return;
    }
    const urls = await assets.urlList(images);
    if (urls.length === 0) return;
    mask.value = { url: urls[0], urls, fps: fps ?? 0 };
    startFrames("mask", urls, fps, (url) => {
      if (mask.value) mask.value.url = url;
    });
    await delay(fastForwarding.value ? 0 : scale(240));
  }

  async function setDepth(effect?: string): Promise<void> {
    depth.value = depthBlurOf(effect);
  }

  async function playVideo(target: string, skippable?: boolean): Promise<void> {
    // 视频无法快进，换语言恢复时直接跳过
    if (fastForwarding.value) return;

    let url: string;
    try {
      url = await assets.url(target);
    } catch (loadError) {
      console.error(`[Story] 视频加载失败: ${target}`, loadError);
      return;
    }
    video.value = { url, skippable: Boolean(skippable) };
    await new Promise<void>((resolve) => {
      videoResolver = resolve;
    });
    video.value = null;
  }

  function endVideo(): void {
    const resolve = videoResolver;
    videoResolver = null;
    resolve?.();
  }

  function finish(reason: StoryFinishReason, detail?: unknown): void {
    running.value = false;
    entered.value = true;
    if (reason === "end") {
      finished.value = true;
    } else {
      error.value =
        detail instanceof Error ? detail.message : String(detail ?? "剧情演出中断");
    }
    releasePending();
  }

  /** 离开章节：停止背景音乐、语音与特效音，并清空演出状态（资源缓存按需保留） */
  async function reset(): Promise<void> {
    stopAllFrames();
    releasePending();

    if (noticeTimer !== undefined) {
      clearTimeout(noticeTimer);
      noticeTimer = undefined;
    }

    running.value = false;
    finished.value = false;
    error.value = "";
    notice.value = "";
    title.value = "";
    loading.value = false;
    entered.value = false;
    background.value = { path: "", url: "", effect: "fade", token: 0 };
    slots.value = [];
    pip.value = null;
    mask.value = null;
    depth.value = 0;
    transition.value = null;
    choices.value = null;
    video.value = null;
    fastForwarding.value = false;
    fastDialogue = null;
    sessionPosition.value = [];
    dialogueStore.endStory();

    await Promise.all([
      bgm.stopNow(),
      AudioPlayer.dialogue.stop().catch(() => {}),
      AudioPlayer.sfx.stopAll().catch(() => {}),
    ]);
  }

  const presenter: StoryPresenter = {
    begin,
    background: setBackground,
    audio: setAudio,
    sfx: playSfx,
    dialogue: presentDialogue,
    character: presentCharacter,
    hideCharacter,
    transition: playTransition,
    pip: showPip,
    mask: showMask,
    depth: setDepth,
    choice: askChoice,
    video: playVideo,
    note,
    finish,
    setFastForward,
    onPosition: recordPosition,
  };

  /** 调度器跟随 store 存活，离开页面再回来不会从头重播 */
  const scheduler = new StoryScheduler(presenter);

  async function start(
    main: StoryMain,
    progress?: StoryProgress,
    seek?: StoryPosition,
  ): Promise<void> {
    if (sessionActive.value) {
      await resume();
      return;
    }
    sessionActive.value = true;
    paused.value = false;
    await scheduler.play(main, progress, seek);
  }

  /** 临时离开章节（如进入设置页）：暂停音频，保留全部进度 */
  async function pause(): Promise<void> {
    if (!sessionActive.value || paused.value) return;
    paused.value = true;
    await Promise.all([
      bgm.suspend(),
      AudioPlayer.dialogue.stop().catch(() => {}),
      AudioPlayer.sfx.stopAll().catch(() => {}),
    ]);
  }

  /** 从临时页面回到章节：恢复原来的 BGM，演出状态原样保留 */
  async function resume(): Promise<void> {
    if (!paused.value) return;
    paused.value = false;
    await bgm.restore();
  }

  /** 真正离开章节：停止调度并清空演出状态 */
  async function leave(): Promise<void> {
    sessionActive.value = false;
    paused.value = false;
    sessionLanguage.value = "";
    scheduler.stop();
    await reset();
  }

  return {
    running,
    finished,
    error,
    notice,
    title,
    loading,
    entered,
    sessionActive,
    paused,
    sessionLanguage,
    fastForwarding,
    sessionPosition,
    background,
    slots,
    pip,
    mask,
    depth,
    transition,
    choices,
    video,
    preload,
    start,
    pause,
    resume,
    leave,
    begin,
    setBackground,
    setAudio,
    playSfx,
    presentCharacter,
    hideCharacter,
    presentDialogue,
    handleAdvance,
    askChoice,
    selectOption,
    playTransition,
    showPip,
    showMask,
    setDepth,
    playVideo,
    endVideo,
    note,
    finish,
    reset,
  };
});
