import { defineStore } from "pinia";
import { reactive, ref, watch } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AnimationLevel,
  Settings,
  TextFont,
} from "@/types/config/settings";
import { getKV, setKV } from "@/utils/kvStore";
import { AudioPlayer } from "@/utils/audioPlayer";

const storageKey = "vlg.settings";

export const fontStacks: Record<TextFont, string> = {
  sans: 'system-ui, "PingFang SC", "Microsoft YaHei", sans-serif',
  serif: '"Songti SC", "SimSun", "Noto Serif SC", serif',
  rounded: '"YouYuan", "Microsoft YaHei", "PingFang SC", sans-serif',
  mono: '"Cascadia Mono", "Consolas", "Noto Sans Mono", monospace',
};

export const animationDuration: Record<AnimationLevel, number> = {
  full: 500,
  simple: 180,
  off: 0,
};

const createDefaults = (): Settings => ({
  audio: {
    music: { isPlay: false, isFadePlay: true, fadeTime: 3000, volume: 1 },
    dialogue: { isPlay: true, volume: 1 },
    sfx: { isPlay: true, volume: 1 },
    voiceCut: true,
  },
  display: {
    fullscreen: false,
    alwaysOnTop: false,
    uiTextSize: 14,
    language: "zh-CN",
    fallbackLanguage: "",
    animation: "full",
  },
  text: {
    isAuto: false,
    speed: 50,
    autoDelay: 1500,
    opacity: 80,
    fontSize: 16,
    lineHeight: 1.8,
    font: "sans",
    uiColor: "#1d4ed8",
    dialogBg: "#ffffff",
    dialogText: "#0f172a",
  },
  game: {
    clickAdvance: true,
    wheelAdvance: true,
    keyAdvance: true,
  },
  confirm: {
    backToTitle: true,
    exitGame: true,
    resetSettings: true,
  },
});

/**
 * 将配置文件中可能缺失的字段补齐，后面的来源覆盖前面的来源。
 */
function normalize(...sources: (Partial<Settings> | null | undefined)[]): Settings {
  const result = createDefaults();

  for (const source of sources) {
    if (!source) continue;

    const audio = source.audio;
    if (audio) {
      if (audio.music) Object.assign(result.audio.music, audio.music);
      if (audio.dialogue) Object.assign(result.audio.dialogue, audio.dialogue);
      if (audio.sfx) Object.assign(result.audio.sfx, audio.sfx);
      if (typeof audio.voiceCut === "boolean") {
        result.audio.voiceCut = audio.voiceCut;
      }
    }

    if (source.display) Object.assign(result.display, source.display);
    if (source.text) Object.assign(result.text, source.text);
    if (source.game) Object.assign(result.game, source.game);
    if (source.confirm) Object.assign(result.confirm, source.confirm);
  }

  return result;
}

function readStored(): Partial<Settings> | null {
  try {
    const raw = localStorage.getItem(storageKey);
    return raw ? (JSON.parse(raw) as Partial<Settings>) : null;
  } catch (error) {
    console.error("[Settings] 读取本地设置失败:", error);
    return null;
  }
}

/**
 * 将颜色与白色混合，ratio 为白色的占比。
 */
function blendWithWhite(hex: string, ratio: number): string {
  const value = hex.replace("#", "");
  const full =
    value.length === 3
      ? value
          .split("")
          .map((char) => char + char)
          .join("")
      : value.padEnd(6, "0").slice(0, 6);
  const channels = [0, 2, 4].map((offset) => {
    const channel = parseInt(full.slice(offset, offset + 2), 16);
    const mixed = Math.round(channel + (255 - channel) * ratio);
    return mixed.toString(16).padStart(2, "0");
  });
  return `#${channels.join("")}`;
}

export const useSettingsStore = defineStore("settings", () => {
  const kvSettings = getKV<Settings>("settings");
  const settings = reactive<Settings>(normalize(kvSettings.value));
  const ready = ref(false);

  let saveTimer: ReturnType<typeof setTimeout> | undefined;

  function applyVisual(): void {
    const root = document.documentElement;
    const { display, text } = settings;

    root.lang = display.language;
    root.style.setProperty("--vlg-ui-scale", String(display.uiTextSize / 14));
    root.style.setProperty("--vlg-theme", text.uiColor);
    root.style.setProperty("--vlg-theme-soft", blendWithWhite(text.uiColor, 0.93));
    root.style.setProperty("--vlg-theme-line", blendWithWhite(text.uiColor, 0.72));
    root.style.setProperty("--vlg-theme-bright", blendWithWhite(text.uiColor, 0.28));
    root.style.setProperty("--vlg-dialog-bg", text.dialogBg);
    root.style.setProperty("--vlg-dialog-text", text.dialogText);
    root.style.setProperty("--vlg-dialog-opacity", String(text.opacity / 100));
    root.style.setProperty("--vlg-dialog-font-size", `${text.fontSize}px`);
    root.style.setProperty("--vlg-dialog-line-height", String(text.lineHeight));
    root.style.setProperty("--vlg-dialog-font", fontStacks[text.font] ?? fontStacks.sans);
  }

  async function applyWindowMode(): Promise<void> {
    const { fullscreen, alwaysOnTop } = settings.display;

    if (isTauri()) {
      try {
        const window = getCurrentWindow();
        await window.setAlwaysOnTop(alwaysOnTop);
        await window.setFullscreen(fullscreen);
        return;
      } catch (error) {
        console.error("[Settings] 窗口模式应用失败:", error);
      }
    }

    try {
      if (fullscreen && !document.fullscreenElement) {
        await document.documentElement.requestFullscreen();
      } else if (!fullscreen && document.fullscreenElement) {
        await document.exitFullscreen();
      }
    } catch (error) {
      console.error("[Settings] 网页全屏切换失败:", error);
    }
  }

  async function applyAudio(): Promise<void> {
    const { music, dialogue, sfx } = settings.audio;
    await Promise.all([
      AudioPlayer.bgm.setVolume(music.isPlay ? music.volume : 0).catch(() => {}),
      AudioPlayer.dialogue
        .setVolume(dialogue.isPlay ? dialogue.volume : 0)
        .catch(() => {}),
      AudioPlayer.sfx.setVolume(sfx.isPlay ? sfx.volume : 0).catch(() => {}),
    ]);
  }

  function queueSave(): void {
    if (saveTimer !== undefined) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = undefined;
      try {
        localStorage.setItem(storageKey, JSON.stringify(settings));
      } catch (error) {
        console.error("[Settings] 保存本地设置失败:", error);
      }
      setKV("settings", settings);
    }, 200);
  }

  function load(raw?: Settings | null): void {
    Object.assign(settings, normalize(raw ?? kvSettings.value, readStored()));
    ready.value = true;
    applyVisual();
    void applyWindowMode();
    void applyAudio();
  }

  function resetAll(): void {
    Object.assign(settings, createDefaults());
    ready.value = true;
    applyVisual();
    void applyWindowMode();
    void applyAudio();
    queueSave();
  }

  watch(
    settings,
    () => {
      applyVisual();
      if (ready.value) queueSave();
    },
    { deep: true },
  );

  watch(
    () => settings.audio,
    () => void applyAudio(),
    { deep: true },
  );

  watch(
    () => [settings.display.fullscreen, settings.display.alwaysOnTop],
    () => void applyWindowMode(),
  );

  return { settings, ready, load, resetAll };
});
