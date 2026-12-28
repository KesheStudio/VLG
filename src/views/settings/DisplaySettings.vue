<script lang="ts" setup>
import { computed, inject, onBeforeUnmount, onMounted, ref } from "vue";
import { useSettingsStore } from "@/stores/settings";
import { languageOptions, useI18n } from "@/utils/i18n";
import type { AnimationLevel } from "@/types/config/settings";

const { t } = useI18n();
const store = useSettingsStore();
const changeAbout = inject<(text: string) => void>("changeAbout", () => {});

const animationOptions = computed<{ label: string; value: AnimationLevel }[]>(
  () => [
    { label: t("完整"), value: "full" },
    { label: t("简化"), value: "simple" },
    { label: t("关闭"), value: "off" },
  ],
);

type LanguageFieldKey = "language" | "fallbackLanguage";

const autoLabel = () => t("自动（就近顶替）");

const languageFields = computed<
  { key: LanguageFieldKey; title: string; about: string; value: string }[]
>(() => [
  {
    key: "language",
    title: t("界面语言"),
    about: t("切换界面显示语言"),
    value: store.settings.display.language,
  },
  {
    key: "fallbackLanguage",
    title: t("备用语言"),
    about: t("当前语言的剧本缺失时优先使用的语言"),
    value: store.settings.display.fallbackLanguage,
  },
]);

const openField = ref<LanguageFieldKey | "">("");
const languageAreaRef = ref<HTMLElement>();

const languageLabel = (fieldKey: LanguageFieldKey): string => {
  const value = store.settings.display[fieldKey];
  if (!value) return autoLabel();
  return languageOptions.value.find((item) => item.value === value)?.label ?? value;
};

/** 备用语言允许留空，表示只按就近规则顶替 */
const fieldOptions = (fieldKey: LanguageFieldKey) =>
  fieldKey === "fallbackLanguage"
    ? [{ value: "", label: autoLabel() }, ...languageOptions.value]
    : languageOptions.value;

const selectLanguage = (fieldKey: LanguageFieldKey, value: string) => {
  store.settings.display[fieldKey] = value;
  openField.value = "";
};

const closeLanguageMenu = (event: MouseEvent) => {
  if (!openField.value) return;
  if (languageAreaRef.value?.contains(event.target as Node)) return;
  openField.value = "";
};

onMounted(() => document.addEventListener("pointerdown", closeLanguageMenu));
onBeforeUnmount(() => document.removeEventListener("pointerdown", closeLanguageMenu));
</script>

<template>
  <div class="CTContent">
    <h1>{{ t("显示设置") }}</h1>

    <div ref="languageAreaRef" class="setting-panel">
      <div class="setting-columns">
        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('以全屏模式运行游戏'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("显示模式") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: !store.settings.display.fullscreen }"
                @click="store.settings.display.fullscreen = false"
              >
                {{ t("窗口模式") }}
              </button>
              <button
                :class="{ active: store.settings.display.fullscreen }"
                @click="store.settings.display.fullscreen = true"
              >
                {{ t("全屏模式") }}
              </button>
            </div>
          </div>

          <div
            class="setting-group"
            @mouseenter="changeAbout(t('让游戏窗口始终保持在其他窗口之上'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("窗口置顶") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.display.alwaysOnTop }"
                @click="store.settings.display.alwaysOnTop = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.display.alwaysOnTop }"
                @click="store.settings.display.alwaysOnTop = false"
              >
                OFF
              </button>
            </div>
          </div>

          <div
            v-for="field in languageFields"
            :key="field.key"
            class="setting-group"
            @mouseenter="changeAbout(field.about)"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ field.title }}
              </span>
            </div>
            <div class="language-select" :class="{ active: openField === field.key }">
              <button
                type="button"
                class="language-trigger"
                :aria-expanded="openField === field.key"
                @click="openField = openField === field.key ? '' : field.key"
              >
                <span>{{ languageLabel(field.key) }}</span>
                <span class="select-arrow" :class="{ open: openField === field.key }">⌄</span>
              </button>
              <Transition name="dropdown">
                <ul v-if="openField === field.key" class="language-options" role="listbox">
                  <li
                    v-for="option in fieldOptions(field.key)"
                    :key="option.value || 'auto'"
                    role="option"
                    :aria-selected="field.value === option.value"
                    :class="{ selected: field.value === option.value }"
                    @click="selectLanguage(field.key, option.value)"
                  >
                    <span class="language-label">{{ option.label }}</span>
                    <span class="language-id">{{ option.value || "auto" }}</span>
                    <span v-if="field.value === option.value" class="language-check"
                      >✓</span
                    >
                  </li>
                </ul>
              </Transition>
            </div>
          </div>
        </div>

        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('调整菜单与设置界面的文字大小'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("UI 文字大小") }}
              </span>
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.display.uiTextSize"
                type="range"
                min="12"
                max="24"
                step="1"
              />
              <span class="value">
                {{ store.settings.display.uiTextSize }}px
              </span>
            </div>
          </div>

          <div
            class="setting-group"
            @mouseenter="changeAbout(t('控制界面切换与淡入淡出动画'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("动画效果") }}
              </span>
            </div>
            <div class="option-group">
              <button
                v-for="option in animationOptions"
                :key="option.value"
                :class="{
                  active: store.settings.display.animation === option.value,
                }"
                @click="store.settings.display.animation = option.value"
              >
                {{ option.label }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
@use "../../styles/panel.scss";

.language-select {
  position: relative;
  width: 100%;
  border: 0.06em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 0.6em;
  background: #ffffff;

  &.active {
    border-color: var(--vlg-theme, #1d4ed8);
  }
}

.language-trigger {
  width: 100%;
  min-height: 2.55em;
  padding: 0 0.8em;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5em;
  border: 0;
  border-radius: 0.6em;
  background: transparent;
  color: #0f172a;
  font-size: 0.82em;
  cursor: pointer;
}

.select-arrow {
  color: var(--vlg-theme, #1d4ed8);
  font-size: 1.15em;
  line-height: 1;
  transition: transform 0.15s ease;

  &.open {
    transform: rotate(180deg);
  }
}

.language-options {
  position: absolute;
  top: calc(100% + 0.35em);
  left: 0;
  z-index: 20;
  width: 100%;
  padding: 0.3em;
  margin: 0;
  list-style: none;
  border: 0.06em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 0.65em;
  background: #ffffff;
  box-shadow: 0 0.8em 1.8em rgba(15, 23, 42, 0.18);

  li {
    display: flex;
    align-items: center;
    gap: 0.5em;
    padding: 0.45em 0.6em;
    border-radius: 0.4em;
    color: #0f172a;
    font-size: 0.82em;
    cursor: pointer;

    &:hover,
    &.selected {
      color: var(--vlg-theme, #1d4ed8);
      background: var(--vlg-theme-soft, #eff6ff);
    }
  }

  .language-label {
    flex: 1 1 auto;
    text-align: left;
  }

  .language-id {
    color: #94a3b8;
    font-size: 0.9em;
  }

  .language-check {
    color: var(--vlg-theme, #1d4ed8);
    font-weight: 700;
  }
}

.dropdown-enter-active,
.dropdown-leave-active {
  transition:
    opacity 0.15s ease,
    transform 0.15s ease;
}

.dropdown-enter-from,
.dropdown-leave-to {
  opacity: 0;
  transform: translateY(-0.3em);
}
</style>
