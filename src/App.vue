<script lang="ts" setup>
import { onMounted, ref, nextTick } from "vue";
import { RouterView } from "vue-router";

import type { InitConfig } from "@/types/config/init";
import type { Settings } from "@/types/config/settings";
import { useKVStore } from "@/stores/kv";
import { FileAPI } from "@/utils/fileAPI";
import { playFadeInOut } from "@/utils/animations";
import { AudioPlayer } from "@/utils/audioPlayer";

const loadingImageUrl = ref<string>();
const vlgLogoRef = ref<HTMLImageElement>();
const loadingRef = ref<HTMLImageElement>();
const isImageReady = ref<boolean>(false);
const showRouter = ref<boolean>(false);
const kv = useKVStore();
let initConfig: object | InitConfig = {};

const playAnimationSequence = async () => {
  await nextTick();

  if (vlgLogoRef.value) {
    await playFadeInOut(vlgLogoRef.value, {
      duration: 2500,
      keyframes: [
        { opacity: 0 },
        { opacity: 1, offset: 0.3333 },
        { opacity: 1, offset: 0.6666 },
        { opacity: 0 },
      ],
    });
  }

  if (loadingRef.value) {
    await playFadeInOut(loadingRef.value, {
      duration: 2500,
    });
  }

  showRouter.value = true;
  return;
};

const init = async (): Promise<void> => {
  try {
    initConfig = await FileAPI.readConfig<InitConfig>("config/mainPage.json");
    kv.set("mainPageConfig", initConfig);

    const loadingUrl = (
      await FileAPI.readAsBlobUrl((initConfig as InitConfig).loadingImage)
    ).url;

    loadingImageUrl.value = loadingUrl;
    isImageReady.value = true;

    playAnimationSequence();
  } catch (e) {
    console.error("初始化失败:", e);
  }
};

const askv = async (k:string,v:string) => {
  kv.set(k,(await FileAPI.readAsBlobUrl(v)).url,
  );
}

const loadRes = async (): Promise<void> => {
  AudioPlayer.bgm.queue.addMany([(initConfig as InitConfig).backgroundMusic]);
  AudioPlayer.bgm.queue.loadAll();

  kv.set("settings",(await FileAPI.readConfig<Settings>("config/settings.json")));
  askv("mainBackgroundImageUrl",(initConfig as InitConfig).backgroundImage);
  askv("logo","image/logo.png")
};

onMounted(async () => {
  await init();
  loadRes();
});
</script>

<template>
  <div class="TopBox">
    <div v-if="!isImageReady" class="placeholder">资源加载中请等待...</div>
    <template v-else>
      <img
        ref="vlgLogoRef"
        src="/vlgLoading.jpg"
        class="vlg-logo"
      />
      <img
        ref="loadingRef"
        :src="loadingImageUrl"
        class="logo-img"
      />
    </template>
    <RouterView v-if="showRouter" class="main" />
  </div>
</template>

<style lang="scss" scoped>
.placeholder {
  color: #ffffff;
  display: flex;
  justify-content: center;
  align-items: center;
  text-align: center;
}

.TopBox {
  aspect-ratio: 16 / 9;
  width: 100vw;
  max-height: 100vh;
  max-width: calc(100vh * 16 / 9);
  container-type: size;
  --u: calc(100cqw / var(--design-w, 1920));

  background-color: #000000;
  position: relative;
  overflow: hidden;

  & > * {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    font-size: calc(24 * var(--u));
  }

  .vlg-logo {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 2;
    opacity: 0;
  }

  .logo-img {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 1;
    opacity: 0;
  }

  .main {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 0;
  }
}
</style>

<style lang="scss">
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
  user-select: none;
  -webkit-user-select: none;
  -webkit-user-drag: none !important;
  -webkit-touch-callout: none;
  -webkit-tap-highlight-color: transparent;
  outline: none;
}

#app {
  margin: 0;
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100vh;
  background: #111;
}

img,
video,
audio,
canvas,
svg {
  user-select: none !important;
  -webkit-user-select: none !important;
  pointer-events: auto;
}

a {
  -webkit-user-drag: none !important;
}

img,
video,
audio {
  -webkit-user-drag: none !important;
}

button,
input,
select,
textarea {
  font: inherit;
  color: inherit;
  letter-spacing: inherit;
  text-align: inherit;
}

input[type="range"] {
  appearance: none;
  -webkit-appearance: none;
  width: 100%;
  height: 0.4em;
  background: var(--line);
  border-radius: 0.2em;
  outline: none;
  cursor: pointer;

  &::-webkit-slider-thumb {
    appearance: none;
    -webkit-appearance: none;
    width: 1.1em;
    height: 1.1em;
    border-radius: 50%;
    background: var(--menu-bg);
    border: 0.1em solid #fff;
    box-shadow: 0 0.1em 0.3em rgba(0, 0, 0, 0.2);
    transition: transform 0.1s;
  }

  &::-moz-range-thumb {
    width: 1.1em;
    height: 1.1em;
    border-radius: 50%;
    background: var(--menu-bg);
    border: 0.1em solid #fff;
    box-shadow: 0 0.1em 0.3em rgba(0, 0, 0, 0.2);
    transition: transform 0.1s;
  }

  &:active::-webkit-slider-thumb {
    transform: scale(1.15);
  }
  &:active::-moz-range-thumb {
    transform: scale(1.15);
  }

  &:disabled {
    cursor: not-allowed;
    background: #e0e0e0;

    &::-webkit-slider-thumb {
      background: #aaa;
    }
    &::-moz-range-thumb {
      background: #aaa;
    }
  }
}
</style>
