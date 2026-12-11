<script lang="ts" setup>
import { ref, inject } from "vue";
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

const changePlay = (
  g: "music" | "dialogue" | "sfx",
  k: "play" | "fade",
  v: boolean,
) => {
  switch (g) {
    case "music":
      if (k === "play") {
        musicPlay.value = v
      } else if (k === "fade") {
        musicFade.value = v
      }
      break;

    case "dialogue":
      if (k === "play") {
        dialoguePlay.value = v
      }
      break;

    case "sfx":
      if (k === "play") {
        sfxPlay.value = v
      }
      break;
  }
};
</script>

<template>
  <div class="CTContent">
    <h1>声音设置</h1>
    <div class="box">
      <h2>背景音设置</h2>
      <div
        class="item"
        @mouseenter="changeAbout('修改游戏背景音乐声音大小')"
        @mouseleave="changeAbout('')"
      >
        背景音乐音量
        <input
          type="range"
          v-model.number="musicVolume"
          min="0"
          max="1"
          step="0.01"
          :disabled="!musicPlay"
        />
        <span>{{ Math.round(musicVolume * 100) }}%</span>
      </div>
      <div class="item">
        <label>背景音乐过渡时长</label>
        <input
          type="range"
          min="0"
          max="10000"
          step="100"
          v-model.number="musicFadeTime"
          :disabled="!musicPlay"
        />
        <span>{{ (musicFadeTime / 1000).toFixed(1) }}s</span>
      </div>
      <div class="item">
        是否开启背景音乐
        <button :class="musicPlay ? 'active' : ''" @click="changePlay('music','play',true)">ON</button>
        <button :class="musicPlay ? '' : 'active'" @click="changePlay('music','play',false)">OFF</button>
      </div>
      <div class="item">
        是否开启背景音乐过渡
        <button :class="musicFade ? 'active' : ''" @click="changePlay('music','fade',true)" :disabled="!musicPlay">
          ON
        </button>
        <button :class="musicFade ? '' : 'active'" @click="changePlay('music','fade',false)" :disabled="!musicPlay">
          OFF
        </button>
      </div>
    </div>
    <div class="box">
      <h2>效果音设置</h2>
      <div class="item">
        特效音量
        <input
          type="range"
          v-model.number="sfxVolume"
          min="0"
          max="1"
          step="0.01"
          :disabled="!sfxPlay"
        />
        <span>{{ Math.round(sfxVolume * 100) }}%</span>
      </div>
      <div class="item">
        是否开启特效音
        <button :class="sfxPlay ? 'active' : ''" @click="changePlay('sfx','play',true)">ON</button>
        <button :class="sfxPlay ? '' : 'active'" @click="changePlay('sfx','play',false)">OFF</button>
      </div>
    </div>
    <div class="box">
      <h2>对话音设置</h2>
      <div class="item">
        对话音量
        <input
          type="range"
          v-model.number="dialogueVolume"
          min="0"
          max="1"
          step="0.01"
          :disabled="!dialoguePlay"
        />
        <span>{{ Math.round(dialogueVolume * 100) }}%</span>
      </div>
      <div class="item">
        是否开启对话配音
        <button :class="dialoguePlay ? 'active' : ''" @click="changePlay('dialogue','play',true)">ON</button>
        <button :class="dialoguePlay ? '' : 'active'" @click="changePlay('dialogue','play',false)">OFF</button>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.active {
  background-color: antiquewhite;
}
</style>
