<script lang="ts" setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { getKV } from "@/utils/kvStore";
import { useSettingsStore } from "@/stores/settings";
import { useDialogueStore } from "@/stores/dialogue";
import { AudioPlayer } from "@/utils/audioPlayer";
import { setDialogueClickHandler } from "@/utils/dialogueClick";
import { typeText, type TypewriterHandle } from "@/utils/typewriter";

const store = useSettingsStore();
const dialogue = useDialogueStore();

const displayText = ref("");
const typing = ref(false);
const logo = ref("");
const characterExpressions = ref("");

let typewriter: TypewriterHandle | undefined;
let autoTimer: ReturnType<typeof setTimeout> | undefined;

const displayVar = computed(() => (dialogue.hidden ? "none" : "flex"));
const currentLine = computed(() => dialogue.currentLine);

const clearAutoTimer = () => {
  if (autoTimer !== undefined) {
    clearTimeout(autoTimer);
    autoTimer = undefined;
  }
};

const scheduleAuto = () => {
  clearAutoTimer();
  if (dialogue.skipping) {
    autoTimer = setTimeout(() => advance(), 200);
    return;
  }
  if (!store.settings.text.isAuto) return;
  autoTimer = setTimeout(() => advance(), store.settings.text.autoDelay);
};

const stopTyping = () => {
  typewriter?.stop();
  typewriter = undefined;
  typing.value = false;
};

const startTyping = () => {
  stopTyping();
  clearAutoTimer();

  const content = currentLine.value?.text ?? "";
  displayText.value = "";
  typing.value = true;

  typewriter = typeText(content, {
    speed: dialogue.skipping ? 100 : store.settings.text.speed,
    onUpdate: (value) => {
      displayText.value = value;
    },
    onDone: () => {
      typing.value = false;
      typewriter = undefined;
      scheduleAuto();
    },
  });
};

const advance = () => {
  if (dialogue.hidden) return;

  if (typing.value) {
    stopTyping();
    displayText.value = currentLine.value?.text ?? "";
    scheduleAuto();
    return;
  }

  clearAutoTimer();

  if (store.settings.audio.voiceCut) {
    void AudioPlayer.dialogue.stop().catch(() => {});
  }

  const before = dialogue.positionKey;
  dialogue.advance();
  // 剧情模式下由运行时决定何时打出下一句，避免旧台词重复播放
  if (dialogue.storyMode) return;
  if (dialogue.positionKey === before) startTyping();
};

const onClick = () => {
  if (store.settings.game.clickAdvance) {
    advance();
  }
};

const onWheel = () => {
  if (store.settings.game.wheelAdvance) {
    advance();
  }
};

const onKeydown = (event: KeyboardEvent) => {
  if (!store.settings.game.keyAdvance) return;
  if (event.key !== " " && event.key !== "Enter") return;
  const target = event.target as HTMLElement | null;
  if (target?.closest("button, input, textarea, select, [role='menu']")) return;
  event.preventDefault();
  advance();
};

watch(
  () => store.settings.text.speed,
  () => {
    if (typing.value) startTyping();
  },
);

watch(
  () => store.settings.text.isAuto,
  (isAuto) => {
    if (dialogue.skipping) return;
    if (isAuto && !typing.value) scheduleAuto();
    else if (!isAuto) clearAutoTimer();
  },
);

watch(
  () => dialogue.positionKey,
  () => startTyping(),
);

watch(
  () => dialogue.skipping,
  () => {
    if (typing.value) startTyping();
    else scheduleAuto();
  },
);

watch(
  () => dialogue.hidden,
  (hidden) => {
    if (hidden) {
      clearAutoTimer();
      stopTyping();
      displayText.value = currentLine.value?.text ?? "";
      return;
    }
    startTyping();
  },
);

onMounted(() => {
  if (getKV("logo")) {
    characterExpressions.value = getKV("logo").value ?? "";
  }
  logo.value = getKV("logo").value ?? "";

  window.addEventListener("keydown", onKeydown);
  // 画面空白区域点击也走同一套推进逻辑
  setDialogueClickHandler(onClick);
  startTyping();
});

onBeforeUnmount(() => {
  stopTyping();
  clearAutoTimer();
  setDialogueClickHandler(undefined);
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div
    class="CTContent"
    :style="{
      '--display': displayVar,
    }"
    @click="onClick"
    @wheel.prevent="onWheel"
  >
    <div class="chacarter">
      <div class="r">
        <img :src="characterExpressions" class="characterExpressions" />
        <img :src="logo" class="logo" />
      </div>
    </div>
    <div class="content">
      <div class="names">
        [<div class="name">{{ currentLine?.name }}</div>
        <div class="lastName">{{ currentLine?.lastName }}</div>
        ]
      </div>
      <hr />
      <div class="text">
        {{ displayText }}<span v-if="typing" class="caret">▌</span>
      </div>
    </div>
  </div>
</template>
<style lang="scss" scoped>
.CTContent {
  position: relative;
  height: 100%;
  display: var(--display);
  gap: 0.5rem;
  padding: 1rem 1rem 4.4em;
  overflow: hidden;
  color: var(--vlg-dialog-text, #0f172a);
  font-family: var(--vlg-dialog-font, system-ui, sans-serif);
  font-size: var(--vlg-dialog-font-size, 16px);
  line-height: var(--vlg-dialog-line-height, 1.8);
  cursor: pointer;

  &::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 0;
    background-color: var(--vlg-dialog-bg, #ffffff);
    opacity: var(--vlg-dialog-opacity, 0.8);
    pointer-events: none;
  }

  > * {
    position: relative;
    z-index: 1;
  }
}

.chacarter {
  height: 100%;
  width: 15%;

  .r {
    position: relative;
    height: 100%;
    width: 100%;
    > * {
      height: 80%;
      position: absolute;
      top: 0;
      left: 0;
    }
    .characterExpressions {
      z-index: 50;
    }

    .logo {
      height: 80%;
    }
  }
}

.content {
  width: 100%;
  .names {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
}

.caret {
  opacity: 0.6;
  animation: caret-blink 1s steps(2, start) infinite;
}

@keyframes caret-blink {
  to {
    visibility: hidden;
  }
}
</style>
