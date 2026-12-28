<script lang="ts" setup>
import { computed } from "vue";
import { useDialogueStore } from "@/stores/dialogue";
import { useI18n } from "@/utils/i18n";
import type { DialogueMenuAction } from "@/types/dialogueMenu";

interface MenuItem {
  key: DialogueMenuAction;
  label: string;
  active?: boolean;
  disabled?: boolean;
  hint?: string;
}

const emit = defineEmits<{ (event: "select", key: DialogueMenuAction): void }>();

const { t } = useI18n();
const dialogue = useDialogueStore();

const icons: Record<DialogueMenuAction, string> = {
  save: '<path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><path d="M17 21v-8H7v8"/><path d="M7 3v5h8"/>',
  load: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 17v-6"/><path d="m9 14 3-3 3 3"/>',
  settings:
    '<path d="M4 6h10"/><path d="M18 6h2"/><circle cx="16" cy="6" r="2"/><path d="M4 12h2"/><path d="M10 12h10"/><circle cx="8" cy="12" r="2"/><path d="M4 18h10"/><path d="M18 18h2"/><circle cx="16" cy="18" r="2"/>',
  prevOption:
    '<path d="M9 8l-4 4 4 4"/><path d="M5 12h6"/><path d="M14 8h6"/><path d="M14 12h5"/><path d="M14 16h6"/>',
  prevChapter: '<path d="M5 6v12"/><path d="M19 18 11 12l8-6z"/>',
  rewind: '<path d="M11 18 3 12l8-6z"/><path d="M21 18l-8-6 8-6z"/>',
  prevDialogue:
    '<path d="M21 12a8 8 0 0 1-8 8H8l-4 3v-6.5A8 8 0 0 1 12 4h1a8 8 0 0 1 8 8z"/><path d="m10 14-2-2 2-2"/><path d="M8 12h6"/>',
  log: '<path d="M6 3h9l4 4v14H6z"/><path d="M9 9h6"/><path d="M9 13h6"/><path d="M9 17h4"/>',
  auto: '<circle cx="12" cy="12" r="9"/><path d="m10 8 6 4-6 4z" fill="currentColor" stroke="none"/>',
  skip: '<path d="M13 5l8 7-8 7z"/><path d="M3 5l8 7-8 7z"/>',
  nextChapter: '<path d="M5 6l8 6-8 6z"/><path d="M19 6v12"/>',
  nextOption:
    '<path d="M15 8l4 4-4 4"/><path d="M19 12h-6"/><path d="M10 8H4"/><path d="M10 12H5"/><path d="M10 16H4"/>',
  storyline:
    '<circle cx="6" cy="6" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="18" cy="8" r="2"/><path d="M6 8v8"/><path d="M18 10v1a5 5 0 0 1-5 5H6"/>',
  replayVoice:
    '<path d="M11 5 6 9H3v6h3l5 4z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/><path d="M18.5 5.5a9 9 0 0 1 0 13"/>',
  hideBox:
    '<path d="M3 3l18 18"/><path d="M10.6 5.2A9.8 9.8 0 0 1 12 5c6 0 9 7 9 7a15.8 15.8 0 0 1-3.2 4.1"/><path d="M6.3 6.8A15.6 15.6 0 0 0 3 12s3 7 9 7a9.7 9.7 0 0 0 4.2-.9"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2"/>',
  backToTitle: '<path d="m3 11 9-8 9 8"/><path d="M5 10v10h5v-6h4v6h5V10"/>',
};

const items = computed<MenuItem[]>(() => [
  { key: "save", label: t("存档") },
  { key: "load", label: t("读档") },
  { key: "settings", label: t("设置") },
  {
    key: "prevOption",
    label: t("返回上一个选项"),
    disabled: !dialogue.canPrevOption,
    hint: t("当前没有可返回的选项"),
  },
  {
    key: "prevChapter",
    label: t("返回上一个小章节"),
    disabled: !dialogue.canPrevChapter,
    hint: t("已经是第一个小章节"),
  },
  {
    key: "rewind",
    label: t("快退"),
    disabled: !dialogue.canRewind,
    hint: t("已经在当前小章节的开头"),
  },
  {
    key: "prevDialogue",
    label: t("返回上一个对话"),
    disabled: !dialogue.canStepBack,
    hint: t("已经是第一个对话"),
  },
  { key: "log", label: t("当前章节对话记录") },
  { key: "auto", label: t("自动阅读"), active: dialogue.autoReading },
  { key: "skip", label: t("快进模式"), active: dialogue.skipping },
  {
    key: "nextChapter",
    label: t("下一个小章节"),
    disabled: !dialogue.canNextChapter,
    hint: t("已经是最后一个小章节"),
  },
  {
    key: "nextOption",
    label: t("下一个选项"),
    disabled: !dialogue.canNextOption,
    hint: t("前方没有可前往的选项"),
  },
  { key: "storyline", label: t("剧情线") },
  {
    key: "replayVoice",
    label: t("重播语音"),
    disabled: !dialogue.hasVoice,
    hint: t("当前对话没有语音"),
  },
  { key: "hideBox", label: t("隐藏对话框"), active: dialogue.hidden },
  { key: "backToTitle", label: t("返回标题画面") },
]);

const tooltip = (item: MenuItem): string => {
  return item.disabled && item.hint ? `${item.label}（${item.hint}）` : item.label;
};

const onSelect = (item: MenuItem): void => {
  if (item.disabled) return;
  emit("select", item.key);
};
</script>

<template>
  <nav class="dialogue-menu" role="toolbar" :aria-label="t('对话菜单')">
    <button
      v-for="item in items"
      :key="item.key"
      type="button"
      class="menu-item"
      :class="{ active: item.active }"
      :disabled="item.disabled"
      :title="tooltip(item)"
      :aria-label="item.label"
      :aria-pressed="item.active === undefined ? undefined : item.active"
      @click="onSelect(item)"
    >
      <svg
        class="menu-icon"
        viewBox="0 0 24 24"
        aria-hidden="true"
        v-html="icons[item.key]"
      />
    </button>
  </nav>
</template>

<style lang="scss" scoped>
.dialogue-menu {
  --menu-bg: var(--vlg-theme, #1d4ed8);
  --line: var(--vlg-theme-line, #bfdbfe);
  --soft: var(--vlg-theme-soft, #eff6ff);
  --text-muted: #475569;

  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 0.22em;
  width: 100%;
  padding: 0.32em 0.55em;
  border: 0.05em solid var(--line);
  border-radius: 0.7em;
  background: rgba(255, 255, 255, 0.86);
  backdrop-filter: blur(10px);
  box-shadow: 0 0.25em 0.9em rgba(15, 23, 42, 0.14);
  font-size: 1em;
  pointer-events: auto;
}

.menu-item {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.8em;
  height: 1.8em;
  padding: 0;
  border: 0.05em solid transparent;
  border-radius: 0.42em;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  transition:
    background-color 0.16s cubic-bezier(0.4, 0, 0.2, 1),
    border-color 0.16s cubic-bezier(0.4, 0, 0.2, 1),
    color 0.16s cubic-bezier(0.4, 0, 0.2, 1);

  &:hover:not(:disabled):not(.active) {
    background: var(--soft);
    border-color: var(--line);
    color: var(--menu-bg);
  }

  &.active {
    background: var(--menu-bg);
    border-color: var(--menu-bg);
    color: #fff;
  }

  &:disabled {
    color: #b8c0ba;
    cursor: not-allowed;
  }

  &:focus-visible {
    outline: 0.08em solid var(--menu-bg);
    outline-offset: 0.06em;
  }
}

.menu-icon {
  display: block;
  width: 1.15em;
  height: 1.15em;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
