<script lang="ts" setup>
import { RouterView } from "vue-router";
import { onMounted, ref, provide } from "vue";
import { playFadeInOut } from "@/utils/animations";
import { useGoToRouter } from "@/utils/router";

const TContent = ref<HTMLImageElement>();
const aboutContent = ref<string>("")
const { goToRouter, replace, back } = useGoToRouter();
const init = async (): Promise<void> => {
  if (!TContent.value) {
    return;
  }
  await playFadeInOut(TContent.value, {
    duration: 500,
    autoHide: false,
  });
};

const changeAbout = (t:string) => {
  aboutContent.value = t
}

provide("changeAbout",changeAbout)

onMounted(async () => {
  await init();
});
</script>

<template>
  <div class="TContent" ref="TContent">
    <div class="menu">
      <button @click="replace('/settings/displaySettings')">显示设置</button>
      <button @click="replace('/settings/gameSettings')">游戏设置</button>
      <button @click="replace('/settings/textSettings')">文本设置</button>
      <button @click="replace('/settings/audioSettings')">音频设置</button>
      <button @click="replace('/settings/confirmOption')">确认选项</button>
    </div>
    <div>
      <RouterView />
    </div>
    <div class="footer">
      <div class="about">
        <h1>功能介绍</h1>
        <span>{{ aboutContent }}</span>
      </div>
      <button @click="goToRouter('/')">返回标题画面</button>
      <button @click="back()">返回上个画面</button>
      <button>恢复默认设置</button>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.TContent {
  background-color: #baecfd;
  padding: 1rem;
}

.menu {
  width: 100%;
  display: flex;
  justify-content: space-around;
  align-items: center;
}

</style>
