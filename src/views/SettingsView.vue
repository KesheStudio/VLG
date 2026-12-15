<script lang="ts" setup>
import { RouterView, useRoute } from "vue-router";
import { onMounted, ref, provide } from "vue";
import { playFadeInOut } from "@/utils/animations";
import { useGoToRouter } from "@/utils/router";

const route = useRoute();
const TContent = ref<HTMLImageElement>();
const aboutContent = ref<string>("");
const { goToRouter, replace, back } = useGoToRouter();

const menus = [
  { path: "/settings/displaySettings", label: "显示设置" },
  { path: "/settings/gameSettings", label: "游戏设置" },
  { path: "/settings/textSettings", label: "文本设置" },
  { path: "/settings/audioSettings", label: "音频设置" },
  { path: "/settings/confirmOption", label: "确认选项" },
];

const isActive = (path: string) =>
  route.path === path || route.path.startsWith(path + "/");

const init = async (): Promise<void> => {
  if (!TContent.value) {
    return;
  }
  await playFadeInOut(TContent.value, {
    duration: 500,
    autoHide: false,
  });
};

const changeAbout = (t: string) => {
  aboutContent.value = t;
};

provide("changeAbout", changeAbout);

onMounted(async () => {
  await init();
});


</script>

<template>
  <template>
    <div class="TContent" ref="TContent">
      <div class="menu">
        <button
          v-for="item in menus"
          :key="item.path"
          :class="{ active: isActive(item.path) }"
          :aria-current="isActive(item.path) ? 'page' : undefined"
          @click="replace(item.path)"
        >
          {{ item.label }}
        </button>
      </div>

      <div class="content">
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
</template>

<style lang="scss" scoped>
.TContent {
  --bg-top: rgba(255, 255, 255, 0.85);
  --bg-bottom: rgba(224, 242, 254, 0.9);
  --surface: rgba(255, 255, 255, 0.95);

  --menu-bg: #1d4ed8;
  --menu-bg2: #3b82f6;
  --text: #0f172a;
  --text-muted: #475569;

  --accent: #8b5cf6;
  --line: #bfdbfe;

  height: 100vh;
  height: 100dvh;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding: 1rem;
  box-sizing: border-box;
  overflow: hidden;

  padding: 0.8em;
  gap: 0.8em;
  box-sizing: border-box;

  color: var(--text);
  background: linear-gradient(180deg, var(--bg-top) 0%, var(--bg-bottom) 100%);
  backdrop-filter: blur(12px);
  font-family: system-ui, "PingFang SC", "Microsoft YaHei", sans-serif;

}

.menu {
  flex: 0 0 auto;
  width: 100%;
  display: flex;
  justify-content: space-around;
  align-items: center;
  gap: 0.5em;
  padding: 0.3em;
  background: linear-gradient(180deg, var(--menu-bg2), var(--menu-bg));
  border-radius: 50px 0 50px 0;
  box-shadow: 0 0.3em 0.8em rgba(47, 107, 64, 0.25);

  > * {
    flex: 1;
    text-align: center;
    border: none;
    background: transparent;
    color: #eaf4ec;
    padding: 0.5em 0.2em;
    font-size: 1em;
    cursor: pointer;
    border-radius: 2em 0 2em 0;
    transition:
      background-color 0.2s,
      color 0.2s,
      transform 0.15s;

    &:hover {
      background: rgba(255, 255, 255, 0.14);
    }
    &:active {
      transform: translateY(1px);
    }
  }

  .active {
    background: #fffdf5;
    color: var(--menu-bg);
    font-weight: 700;
    box-shadow:
      inset 0 -0.15em 0 var(--accent),
      0 0.2em 0.5em rgba(0, 0, 0, 0.12);
  }
}

.content {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;

  padding: 1em;
  background: var(--surface);
  border-radius: 1em;
  box-shadow: 0 0.2em 0.8em rgba(47, 107, 64, 0.08);

  scrollbar-width: thin;
  scrollbar-color: var(--line) transparent;
  &::-webkit-scrollbar {
    width: 0.4em;
  }
  &::-webkit-scrollbar-thumb {
    background: var(--line);
    border-radius: 0.2em;
  }
  &::-webkit-scrollbar-track {
    background: transparent;
  }
}

.footer {
  flex: 0 0 auto;
  display: flex;
  align-items: center;
  gap: 0.8em;
  padding: 0.8em 1em;

  min-height: 4.5em;
  box-sizing: border-box;

  background: var(--surface);
  border-radius: 1em;
  box-shadow: 0 0.2em 0.8em rgba(47, 107, 64, 0.08);

  .about {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;

    h1 {
      margin: 0 0 0.2em;
      font-size: 0.85em;
      color: var(--menu-bg);
      font-weight: 700;
    }

    span {
      font-size: 0.75em;
      line-height: 1.4;
      color: var(--text-muted);

      display: -webkit-box;
      -webkit-box-orient: vertical;
      -webkit-line-clamp: 2;
      line-clamp: 2;
      overflow: hidden;
      text-overflow: ellipsis;
      word-break: break-word;
    }
  }

  button {
    flex: 0 0 auto;
    padding: 0.5em 1em;
    font-size: 0.85em;
    border: 0.05em solid var(--line);
    background: #f5faf5;
    color: var(--text);
    border-radius: 2em 0 2em 0;
    cursor: pointer;
    transition:
      background-color 0.2s,
      color 0.2s,
      border-color 0.2s;

    &:hover {
      background: var(--menu-bg);
      color: #fff;
      border-color: var(--menu-bg);
    }
  }
}
</style>
