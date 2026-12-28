<script lang="ts" setup>
import { computed, ref } from "vue";
import ColorWheelPicker from "@/components/ColorWheelPicker.vue";
import { fontStacks, useSettingsStore } from "@/stores/settings";
import { hexToRgba } from "@/utils/color";
import { useI18n } from "@/utils/i18n";
import type { TextFont } from "@/types/config/settings";

const { t } = useI18n();
const store = useSettingsStore();

type ColorTarget = "uiColor" | "dialogBg" | "dialogText";

const currentTarget = ref<ColorTarget>("dialogBg");

const colorDefaults: Record<ColorTarget, string> = {
  uiColor: "#1d4ed8",
  dialogBg: "#ffffff",
  dialogText: "#0f172a",
};

const colors = computed<Record<ColorTarget, string>>(() => ({
  uiColor: store.settings.text.uiColor,
  dialogBg: store.settings.text.dialogBg,
  dialogText: store.settings.text.dialogText,
}));

const targetList = computed(() => [
  {
    key: "uiColor" as const,
    label: t("UI 主题色"),
    desc: t("按钮与界面强调色"),
  },
  {
    key: "dialogBg" as const,
    label: t("对话框背景"),
    desc: t("对话内容区域背景"),
  },
  {
    key: "dialogText" as const,
    label: t("对话框文字"),
    desc: t("对话内容文字颜色"),
  },
]);

const currentColor = computed(() => colors.value[currentTarget.value]);

const setColor = (value: string) => {
  store.settings.text[currentTarget.value] = value;
};

const resetColor = () => {
  store.settings.text[currentTarget.value] = colorDefaults[currentTarget.value];
};

const fontOptions = computed<{ label: string; value: TextFont }[]>(() => [
  { label: t("黑体"), value: "sans" },
  { label: t("宋体"), value: "serif" },
  { label: t("圆体"), value: "rounded" },
  { label: t("等宽"), value: "mono" },
]);

const previewStyle = computed(() => ({
  backgroundColor: hexToRgba(
    store.settings.text.dialogBg,
    store.settings.text.opacity / 100,
  ),
  color: store.settings.text.dialogText,
  fontSize: `${store.settings.text.fontSize}px`,
  lineHeight: String(store.settings.text.lineHeight),
  fontFamily: fontStacks[store.settings.text.font] ?? fontStacks.sans,
}));
</script>

<template>
  <div class="CTContent text-settings">
    <h1>{{ t("文本设置") }}</h1>

    <div class="setting-panel">
      <div class="text-workspace">
        <div class="setting-column">
          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("文本显示速度") }}
              </span>
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.text.speed"
                type="range"
                min="10"
                max="100"
                step="1"
              />
              <span class="value">{{ store.settings.text.speed }}</span>
            </div>
          </div>

          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("自动阅读间隔") }}
              </span>
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.text.autoDelay"
                type="range"
                min="500"
                max="5000"
                step="100"
              />
              <span class="value">
                {{ (store.settings.text.autoDelay / 1000).toFixed(1) }}s
              </span>
            </div>
          </div>

          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("对话文字大小") }}
              </span>
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.text.fontSize"
                type="range"
                min="12"
                max="32"
                step="1"
              />
              <span class="value">
                {{ store.settings.text.fontSize }}px
              </span>
            </div>
          </div>

          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("行距") }}
              </span>
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.text.lineHeight"
                type="range"
                min="1.2"
                max="2.4"
                step="0.1"
              />
              <span class="value">
                {{ store.settings.text.lineHeight.toFixed(1) }}
              </span>
            </div>
          </div>

          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("字体") }}
              </span>
            </div>
            <div class="option-group">
              <button
                v-for="option in fontOptions"
                :key="option.value"
                :class="{ active: store.settings.text.font === option.value }"
                @click="store.settings.text.font = option.value"
              >
                {{ option.label }}
              </button>
            </div>
          </div>
        </div>

        <div class="setting-column">
          <div class="text-panels">
            <div class="setting-group">
              <div class="setting-head">
                <span class="setting-name">
                  <i class="setting-mark"></i>{{ t("对话框·文字设置") }}
                </span>
              </div>
              <div class="option-list">
                <button
                  v-for="item in targetList"
                  :key="item.key"
                  type="button"
                  class="option-row"
                  :class="{ active: currentTarget === item.key }"
                  @click="currentTarget = item.key"
                >
                  <span
                    class="option-swatch"
                    :style="{ background: colors[item.key] }"
                  ></span>
                  <span class="option-copy">
                    <strong>{{ item.label }}</strong>
                    <small>{{ item.desc }}</small>
                  </span>
                  <span class="option-value">
                    {{ colors[item.key].toUpperCase() }}
                  </span>
                </button>
              </div>
            </div>

            <div class="setting-group">
              <div class="setting-head">
                <span class="setting-name">
                  <i class="setting-mark"></i>{{ t("颜色设置") }}
                </span>
              </div>
              <div class="wheel-box">
                <ColorWheelPicker
                  :model-value="currentColor"
                  @update:model-value="setColor"
                />
              </div>
              <button type="button" class="reset-button" @click="resetColor">
                {{ t("重置") }}
              </button>
            </div>
          </div>

          <div class="setting-group">
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("对话框不透明度") }}
              </span>
            </div>
            <div class="dialog-preview" :style="previewStyle">
              {{ t("欢迎来到 Visual Literature Gateway。") }}<br />
              {{ t("在这里，自定义你的阅读体验。") }}
            </div>
            <div class="control">
              <input
                v-model.number="store.settings.text.opacity"
                type="range"
                min="0"
                max="100"
                step="1"
              />
              <span class="value">
                {{ store.settings.text.opacity }}%
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
@use "../../styles/panel.scss";

.text-settings {
  .setting-group {
    padding-bottom: 0.85em;
  }
}
</style>
