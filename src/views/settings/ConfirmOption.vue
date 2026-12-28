<script lang="ts" setup>
import { inject } from "vue";
import { useSettingsStore } from "@/stores/settings";
import { useI18n } from "@/utils/i18n";

const { t } = useI18n();
const store = useSettingsStore();
const changeAbout = inject<(text: string) => void>("changeAbout", () => {});

const setAll = (value: boolean) => {
  store.settings.confirm.backToTitle = value;
  store.settings.confirm.exitGame = value;
  store.settings.confirm.resetSettings = value;
};
</script>

<template>
  <div class="CTContent">
    <h1>{{ t("确认选项") }}</h1>

    <div class="setting-panel">
      <div class="panel-toolbar">
        <div class="option-group">
          <button @click="setAll(true)">{{ t("全部 ON") }}</button>
          <button @click="setAll(false)">{{ t("全部 OFF") }}</button>
        </div>
      </div>

      <div class="setting-columns">
        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('从设置界面返回标题画面时确认'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("返回标题画面") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.confirm.backToTitle }"
                @click="store.settings.confirm.backToTitle = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.confirm.backToTitle }"
                @click="store.settings.confirm.backToTitle = false"
              >
                OFF
              </button>
            </div>
          </div>

          <div
            class="setting-group"
            @mouseenter="changeAbout(t('关闭游戏前确认'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("退出游戏") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.confirm.exitGame }"
                @click="store.settings.confirm.exitGame = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.confirm.exitGame }"
                @click="store.settings.confirm.exitGame = false"
              >
                OFF
              </button>
            </div>
          </div>
        </div>

        <div class="setting-column">
          <div
            class="setting-group"
            @mouseenter="changeAbout(t('重置所有自定义设置前确认'))"
            @mouseleave="changeAbout('')"
          >
            <div class="setting-head">
              <span class="setting-name">
                <i class="setting-mark"></i>{{ t("恢复默认设置") }}
              </span>
            </div>
            <div class="option-group">
              <button
                :class="{ active: store.settings.confirm.resetSettings }"
                @click="store.settings.confirm.resetSettings = true"
              >
                ON
              </button>
              <button
                :class="{ active: !store.settings.confirm.resetSettings }"
                @click="store.settings.confirm.resetSettings = false"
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
