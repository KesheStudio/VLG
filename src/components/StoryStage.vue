<script lang="ts" setup>
import { computed, onBeforeUnmount, onMounted, watch } from "vue";
import { onBeforeRouteLeave, useRoute } from "vue-router";
import StoryChoices from "@/components/StoryChoices.vue";
import { useDialogueStore, setStoryAdvanceHandler } from "@/stores/dialogue";
import { useSettingsStore } from "@/stores/settings";
import { useStoryStore, type StorySlot } from "@/stores/story";
import { collectStoryResources } from "@/story/resources";
import type { StoryMain, StoryPosition } from "@/types/story";
import { FileAPI } from "@/utils/fileAPI";
import { triggerDialogueClick } from "@/utils/dialogueClick";
import { languageOptions, levelRoot, sortLanguagesByProximity } from "@/utils/i18n";
import { useGoToRouter } from "@/utils/router";

/** 默认剧本，相对当前语言的剧本目录 */
const DEFAULT_STORY = "partOne/level1.rjs";

const story = useStoryStore();
const dialogue = useDialogueStore();
const settings = useSettingsStore();
const route = useRoute();
const { goToRouter } = useGoToRouter();

/** 剧本相对当前语言剧本目录的路径 */
const storyRelative = computed(() => {
  // `?story=` 只用于开发期临时切换剧本，生产构建固定使用默认剧本
  const query = import.meta.env.DEV ? route.query["story"] : undefined;
  const relative =
    typeof query === "string" && query.trim() !== "" ? query.trim() : DEFAULT_STORY;
  return relative
    .replace(/^\/+/, "")
    .replace(/^text\/[^/]+\//, "")
    .replace(/^level\//, "");
});

/**
 * 剧本语言候选：先取设置中的语言，其次备用语言，最后按语言标识逐字符就近顶替。
 * 依次尝试，全部失败才算剧本缺失。
 */
const storyLanguages = computed(() => {
  const requested = settings.settings.display.language;
  const fallback = settings.settings.display.fallbackLanguage;
  const configured = languageOptions.value.map((item) => item.value);
  const rest = sortLanguagesByProximity(
    requested,
    configured.filter((value) => value !== requested && value !== fallback),
  );
  return [
    requested,
    ...(fallback && fallback !== requested ? [fallback] : []),
    ...rest,
  ];
});

/** 动画设置对 CSS 过渡的缩放系数，用于 calc(时长 * var(--motion)) */
const motion = computed(() => {
  switch (settings.settings.display.animation) {
    case "off":
      return 0;
    case "simple":
      return 0.5;
    default:
      return 1;
  }
});

const slotStyle = (slot: StorySlot) => {
  const [x, y, z, rotation] = slot.position;
  const scale = Math.max(0.4, 1 + z * 0.05);
  return {
    left: `${x}%`,
    top: `${y}%`,
    zIndex: String(10 + Math.round(z)),
    opacity: slot.visible ? 1 : 0,
    transform: `translate(-50%, -50%) scale(${scale.toFixed(3)}) rotate(${rotation}deg)`,
  };
};

const portraitStyle = (slot: StorySlot) => {
  const blur = Math.max(0, slot.depth);
  const filter = `brightness(${slot.active ? 1.04 : 0.78})${blur > 0 ? ` blur(${blur}px)` : ""}`;
  return {
    filter,
    transform: `rotate(${slot.position[4]}deg)`,
  };
};

/** 交互区之外的画面点击同样推进对话 */
const onSceneClick = () => {
  triggerDialogueClick();
};

const load = async (seek?: StoryPosition) => {
  const relative = storyRelative.value;
  const candidates = storyLanguages.value;
  const requested = candidates[0];

  let main: StoryMain | undefined;
  let usedLanguage = requested;

  for (const language of candidates) {
    const path = `${levelRoot(language)}/${relative}`;
    try {
      main = await FileAPI.readRjsAs<StoryMain>(path);
      usedLanguage = language;
      break;
    } catch (error) {
      console.warn(`[Story] 语言 ${language} 没有可用剧本: ${path}`, error);
    }
  }

  if (disposed) return;

  if (!main) {
    console.error(`[Story] 所有语言均无可用剧本: ${relative}`, storyLanguages.value);
    story.finish("error", `缺少剧本：${relative}`);
    return;
  }

  if (usedLanguage !== requested) {
    console.warn(`[Story] 语言 ${requested} 缺少剧本，已改用 ${usedLanguage}`);
  }

  // 装载成功即记下本章实际使用的语言，供返回时判断是否需要换语言重载
  story.sessionLanguage = usedLanguage;
  await story.preload(collectStoryResources(main));
  if (disposed) return;
  await story.start(main, undefined, seek);
};

const startStory = async () => {
  // 从设置页等临时页面返回：语言没变就接着原来的章节继续，不重新装载剧本
  if (story.sessionActive) {
    if (story.sessionLanguage === settings.settings.display.language) {
      await story.resume();
      return;
    }
    // 换语言：重载新语言剧本，并静默快进到原来的单元位置
    const position: StoryPosition = story.sessionPosition.map((step) => ({ ...step }));
    await story.leave();
    await load(position);
    return;
  }
  await load();
};

let disposed = false;
let keepSession = false;
let returnTimer: ReturnType<typeof setTimeout> | undefined;

// 全部剧情（含条件支线终点）播放完后自动返回标题画面
watch(
  () => story.finished,
  (finished) => {
    if (!finished || disposed) return;
    if (returnTimer !== undefined) clearTimeout(returnTimer);
    returnTimer = setTimeout(() => {
      returnTimer = undefined;
      if (!disposed) void goToRouter("/");
    }, 450);
  },
);

// 去设置页时保留进度，其余去向（标题、章节结束）按离开章节处理
onBeforeRouteLeave((to) => {
  keepSession = to.path.startsWith("/settings");
});

const replay = () => {
  window.location.reload();
};

onMounted(() => {
  setStoryAdvanceHandler(() => story.handleAdvance());
  if (story.finished) return;
  // 装载期间先清掉演示对话，避免加载画面里闪出旧台词
  if (!story.sessionActive) dialogue.startStoryChapter(1);
  void startStory();
});

onBeforeUnmount(() => {
  disposed = true;
  if (returnTimer !== undefined) {
    clearTimeout(returnTimer);
    returnTimer = undefined;
  }
  setStoryAdvanceHandler(undefined);
  // 路由守卫之外再兜底判断一次，确保去设置页时不会误清进度
  const keep = keepSession || route.path.startsWith("/settings");
  if (keep) {
    void story.pause();
  } else {
    void story.leave();
  }
});
</script>

<template>
  <div class="stage" :style="{ '--motion': motion }" @click="onSceneClick">
    <div class="scene" :style="{ filter: story.depth > 0 ? `blur(${story.depth}px)` : 'none' }">
      <div class="background-layer">
        <Transition :name="`bg-${story.background.effect}`">
          <img
            v-if="story.background.url"
            :key="story.background.token"
            class="background"
            :src="story.background.url"
            alt=""
          />
        </Transition>
      </div>

      <div v-if="story.slots.length" class="character-layer">
        <div
          v-for="slot in story.slots"
          :key="slot.slot"
          class="slot"
          :style="slotStyle(slot)"
        >
          <img
            v-if="slot.previousUrl"
            :key="`ghost-${slot.previousUrl}`"
            class="portrait ghost"
            :src="slot.previousUrl"
            :style="portraitStyle(slot)"
            alt=""
          />
          <img
            :key="slot.url"
            class="portrait"
            :class="{ active: slot.active, still: slot.frames.length > 1 }"
            :src="slot.url"
            :style="portraitStyle(slot)"
            :alt="`character-${slot.slot}`"
          />
        </div>
      </div>

      <div v-if="story.mask" class="mask-layer">
        <img :src="story.mask.url" alt="" />
      </div>
    </div>

    <Transition name="pip">
      <div v-if="story.pip" class="pip-layer">
        <img :src="story.pip.url" alt="" />
      </div>
    </Transition>

    <div
      v-if="story.transition"
      :key="story.transition.token"
      class="curtain"
      :class="[`fx-${story.transition.effect}`, { 'with-blur': story.transition.blur }]"
      :style="{ '--fx-duration': `${story.transition.duration}ms` }"
    ></div>

    <div v-if="story.title" class="hud">
      <span class="hud-label">章节</span>
      <span class="hud-title">{{ story.title }}</span>
    </div>

    <Transition name="story-notice">
      <div v-if="story.notice" class="story-notice">{{ story.notice }}</div>
    </Transition>

    <StoryChoices
      v-if="story.choices"
      :options="story.choices"
      @select="story.selectOption"
    />

    <div v-if="story.video" class="video-layer" @click.stop>
      <video
        :src="story.video.url"
        autoplay
        @ended="story.endVideo"
        @error="story.endVideo"
      ></video>
      <button
        v-if="story.video.skippable"
        type="button"
        class="video-skip"
        @click="story.endVideo"
      >
        跳过
      </button>
    </div>

    <div v-if="story.error" class="end-card" @click.stop>
      <p class="end-title">演出中断</p>
      <p class="end-detail">{{ story.error }}</p>
      <div class="end-actions">
        <button type="button" @click="replay">重播本章</button>
        <button type="button" @click="goToRouter('/')">返回标题</button>
      </div>
    </div>

    <p v-if="dialogue.skipping" class="skip-badge">快进中</p>

    <div class="intro" :class="{ entered: story.entered }">
      <span v-if="story.loading" class="intro-text">加载剧本资源…</span>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.stage {
  position: absolute;
  inset: 0;
  overflow: hidden;
  background: #05080f;
  /* 画面空白区域也可点击推进，交互区内部自行 stop */
  pointer-events: auto;
  cursor: pointer;
}

.scene {
  position: absolute;
  inset: 0;
  transition: filter 0.35s ease;
}

.background-layer {
  position: absolute;
  inset: 0;
  overflow: hidden;
}

.background {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.character-layer {
  position: absolute;
  inset: 0;
}

.slot {
  position: absolute;
  width: 34%;
  transition:
    left calc(420ms * var(--motion, 1)) ease,
    top calc(420ms * var(--motion, 1)) ease,
    transform calc(420ms * var(--motion, 1)) ease,
    opacity calc(280ms * var(--motion, 1)) ease;
}

.portrait {
  display: block;
  width: 100%;
  animation: portrait-in calc(340ms * var(--motion, 1)) ease both;
  transition:
    filter calc(260ms * var(--motion, 1)) ease,
    transform calc(320ms * var(--motion, 1)) ease;
}

/* 逐帧立绘不做淡入，避免每帧闪烁 */
.portrait.still {
  animation: none;
}

/* 上一张立绘叠在上层淡出，形成交叉过渡 */
.portrait.ghost {
  position: absolute;
  inset: 0;
  animation: portrait-out calc(340ms * var(--motion, 1)) ease both;
}

@keyframes portrait-in {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@keyframes portrait-out {
  from {
    opacity: 1;
  }
  to {
    opacity: 0;
  }
}

/* ---- 背景切换效果器 ---- */
.bg-fade-enter-active {
  transition: opacity calc(620ms * var(--motion, 1)) ease;
}
.bg-fade-enter-from {
  opacity: 0;
}
.bg-fade-leave-active {
  transition: opacity calc(620ms * var(--motion, 1)) ease;
}

.bg-swipe-right-enter-active,
.bg-swipe-left-enter-active,
.bg-swipe-up-enter-active,
.bg-swipe-down-enter-active {
  transition: transform calc(560ms * var(--motion, 1)) cubic-bezier(0.22, 0.61, 0.36, 1);
}
.bg-swipe-right-enter-from {
  transform: translateX(100%);
}
.bg-swipe-left-enter-from {
  transform: translateX(-100%);
}
.bg-swipe-up-enter-from {
  transform: translateY(100%);
}
.bg-swipe-down-enter-from {
  transform: translateY(-100%);
}

.bg-fragment-left-enter-active,
.bg-fragment-right-enter-active {
  transition: clip-path calc(640ms * var(--motion, 1)) ease-out;
}
.bg-fragment-left-enter-from {
  clip-path: inset(0 100% 0 0);
}
.bg-fragment-right-enter-from {
  clip-path: inset(0 0 0 100%);
}

.bg-zoom-in-enter-active,
.bg-zoom-out-enter-active {
  transition:
    transform calc(680ms * var(--motion, 1)) ease-out,
    opacity calc(680ms * var(--motion, 1)) ease-out;
}
.bg-zoom-in-enter-from {
  transform: scale(1.18);
  opacity: 0.4;
}
.bg-zoom-out-enter-from {
  transform: scale(0.88);
  opacity: 0.4;
}

/* ---- 画中画 / 遮罩 ---- */
.pip-layer {
  position: absolute;
  right: 6%;
  top: 10%;
  width: 17%;
  z-index: 20;
  border: 0.06em solid rgba(255, 255, 255, 0.55);
  border-radius: 0.8em;
  overflow: hidden;
  box-shadow: 0 0.8em 2em rgba(0, 0, 0, 0.45);
  animation: pip-float 3.2s ease-in-out infinite;

  img {
    display: block;
    width: 100%;
  }
}

@keyframes pip-float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-0.5em);
  }
}

.pip-enter-active,
.pip-leave-active {
  transition:
    opacity calc(240ms * var(--motion, 1)) ease,
    transform calc(240ms * var(--motion, 1)) ease;
}
.pip-enter-from,
.pip-leave-to {
  opacity: 0;
  transform: translateY(0.6em) scale(0.96);
}

.mask-layer {
  position: absolute;
  inset: 0;
  z-index: 12;
  pointer-events: none;
  mix-blend-mode: multiply;
  opacity: 0.9;

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
}

/* ---- 转场 ---- */
.curtain {
  position: absolute;
  inset: 0;
  z-index: 35;
  pointer-events: none;
  background: #000000;
  opacity: 0;
  animation-duration: var(--fx-duration, 900ms);
  animation-timing-function: ease-in-out;
  animation-fill-mode: forwards;

  &.fx-fade {
    animation-name: curtain-fade;
  }
  &.fx-flash {
    background: #ffffff;
    animation-name: curtain-flash;
  }
  &.fx-blur {
    background: rgba(6, 10, 18, 0.4);
    animation-name: curtain-blur;
  }
  &.with-blur {
    animation-name: curtain-blur;
  }
}

@keyframes curtain-fade {
  0% {
    opacity: 0;
  }
  45% {
    opacity: 1;
  }
  100% {
    opacity: 0;
  }
}

@keyframes curtain-flash {
  0% {
    opacity: 0;
  }
  30% {
    opacity: 0.94;
  }
  100% {
    opacity: 0;
  }
}

@keyframes curtain-blur {
  0% {
    opacity: 0;
    backdrop-filter: blur(0);
  }
  45% {
    opacity: 0.6;
    backdrop-filter: blur(10px);
  }
  100% {
    opacity: 0;
    backdrop-filter: blur(0);
  }
}

/* ---- 顶部章节信息 ---- */
.hud {
  position: absolute;
  left: 2.2%;
  top: 3%;
  z-index: 18;
  display: flex;
  align-items: center;
  gap: 0.5em;
  padding: 0.32em 0.8em;
  border: 0.05em solid rgba(255, 255, 255, 0.36);
  border-radius: 0.4em;
  background: rgba(8, 14, 26, 0.42);
  backdrop-filter: blur(6px);
  color: #eaf4ff;
  font-size: 0.78em;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.hud-label {
  padding: 0.1em 0.4em;
  border-radius: 0.2em;
  background: var(--vlg-theme, #1d4ed8);
  font-size: 0.86em;
}

/* ---- 提示 ---- */
.story-notice {
  position: absolute;
  left: 50%;
  bottom: 33%;
  z-index: 36;
  padding: 0.45em 1.1em;
  border: 0.05em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 0.6em;
  background: rgba(255, 255, 255, 0.94);
  color: var(--vlg-theme, #1d4ed8);
  font-size: 0.78em;
  font-weight: 700;
  letter-spacing: 0.05em;
  white-space: nowrap;
  transform: translateX(-50%);
  box-shadow: 0 0.4em 1.2em rgba(15, 23, 42, 0.22);
}

.story-notice-enter-active,
.story-notice-leave-active {
  transition:
    opacity calc(200ms * var(--motion, 1)) ease,
    transform calc(200ms * var(--motion, 1)) ease;
}

.story-notice-enter-from,
.story-notice-leave-to {
  opacity: 0;
  transform: translate(-50%, 0.4em);
}

/* ---- 视频 ---- */
.video-layer {
  position: absolute;
  inset: 0;
  z-index: 42;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #000000;
  pointer-events: auto;

  video {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
}

.video-skip {
  position: absolute;
  right: 2em;
  bottom: 2em;
  padding: 0.4em 1.1em;
  border: 0.05em solid rgba(255, 255, 255, 0.5);
  border-radius: 2em;
  background: rgba(0, 0, 0, 0.45);
  color: #ffffff;
  font-size: 0.8em;
  cursor: pointer;
}

/* ---- 章节结束 / 错误 ---- */
.end-card {
  position: absolute;
  left: 50%;
  top: 42%;
  z-index: 46;
  width: min(50%, 26em);
  padding: 1.3em 1.5em;
  border: 0.06em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 1em;
  background: rgba(255, 255, 255, 0.95);
  color: #0f172a;
  text-align: center;
  transform: translate(-50%, -50%);
  box-shadow: 0 1em 2.6em rgba(15, 23, 42, 0.36);
  pointer-events: auto;
}

.end-title {
  margin: 0 0 0.4em;
  color: var(--vlg-theme, #1d4ed8);
  font-size: 1.05em;
  font-weight: 700;
  letter-spacing: 0.12em;
}

.end-detail {
  margin: 0 0 0.8em;
  color: #b91c1c;
  font-size: 0.8em;
  line-height: 1.6;
  word-break: break-all;
}

.end-actions {
  display: flex;
  justify-content: center;
  gap: 0.7em;

  button {
    padding: 0.42em 1.1em;
    border: 0.06em solid var(--vlg-theme-line, #bfdbfe);
    border-radius: 0.5em;
    background: #ffffff;
    color: var(--vlg-theme, #1d4ed8);
    font-size: 0.82em;
    font-weight: 700;
    cursor: pointer;

    &:hover {
      background: var(--vlg-theme-soft, #eff6ff);
    }
  }
}

.skip-badge {
  position: absolute;
  right: 2.2%;
  top: 3%;
  z-index: 18;
  margin: 0;
  padding: 0.28em 0.7em;
  border-radius: 0.4em;
  background: rgba(217, 119, 6, 0.85);
  color: #ffffff;
  font-size: 0.72em;
  font-weight: 700;
  letter-spacing: 0.08em;
}

/* ---- 进场幕布 ---- */
.intro {
  position: absolute;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #05080f;
  opacity: 1;
  pointer-events: none;
  transition: opacity calc(720ms * var(--motion, 1)) ease;

  &.entered {
    opacity: 0;
  }
}

.intro-text {
  color: rgba(234, 244, 255, 0.72);
  font-size: 0.78em;
  font-weight: 700;
  letter-spacing: 0.2em;
}
</style>
