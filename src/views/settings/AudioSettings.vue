<script lang="ts" setup>
import { ref, inject, watchEffect } from "vue";
import type { Settings } from "@/types/config/settings";
import { getKV } from "@/utils/kvStore";

const changeAbout = inject<(t: string) => void>("changeAbout", () => {});
const settings = getKV<Settings>("settings");

const musicPlay = ref<boolean>(settings.value?.audio.music.isPlay!);
const musicFade = ref<boolean>(settings.value?.audio.music.isFadePlay!);
const musicVolume = ref<number>(settings.value?.audio.music.volume!);
const musicFadeTime = ref<number>(settings.value?.audio.music.fadeTime!);

const dialoguePlay = ref<boolean>(settings.value?.audio.dialogue.isPlay!);
const dialogueVolume = ref<number>(settings.value?.audio.dialogue.volume!);

const sfxPlay = ref<boolean>(settings.value?.audio.sfx.isPlay!);
const sfxVolume = ref<number>(settings.value?.audio.sfx.volume!);

watchEffect(() => {
  const s = settings.value;
  if (!s) return;

  s.audio.music.isPlay = musicPlay.value;
  s.audio.music.isFadePlay = musicFade.value;
  s.audio.music.volume = musicVolume.value;
  s.audio.music.fadeTime = musicFadeTime.value;

  s.audio.dialogue.isPlay = dialoguePlay.value;
  s.audio.dialogue.volume = dialogueVolume.value;

  s.audio.sfx.isPlay = sfxPlay.value;
  s.audio.sfx.volume = sfxVolume.value;
});


const changePlay = (
  g: "music" | "dialogue" | "sfx",
  k: "play" | "fade",
  v: boolean,
) => {
  switch (g) {
    case "music":
      if (k === "play") {
        musicPlay.value = v;
      } else if (k === "fade") {
        musicFade.value = v;
      }
      break;
    case "dialogue":
      if (k === "play") {
        dialoguePlay.value = v;
      }
      break;
    case "sfx":
      if (k === "play") {
        sfxPlay.value = v;
      }
      break;
  }
};

</script>

<template>
  <div class="CTContent">
    <h1>声音设置</h1>

    <div class="box full-width">
      <h2>背景音设置</h2>
      <div
        class="item"
        @mouseenter="changeAbout('修改游戏背景音乐声音大小')"
        @mouseleave="changeAbout('')"
      >
        <span class="label">背景音乐音量</span>
        <div class="control">
          <input
            type="range"
            v-model.number="musicVolume"
            min="0"
            max="1"
            step="0.01"
            :disabled="!musicPlay"
          />
          <span class="value">{{ Math.round(musicVolume * 100) }}%</span>
        </div>
      </div>

      <div class="item">
        <span class="label">背景音乐过渡时长</span>
        <div class="control">
          <input
            type="range"
            min="0"
            max="10000"
            step="100"
            v-model.number="musicFadeTime"
            :disabled="!musicPlay"
          />
          <span class="value">{{ (musicFadeTime / 1000).toFixed(1) }}s</span>
        </div>
      </div>

      <div class="item">
        <span class="label">是否开启背景音乐</span>
        <div class="switch-group">
          <button
            :class="{ active: musicPlay }"
            @click="changePlay('music', 'play', true)"
          >
            ON
          </button>
          <button
            :class="{ active: !musicPlay }"
            @click="changePlay('music', 'play', false)"
          >
            OFF
          </button>
        </div>
      </div>

      <div class="item">
        <span class="label">是否开启背景音乐过渡</span>
        <div class="switch-group">
          <button
            :class="{ active: musicFade }"
            @click="changePlay('music', 'fade', true)"
            :disabled="!musicPlay"
          >
            ON
          </button>
          <button
            :class="{ active: !musicFade }"
            @click="changePlay('music', 'fade', false)"
            :disabled="!musicPlay"
          >
            OFF
          </button>
        </div>
      </div>
    </div>

    <div class="box">
      <h2>对话音设置</h2>
      <div class="item">
        <span class="label">对话音量</span>
        <div class="control">
          <input
            type="range"
            v-model.number="dialogueVolume"
            min="0"
            max="1"
            step="0.01"
            :disabled="!dialoguePlay"
          />
          <span class="value">{{ Math.round(dialogueVolume * 100) }}%</span>
        </div>
      </div>
      <div class="item">
        <span class="label">是否开启对话配音</span>
        <div class="switch-group">
          <button
            :class="{ active: dialoguePlay }"
            @click="changePlay('dialogue', 'play', true)"
          >
            ON
          </button>
          <button
            :class="{ active: !dialoguePlay }"
            @click="changePlay('dialogue', 'play', false)"
          >
            OFF
          </button>
        </div>
      </div>
    </div>

    <div class="box">
      <h2>效果音设置</h2>
      <div class="item">
        <span class="label">特效音量</span>
        <div class="control">
          <input
            type="range"
            v-model.number="sfxVolume"
            min="0"
            max="1"
            step="0.01"
            :disabled="!sfxPlay"
          />
          <span class="value">{{ Math.round(sfxVolume * 100) }}%</span>
        </div>
      </div>
      <div class="item">
        <span class="label">是否开启特效音</span>
        <div class="switch-group">
          <button
            :class="{ active: sfxPlay }"
            @click="changePlay('sfx', 'play', true)"
          >
            ON
          </button>
          <button
            :class="{ active: !sfxPlay }"
            @click="changePlay('sfx', 'play', false)"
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
  --menu-bg: #1d4ed8;
  --menu-bg2: #3b82f6;
  --line: #bfdbfe;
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