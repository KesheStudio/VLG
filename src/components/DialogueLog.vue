<script lang="ts" setup>
import { onBeforeUnmount, onMounted, ref } from "vue";
import { useI18n } from "@/utils/i18n";
import type { DialogueLogEntry } from "@/stores/dialogue";

defineProps<{ entries: DialogueLogEntry[] }>();

const emit = defineEmits<{ (event: "close"): void }>();

const { t } = useI18n();
const listRef = ref<HTMLElement>();

const close = (): void => emit("close");

const onKeydown = (event: KeyboardEvent): void => {
  if (event.key !== "Escape") return;
  event.preventDefault();
  close();
};

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
  requestAnimationFrame(() => {
    if (listRef.value) listRef.value.scrollTop = listRef.value.scrollHeight;
  });
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div class="log-mask" @click.self="close">
    <section
      class="log-panel"
      role="dialog"
      aria-modal="true"
      :aria-label="t('当前章节对话记录')"
    >
      <header class="log-head">
        <span class="log-title">{{ t("当前章节对话记录") }}</span>
        <button
          type="button"
          class="log-close"
          :aria-label="t('关闭菜单')"
          @click="close"
        >
          ×
        </button>
      </header>

      <div ref="listRef" class="log-list">
        <p v-if="entries.length === 0" class="log-empty">
          {{ t("暂无对话记录") }}
        </p>
        <article v-for="(entry, index) in entries" :key="index" class="log-entry">
          <div class="log-name">{{ entry.name }} {{ entry.lastName }}</div>
          <p class="log-text">{{ entry.text }}</p>
        </article>
      </div>
    </section>
  </div>
</template>

<style lang="scss" scoped>
.log-mask {
  position: absolute;
  inset: 0;
  z-index: 40;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2em;
  background: rgba(15, 23, 42, 0.45);
  backdrop-filter: blur(2px);
}

.log-panel {
  --menu-bg: var(--vlg-theme, #1d4ed8);
  --menu-bg2: var(--vlg-theme-bright, #3b82f6);
  --line: var(--vlg-theme-line, #bfdbfe);

  width: min(100%, 46em);
  max-height: 82%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 0.05em solid var(--line);
  border-radius: 1em;
  background: rgba(255, 255, 255, 0.95);
  box-shadow: 0 1.2em 3em rgba(15, 23, 42, 0.28);
  font-family: system-ui, "PingFang SC", "Microsoft YaHei", sans-serif;
}

.log-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1em;
  padding: 0.6em 0.9em;
  background: linear-gradient(180deg, var(--menu-bg2), var(--menu-bg));
  color: #eaf4ec;
}

.log-title {
  font-size: 0.85em;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.log-close {
  width: 1.5em;
  height: 1.5em;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: none;
  border-radius: 0.45em;
  background: rgba(255, 255, 255, 0.16);
  color: #fff;
  font-size: 0.9em;
  line-height: 1;
  cursor: pointer;
  transition: background-color 0.18s;

  &:hover {
    background: rgba(255, 255, 255, 0.3);
  }
}

.log-list {
  flex: 1 1 auto;
  min-height: 0;
  padding: 0.9em 1.1em;
  overflow-y: auto;
  overscroll-behavior: contain;
  scrollbar-width: thin;
  scrollbar-color: var(--line) transparent;

  &::-webkit-scrollbar {
    width: 0.35em;
  }
  &::-webkit-scrollbar-thumb {
    background: var(--line);
    border-radius: 0.2em;
  }
  &::-webkit-scrollbar-track {
    background: transparent;
  }
}

.log-entry {
  padding: 0.6em 0;
  border-bottom: 0.05em dashed rgba(0, 0, 0, 0.07);

  &:last-child {
    border-bottom: none;
  }
}

.log-name {
  margin-bottom: 0.15em;
  color: var(--menu-bg);
  font-size: 0.78em;
  font-weight: 700;
}

.log-text {
  margin: 0;
  color: #0f172a;
  font-size: 0.85em;
  line-height: 1.7;
  white-space: pre-wrap;
  word-break: break-word;
}

.log-empty {
  margin: 1em 0;
  color: #64748b;
  font-size: 0.82em;
  text-align: center;
}
</style>
