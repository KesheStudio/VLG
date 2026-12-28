<script lang="ts" setup>
import { onBeforeUnmount, onMounted, ref } from "vue";

const props = withDefaults(
  defineProps<{
    title?: string;
    message: string;
    detail?: string;
    confirmText?: string;
    cancelText?: string;
    rememberLabel?: string;
    showRemember?: boolean;
  }>(),
  {
    title: "确认",
    detail: "",
    confirmText: "确定",
    cancelText: "取消",
    rememberLabel: "下次不再提醒",
    showRemember: true,
  },
);

const emit = defineEmits<{
  (event: "ok", value: { confirmed: boolean; remember: boolean }): void;
  (event: "cancel", value: { confirmed: boolean; remember: boolean }): void;
}>();

const remember = ref(false);
const confirmRef = ref<HTMLButtonElement | null>(null);

const finish = (confirmed: boolean) => {
  const result = { confirmed, remember: remember.value };
  if (confirmed) {
    emit("ok", result);
  } else {
    emit("cancel", result);
  }
};

const onKeydown = (event: KeyboardEvent) => {
  if (event.key === "Escape") {
    event.preventDefault();
    finish(false);
  } else if (event.key === "Enter") {
    event.preventDefault();
    finish(true);
  }
};

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
  confirmRef.value?.focus();
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div class="confirm-mask" @click.self="finish(false)">
    <div class="confirm-panel" role="dialog" aria-modal="true">
      <h2>{{ props.title }}</h2>
      <p class="confirm-message">{{ props.message }}</p>
      <p v-if="props.detail" class="confirm-detail">{{ props.detail }}</p>

      <label v-if="props.showRemember" class="confirm-remember">
        <input v-model="remember" type="checkbox" />
        <span>{{ props.rememberLabel }}</span>
      </label>

      <div class="confirm-actions">
        <button type="button" class="cancel" @click="finish(false)">
          {{ props.cancelText }}
        </button>
        <button
          ref="confirmRef"
          type="button"
          class="ok"
          @click="finish(true)"
        >
          {{ props.confirmText }}
        </button>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.confirm-mask {
  position: fixed;
  inset: 0;
  z-index: 10000;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(15, 23, 42, 0.45);
  backdrop-filter: blur(2px);
}

.confirm-panel {
  width: min(86vw, 26em);
  padding: 1.4em 1.5em 1.2em;
  border: 0.05em solid var(--vlg-theme-line, #bfdbfe);
  border-radius: 1em;
  background: #fff;
  box-shadow: 0 1.2em 3em rgba(15, 23, 42, 0.22);
  text-align: center;
  font-family: system-ui, "PingFang SC", "Microsoft YaHei", sans-serif;

  h2 {
    margin: 0 0 0.7em;
    color: var(--vlg-theme, #1d4ed8);
    font-size: 1.15em;
    font-weight: 700;
  }
}

.confirm-message {
  margin: 0;
  color: #0f172a;
  font-size: 0.95em;
  line-height: 1.6;
}

.confirm-detail {
  margin: 0.4em 0 0;
  color: #64748b;
  font-size: 0.78em;
  line-height: 1.5;
}

.confirm-remember {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5em;
  margin-top: 1em;
  color: #475569;
  font-size: 0.85em;
  cursor: pointer;

  input {
    width: 1.1em;
    height: 1.1em;
    margin: 0;
    accent-color: var(--vlg-theme, #1d4ed8);
    cursor: pointer;
  }
}

.confirm-actions {
  display: flex;
  justify-content: center;
  gap: 0.8em;
  margin-top: 1.2em;

  button {
    min-width: 6em;
    padding: 0.5em 1.1em;
    font-size: 0.9em;
    font-weight: 600;
    border-radius: 0.6em;
    cursor: pointer;
    outline: none;
    transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .cancel {
    border: 0.08em solid var(--vlg-theme-line, #bfdbfe);
    background: #fff;
    color: #475569;
    box-shadow: 0 0.1em 0.2em rgba(0, 0, 0, 0.02);

    &:hover {
      background: var(--vlg-theme-soft, #eff6ff);
      border-color: #93c5fd;
      color: var(--vlg-theme, #1d4ed8);
    }
  }

  .ok {
    border: 0.08em solid var(--vlg-theme, #1d4ed8);
    background: var(--vlg-theme, #1d4ed8);
    color: #fff;
    box-shadow:
      inset 0 0.15em 0.3em rgba(0, 0, 0, 0.15),
      0 0.1em 0.2em rgba(29, 78, 216, 0.2);
    text-shadow: 0 0.05em 0.1em rgba(0, 0, 0, 0.1);

    &:hover {
      filter: brightness(1.08);
    }
  }
}
</style>
