<script lang="ts" setup>
import { invoke } from "@tauri-apps/api/core";
import { onMounted, ref } from "vue";

import type { InitConfig } from "@/types/config/init";
import { playFadeInOut } from "@/utils/animations";
import { AudioPlayer } from "@/utils/audioPlayer";
import { useConfirm } from "@/utils/confirm";
import { getKV } from "@/utils/kvStore";
import { useGoToRouter } from "@/utils/router";
import { animationDuration, useSettingsStore } from "@/stores/settings";
import { useI18n } from "@/utils/i18n";

const TContent = ref<HTMLImageElement>();
const backgroundImage = getKV("mainBackgroundImageUrl");
const { goToRouter } = useGoToRouter();
const store = useSettingsStore();
const { t } = useI18n();
const { ask } = useConfirm();

const init = async (): Promise<void> => {
  if (!TContent.value) {
    return;
  }

  try {
    const initConfig = getKV<InitConfig>("mainPageConfig");
    const music = store.settings.audio.music;

    if (music.isPlay) {
      if (!initConfig.value?.backgroundMusic) {
        throw new Error("config/mainPage.json: backgroundMusic is empty.");
      }
      const volume = music.volume ?? 1;
      if (music.isFadePlay) {
        AudioPlayer.bgm.fadePlay(
          initConfig.value.backgroundMusic,
          music.fadeTime ?? 1000,
          { startingVolume: 0, targetVolume: volume },
        );
      } else {
        await AudioPlayer.bgm.setVolume(volume);
        await AudioPlayer.bgm.play(initConfig.value.backgroundMusic);
      }
    } else {
      console.info("[Audio] BGM is disabled in settings.json.");
    }
  } catch (error) {
    console.error("[Audio] BGM startup failed:", error);
  }

  const duration = animationDuration[store.settings.display.animation];
  if (duration <= 0) {
    TContent.value.style.opacity = "1";
    return;
  }

  await playFadeInOut(TContent.value, {
    duration,
    autoHide: false,
  });
};

const exitGame = async (): Promise<void> => {
  const ok = await ask(
    "exitGame",
    t("确定要退出游戏吗？"),
    t("当前游戏进度可能尚未保存。"),
  );
  if (!ok) return;
  await invoke("exit");
};

onMounted(async () => {
  await init();
});
</script>

<template>
  <div class="TContent" ref="TContent">
    <img
      v-if="backgroundImage"
      :src="backgroundImage"
      class="background"
    />
    <div class="menu">
      <div class="button">
        <span @click="goToRouter('/level')">{{ t("新游戏") }}</span>
      </div>
      <div class="button">
        <span>{{ t("读取存档") }}</span>
      </div>
      <div class="button">
        <span>{{ t("资源鉴赏") }}</span>
      </div>
      <div class="button">
        <span @click="goToRouter('/settings')">{{ t("游戏设置") }}</span>
      </div>
      <div class="button">
        <span>{{ t("番外故事") }}</span>
      </div>
      <div class="button" @click="exitGame">
        <span>{{ t("退出游戏") }}</span>
      </div>
    </div>
  </div>
</template>
<style lang="scss" scoped>
.TContent {
  width: 100%;
  height: 100%;
  position: relative;
  opacity: 0;
}

.background{
  height: 100%;
  position: absolute;
  top: 0;
  left: 0;
  z-index: -1;
}

.menu {
  position: absolute;
  left: 3%;
  bottom: 3%;
  display: flex;
  flex-direction: column;
  height: 30%;
  align-items: flex-start;
  justify-content: flex-start;

  .button {
    height: calc(100% / 6);
    display: flex;
    align-items: center;
    justify-content: flex-start;
    width: auto;
    font-size: 2em;
    cursor: pointer;
  }
}
</style>
