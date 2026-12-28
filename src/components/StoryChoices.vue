<script lang="ts" setup>
import type { StoryOption } from "@/types/story";

defineProps<{ options: StoryOption[] }>();

const emit = defineEmits<{ (event: "select", option: StoryOption): void }>();
</script>

<template>
  <div class="choices" @click.stop>
    <div class="panel">
      <p class="hint">请选择</p>
      <button
        v-for="(option, index) in options"
        :key="index"
        type="button"
        class="option"
        @click="emit('select', option)"
      >
        <span class="text">{{ option.text }}</span>
      </button>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.choices {
  position: absolute;
  inset: 0;
  z-index: 40;
  display: flex;
  align-items: center;
  justify-content: center;
  pointer-events: auto;
  background: rgba(5, 10, 20, 0.34);
  backdrop-filter: blur(2px);
}

.panel {
  width: min(62%, 34em);
  display: flex;
  flex-direction: column;
  gap: 0.7em;
  padding: 1.4em;
  border: 0.06em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 1em;
  background: rgba(255, 255, 255, 0.94);
  box-shadow: 0 0.9em 2.4em rgba(15, 23, 42, 0.32);
}

.hint {
  margin: 0 0 0.2em;
  color: var(--vlg-theme, #1d4ed8);
  font-size: 0.82em;
  font-weight: 700;
  letter-spacing: 0.24em;
  text-align: center;
}

.option {
  display: flex;
  align-items: center;
  gap: 0.7em;
  padding: 0.66em 0.9em;
  border: 0.08em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 0.6em;
  background: #ffffff;
  color: #0f172a;
  font-size: 0.94em;
  text-align: left;
  cursor: pointer;
  transition:
    background-color 0.18s ease,
    border-color 0.18s ease,
    transform 0.12s ease;

  &:hover {
    border-color: var(--vlg-theme, #1d4ed8);
    background: var(--vlg-theme-soft, #eff6ff);
    transform: translateY(-1px);
  }

  &:active {
    transform: translateY(1px);
  }
}

.text {
  flex: 1;
  min-width: 0;
}
</style>
