<script lang="ts" setup>
import DialogueBox from "@/components/DialogueBox.vue";
import DialogueMenu from "@/components/DialogueMenu.vue";
import DialogueLog from "@/components/DialogueLog.vue";
import StoryStage from "@/components/StoryStage.vue";
import { getKV } from "@/utils/kvStore";
import { onBeforeUnmount, ref } from "vue";
import { useDialogueStore } from "@/stores/dialogue";
import { useGoToRouter } from "@/utils/router";
import { useConfirm } from "@/utils/confirm";
import { useI18n } from "@/utils/i18n";
import type { DialogueMenuAction } from "@/types/dialogueMenu";

const main = ref<string>(getKV<string>("mainBackgroundImageUrl").value!);

const dialogue = useDialogueStore();
const { goToRouter } = useGoToRouter();
const { ask } = useConfirm();
const { t } = useI18n();

const logOpen = ref(false);
const notice = ref("");

let noticeTimer: ReturnType<typeof setTimeout> | undefined;

const showNotice = (message: string) => {
  notice.value = message;
  if (noticeTimer !== undefined) clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => {
    notice.value = "";
    noticeTimer = undefined;
  }, 1800);
};

const goBackToTitle = async () => {
  const ok = await ask(
    "backToTitle",
    t("确定要返回标题画面吗？"),
    t("未保存的游戏进度将会丢失。"),
  );
  if (!ok) return;
  await goToRouter("/");
};

const onMenuSelect = (key: DialogueMenuAction) => {
  switch (key) {
    case "save":
      showNotice(t("存档系统尚未接入"));
      break;
    case "load":
      showNotice(t("读档系统尚未接入"));
      break;
    case "settings":
      void goToRouter("/settings");
      break;
    case "prevOption":
      dialogue.goToPreviousOption();
      break;
    case "prevChapter":
      dialogue.goToPreviousChapter();
      break;
    case "rewind":
      dialogue.rewind();
      break;
    case "prevDialogue":
      dialogue.stepBack();
      break;
    case "log":
      logOpen.value = true;
      break;
    case "auto":
      dialogue.toggleAuto();
      break;
    case "skip":
      dialogue.toggleSkip();
      break;
    case "nextChapter":
      dialogue.goToNextChapter();
      break;
    case "nextOption":
      dialogue.goToNextOption();
      break;
    case "storyline":
      showNotice(t("剧情线系统尚未接入"));
      break;
    case "replayVoice":
      void dialogue.replayVoice();
      break;
    case "hideBox":
      dialogue.toggleHidden();
      break;
    case "backToTitle":
      void goBackToTitle();
      break;
  }
};

onBeforeUnmount(() => {
  if (noticeTimer !== undefined) clearTimeout(noticeTimer);
});
</script>
<template>
  <div class="TContent">
    <div class="back">
      <img :src="main">
      <StoryStage />
    </div>
    <div class="character">

    </div>
    <div class="dialogue">
      <DialogueBox />
    </div>
    <div class="menu">
      <DialogueMenu @select="onMenuSelect" />
    </div>
    <DialogueLog v-if="logOpen" :entries="dialogue.log" @close="logOpen = false" />
    <transition name="notice">
      <div v-if="notice" class="notice">{{ notice }}</div>
    </transition>
  </div>
</template>

<style lang="scss" scoped>
.TContent{
  position: relative;
  height: 100%;
}

.back{
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: red;
  > img{
      height: 100%;
      top: 0;
      left: 0;
      z-index: -1;
  }
}

.dialogue{
  position: absolute;
  z-index: 15;
  left: 0;
  right: 0;
  bottom: 0;
  height: 30%;
}

.menu{
  z-index: 16;
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0.35em;
  display: flex;
  justify-content: center;
  padding: 0 0.7em;
  pointer-events: none;
}

.notice {
  position: absolute;
  left: 50%;
  bottom: 12%;
  z-index: 50;
  padding: 0.55em 1.2em;
  border: 0.05em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 0.6em;
  background: rgba(255, 255, 255, 0.94);
  color: var(--vlg-theme, #1d4ed8);
  font-size: 0.8em;
  font-weight: 700;
  letter-spacing: 0.04em;
  white-space: nowrap;
  pointer-events: none;
  transform: translateX(-50%);
  box-shadow: 0 0.4em 1.2em rgba(15, 23, 42, 0.18);
  backdrop-filter: blur(8px);
}

.notice-enter-active,
.notice-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
}

.notice-enter-from,
.notice-leave-to {
  opacity: 0;
  transform: translate(-50%, 0.4em);
}

</style>
