<script lang="ts" setup>
import { inject } from "vue";
import { useSettingsStore } from "@/stores/settings";
import { useI18n } from "@/utils/i18n";

const { t } = useI18n();
const store = useSettingsStore();
const changeAbout = inject<(text: string) => void>("changeAbout", () => {});
</script>

<template>
  <div class="CTContent">
    <h1>{{ t("游戏设置") }}</h1>

    <div class="setting-panel">
      <div class="setting-columns">
        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('对话结束后自动播放下一条对话'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("自动阅读") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.text.isAuto }"
                @click="store.settings.text.isAuto = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.text.isAuto }"
                @click="store.settings.text.isAuto = false"
              >
                OFF
              </button>
            </div>
          </div>

          <div
            class="setting-group"
            @mouseenter="changeAbout(t('点击对话框推进对话'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("点击推进") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.game.clickAdvance }"
                @click="store.settings.game.clickAdvance = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.game.clickAdvance }"
                @click="store.settings.game.clickAdvance = false"
              >
                OFF
              </button>
            </div>
          </div>
        </div>

        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('滚动鼠标滚轮推进对话'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("滚轮推进") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.game.wheelAdvance }"
                @click="store.settings.game.wheelAdvance = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.game.wheelAdvance }"
                @click="store.settings.game.wheelAdvance = false"
              >
                OFF
              </button>
            </div>
          </div>

          <div
            class="setting-group"
            @mouseenter="changeAbout(t('按空格键或回车键推进对话'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("空格键推进") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.game.keyAdvance }"
                @click="store.settings.game.keyAdvance = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.game.keyAdvance }"
                @click="store.settings.game.keyAdvance = false"
              >
                OFF
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
@use "../../styles/panel.scss";
</style>
