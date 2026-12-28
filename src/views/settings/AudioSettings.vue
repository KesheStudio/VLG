<script lang="ts" setup>
import { inject } from "vue";
import { useSettingsStore } from "@/stores/settings";
import { useI18n } from "@/utils/i18n";

const { t } = useI18n();
const store = useSettingsStore();
const changeAbout = inject<(text: string) => void>("changeAbout", () => {});
</script>

<template>
  <div class="CTContent">
    <h1>{{ t("声音设置") }}</h1>

    <div class="box full-width">
      <h2>{{ t("背景音设置") }}</h2>
      <div
        class="item"
        @mouseenter="changeAbout(t('修改游戏背景音乐声音大小'))"
        @mouseleave="changeAbout('')"
      >
        <span class="label">{{ t("背景音乐音量") }}</span>
        <div class="control">
          <input
            v-model.number="store.settings.audio.music.volume"
            type="range"
            min="0"
            max="1"
            step="0.01"
            :disabled="!store.settings.audio.music.isPlay"
          />
          <span class="value">
            {{ Math.round(store.settings.audio.music.volume * 100) }}%
          </span>
        </div>
      </div>

      <div class="item">
        <span class="label">{{ t("背景音乐过渡时长") }}</span>
        <div class="control">
          <input
            v-model.number="store.settings.audio.music.fadeTime"
            type="range"
            min="0"
            max="10000"
            step="100"
            :disabled="!store.settings.audio.music.isPlay"
          />
          <span class="value">
            {{ ((store.settings.audio.music.fadeTime ?? 0) / 1000).toFixed(1) }}s
          </span>
        </div>
      </div>

      <div class="item">
        <span class="label">{{ t("是否开启背景音乐") }}</span>
        <div class="switch-group">
          <button
            :class="{ active: store.settings.audio.music.isPlay }"
            @click="store.settings.audio.music.isPlay = true"
          >
            ON
          </button>
          <button
            :class="{ active: !store.settings.audio.music.isPlay }"
            @click="store.settings.audio.music.isPlay = false"
          >
            OFF
          </button>
        </div>
      </div>

      <div class="item">
        <span class="label">{{ t("是否开启背景音乐过渡") }}</span>
        <div class="switch-group">
          <button
            :class="{ active: store.settings.audio.music.isFadePlay }"
            :disabled="!store.settings.audio.music.isPlay"
            @click="store.settings.audio.music.isFadePlay = true"
          >
            ON
          </button>
          <button
            :class="{ active: !store.settings.audio.music.isFadePlay }"
            :disabled="!store.settings.audio.music.isPlay"
            @click="store.settings.audio.music.isFadePlay = false"
          >
            OFF
          </button>
        </div>
      </div>
    </div>

    <div class="box">
      <h2>{{ t("对话音设置") }}</h2>
      <div class="item">
        <span class="label">{{ t("对话音量") }}</span>
        <div class="control">
          <input
            v-model.number="store.settings.audio.dialogue.volume"
            type="range"
            min="0"
            max="1"
            step="0.01"
            :disabled="!store.settings.audio.dialogue.isPlay"
          />
          <span class="value">
            {{ Math.round(store.settings.audio.dialogue.volume * 100) }}%
          </span>
        </div>
      </div>
      <div class="item">
        <span class="label">{{ t("是否开启对话配音") }}</span>
        <div class="switch-group">
          <button
            :class="{ active: store.settings.audio.dialogue.isPlay }"
            @click="store.settings.audio.dialogue.isPlay = true"
          >
            ON
          </button>
          <button
            :class="{ active: !store.settings.audio.dialogue.isPlay }"
            @click="store.settings.audio.dialogue.isPlay = false"
          >
            OFF
          </button>
        </div>
      </div>
      <div class="item">
        <span class="label">{{ t("切换对话时切断语音") }}</span>
        <div class="switch-group">
          <button
            :class="{ active: store.settings.audio.voiceCut }"
            @click="store.settings.audio.voiceCut = true"
          >
            ON
          </button>
          <button
            :class="{ active: !store.settings.audio.voiceCut }"
            @click="store.settings.audio.voiceCut = false"
          >
            OFF
          </button>
        </div>
      </div>
    </div>

    <div class="box">
      <h2>{{ t("效果音设置") }}</h2>
      <div class="item">
        <span class="label">{{ t("特效音量") }}</span>
        <div class="control">
          <input
            v-model.number="store.settings.audio.sfx.volume"
            type="range"
            min="0"
            max="1"
            step="0.01"
            :disabled="!store.settings.audio.sfx.isPlay"
          />
          <span class="value">
            {{ Math.round(store.settings.audio.sfx.volume * 100) }}%
          </span>
        </div>
      </div>
      <div class="item">
        <span class="label">{{ t("是否开启特效音") }}</span>
        <div class="switch-group">
          <button
            :class="{ active: store.settings.audio.sfx.isPlay }"
            @click="store.settings.audio.sfx.isPlay = true"
          >
            ON
          </button>
          <button
            :class="{ active: !store.settings.audio.sfx.isPlay }"
            @click="store.settings.audio.sfx.isPlay = false"
          >
            OFF
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.CTContent {
  --menu-bg: var(--vlg-theme, #1d4ed8);
  --menu-bg2: var(--vlg-theme-bright, #3b82f6);
  --line: var(--vlg-theme-line, #bfdbfe);
  --text: #0f172a;
  --text-muted: #475569;
  --accent: #8b5cf6;

  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1.5em;
  align-content: start;

  font-size: 1em;
  color: var(--text);

  h1 {
    grid-column: 1 / -1;
    font-size: 1.6em;
    margin: 0 0 0.2em;
    color: var(--menu-bg);
    font-weight: 800;
    letter-spacing: 0.05em;
  }

  h2 {
    font-size: 1.15em;
    margin: 0 0 0.8em;
    color: var(--menu-bg2);
    font-weight: 700;
    padding-bottom: 0.4em;
    border-bottom: 0.05em solid var(--line);
  }
}

.box {
  background: rgba(255, 255, 255, 0.6);
  padding: 1.2em;
  border-radius: 1em;
  border: 0.05em solid var(--line);
  box-shadow: 0 0.2em 0.8em rgba(0, 0, 0, 0.03);

  &.full-width {
    grid-column: 1 / -1;
  }
}

.item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.6em 0;
  border-bottom: 0.05em dashed rgba(0, 0, 0, 0.05);

  &:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  .label {
    flex: 1;
    font-size: 0.95em;
    color: var(--text);
    white-space: nowrap;
    margin-right: 1em;
  }
}

.control,
.switch-group {
  flex: 0 1 14em;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  min-width: 0;
}

.control {
  gap: 1em;

  input[type="range"] {
    flex: 1;
    min-width: 0;
  }

  .value {
    flex: 0 0 3.5em;
    text-align: right;
    font-size: 0.9em;
    font-family: monospace;
    color: var(--text-muted);
  }

  &:has(input:disabled) {
    opacity: 0.5;
    cursor: not-allowed;
  }
}

.switch-group {
  gap: 0.5em;

  button {
    flex: 1;
    display: inline-flex;
    justify-content: center;
    align-items: center;
    padding: 0.5em 0;
    font-size: 0.9em;
    font-weight: 600;
    border-radius: 0.6em;
    cursor: pointer;
    outline: none;
    transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);

    border: 0.08em solid var(--line);
    background: #fff;
    color: var(--text-muted);
    box-shadow: 0 0.1em 0.2em rgba(0, 0, 0, 0.02);

    &:hover:not(:disabled):not(.active) {
      background: #f0f7ff;
      border-color: #93c5fd;
      color: var(--menu-bg);
    }

    &.active {
      background: var(--menu-bg);
      color: #fff;
      border-color: var(--menu-bg);
      box-shadow:
        inset 0 0.15em 0.3em rgba(0, 0, 0, 0.15),
        0 0.1em 0.2em rgba(29, 78, 216, 0.2);
      text-shadow: 0 0.05em 0.1em rgba(0, 0, 0, 0.1);
    }

    &:disabled {
      opacity: 1;
      background: #f4f6f4;
      border-color: #e0e5e0;
      color: #b0b8b2;
      cursor: not-allowed;
      box-shadow: none;

      &.active {
        background: #cbd5e1;
        border-color: #cbd5e1;
        color: #fff;
      }
    }
  }
}
</style>
