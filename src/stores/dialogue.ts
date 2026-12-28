import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { AudioPlayer } from "@/utils/audioPlayer";
import { useSettingsStore } from "@/stores/settings";

export interface DialogueLine {
  name: string;
  lastName: string;
  text: string;
  /** 语音资源路径，留空表示该对话没有语音 */
  voice?: string;
}

export interface DialogueChapter {
  id: number;
  lines: DialogueLine[];
}

/** 剧本中的分支选项位置，用于「返回上一个选项 / 下一个选项」定位 */
export interface DialogueChoicePoint {
  chapterId: number;
  lineIndex: number;
}

export interface DialogueLogEntry {
  name: string;
  lastName: string;
  text: string;
}

/**
 * 剧情运行时接管推进的接口。
 * 返回 true 表示本次推进已由剧情调度器消费，对话 store 不再做章节内循环。
 */
let storyAdvanceHandler: (() => boolean) | undefined;

export function setStoryAdvanceHandler(handler?: () => boolean): void {
  storyAdvanceHandler = handler;
}

/**
 * 演示剧本。接入 RJS 剧情运行时后，由运行时写入章节与选项数据。
 */
const demoChapters: DialogueChapter[] = [
  {
    id: 1,
    lines: [
      {
        name: "Name",
        lastName: "Last",
        text: "欢迎来到 Visual Literature Gateway。",
        voice: "audio/level1.ogg",
      },
      {
        name: "Name",
        lastName: "Last",
        text: "在这里，设置会实时应用到对话显示。",
      },
    ],
  },
];

const choicePoints: DialogueChoicePoint[] = [];

export const useDialogueStore = defineStore("dialogue", () => {
  const settings = useSettingsStore();

  const chapters = ref<DialogueChapter[]>(demoChapters);
  const chapterIndex = ref(0);
  const lineIndex = ref(0);
  /** 当前章节已经浏览到的最大对话下标，用于对话记录 */
  const maxVisitedLine = ref(0);
  const skipping = ref(false);
  const hidden = ref(false);
  /** 是否由剧情运行时驱动；开启后推进交给调度器，不再循环章节 */
  const storyMode = ref(false);

  const chapter = computed(() => chapters.value[chapterIndex.value]);
  const lines = computed(() => chapter.value?.lines ?? []);
  const currentLine = computed<DialogueLine | undefined>(
    () => lines.value[lineIndex.value],
  );
  const positionKey = computed(
    () => `${chapterIndex.value}:${lineIndex.value}`,
  );

  const autoReading = computed(() => settings.settings.text.isAuto);
  const hasVoice = computed(() => Boolean(currentLine.value?.voice));

  const canStepBack = computed(
    () => chapterIndex.value > 0 || lineIndex.value > 0,
  );
  const canRewind = computed(() => lineIndex.value > 0);
  const canPrevChapter = computed(() => chapterIndex.value > 0);
  const canNextChapter = computed(
    () => chapterIndex.value < chapters.value.length - 1,
  );
  const canPrevOption = computed(() =>
    choicePoints.some(
      (point) =>
        point.chapterId === chapter.value?.id &&
        point.lineIndex < lineIndex.value,
    ),
  );
  const canNextOption = computed(() =>
    choicePoints.some(
      (point) =>
        point.chapterId === chapter.value?.id &&
        point.lineIndex > lineIndex.value,
    ),
  );

  const log = computed<DialogueLogEntry[]>(() =>
    lines.value.slice(0, maxVisitedLine.value + 1).map((line) => ({
      name: line.name,
      lastName: line.lastName,
      text: line.text,
    })),
  );

  function setLineIndex(index: number): void {
    const count = lines.value.length;
    if (count === 0) return;
    const next = Math.min(count - 1, Math.max(0, index));
    lineIndex.value = next;
    maxVisitedLine.value = Math.max(maxVisitedLine.value, next);
  }

  /** 推进到下一条对话，遍历到章节末尾时回到章节开头 */
  function advance(): boolean {
    if (storyMode.value) {
      storyAdvanceHandler?.();
      return true;
    }
    const count = lines.value.length;
    if (count === 0) return false;
    setLineIndex((lineIndex.value + 1) % count);
    return true;
  }

  /** 剧情运行时开启新章节，清空演示对话 */
  function startStoryChapter(id: number): void {
    storyMode.value = true;
    chapters.value = [{ id, lines: [] }];
    chapterIndex.value = 0;
    // -1 表示还没有任何台词，首句追加后位置键才会变化，对话框能立刻刷新
    lineIndex.value = -1;
    maxVisitedLine.value = -1;
  }

  /** 剧情运行时追加一条对话并定位到该条 */
  function appendStoryLine(line: DialogueLine): void {
    const current = chapters.value[0];
    if (!current) return;
    current.lines.push(line);
    lineIndex.value = current.lines.length - 1;
    maxVisitedLine.value = lineIndex.value;
  }

  function endStory(): void {
    storyMode.value = false;
  }

  /** 返回上一条对话，在当前章节开头时退到上一个章节的末尾 */
  function stepBack(): boolean {
    if (lineIndex.value > 0) {
      setLineIndex(lineIndex.value - 1);
      return true;
    }
    return goToPreviousChapter(true);
  }

  /** 快退：向章节开头回退若干条对话 */
  function rewind(steps = 5): boolean {
    const target = Math.max(0, lineIndex.value - steps);
    if (target === lineIndex.value) return false;
    setLineIndex(target);
    return true;
  }

  function goToChapter(index: number, toLastLine = false): boolean {
    if (index < 0 || index >= chapters.value.length) return false;
    chapterIndex.value = index;
    const count = chapters.value[index]?.lines.length ?? 0;
    lineIndex.value = toLastLine ? Math.max(0, count - 1) : 0;
    maxVisitedLine.value = lineIndex.value;
    return true;
  }

  function goToPreviousChapter(toLastLine = false): boolean {
    return goToChapter(chapterIndex.value - 1, toLastLine);
  }

  function goToNextChapter(): boolean {
    return goToChapter(chapterIndex.value + 1);
  }

  function goToPreviousOption(): boolean {
    const point = [...choicePoints]
      .reverse()
      .find(
        (item) =>
          item.chapterId === chapter.value?.id &&
          item.lineIndex < lineIndex.value,
      );
    if (!point) return false;
    setLineIndex(point.lineIndex);
    return true;
  }

  function goToNextOption(): boolean {
    const point = choicePoints.find(
      (item) =>
        item.chapterId === chapter.value?.id && item.lineIndex > lineIndex.value,
    );
    if (!point) return false;
    setLineIndex(point.lineIndex);
    return true;
  }

  function toggleAuto(): void {
    settings.settings.text.isAuto = !settings.settings.text.isAuto;
  }

  function toggleSkip(): void {
    skipping.value = !skipping.value;
  }

  function toggleHidden(): void {
    hidden.value = !hidden.value;
  }

  async function replayVoice(): Promise<boolean> {
    const voice = currentLine.value?.voice;
    if (!voice) return false;
    try {
      await AudioPlayer.dialogue.play(voice);
      return true;
    } catch (error) {
      console.error("[Dialogue] 重播语音失败:", error);
      return false;
    }
  }

  return {
    chapters,
    chapterIndex,
    lineIndex,
    maxVisitedLine,
    skipping,
    hidden,
    storyMode,
    chapter,
    lines,
    currentLine,
    positionKey,
    autoReading,
    hasVoice,
    canStepBack,
    canRewind,
    canPrevChapter,
    canNextChapter,
    canPrevOption,
    canNextOption,
    log,
    advance,
    stepBack,
    rewind,
    goToPreviousChapter,
    goToNextChapter,
    goToPreviousOption,
    goToNextOption,
    toggleAuto,
    toggleSkip,
    toggleHidden,
    replayVoice,
    startStoryChapter,
    appendStoryLine,
    endStory,
  };
});
