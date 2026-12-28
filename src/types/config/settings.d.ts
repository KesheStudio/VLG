interface AudioConfigItem {
  isPlay: boolean;
  volume: number;
  isFadePlay?: boolean;
  fadeTime?: number;
}

export interface AudioConfig {
  music: AudioConfigItem;
  dialogue: AudioConfigItem;
  sfx: AudioConfigItem;
  /** 推进对话时是否切断正在播放的语音 */
  voiceCut: boolean;
}

/** 界面语言标识，对应 `config/languages.json` 中的 value 与 `text/<language>/` 目录名 */
export type Language = string;
export type AnimationLevel = "full" | "simple" | "off";
export type TextFont = "sans" | "serif" | "rounded" | "mono";

export interface DisplayConfig {
  fullscreen: boolean;
  alwaysOnTop: boolean;
  uiTextSize: number;
  language: Language;
  /** 备用语言：当前语言没有对应剧本时优先使用，留空则只按就近规则顶替 */
  fallbackLanguage: Language;
  animation: AnimationLevel;
}

export interface TextConfig {
  isAuto: boolean;
  speed: number;
  autoDelay: number;
  opacity: number;
  fontSize: number;
  lineHeight: number;
  font: TextFont;
  uiColor: string;
  dialogBg: string;
  dialogText: string;
}

export interface GameConfig {
  clickAdvance: boolean;
  wheelAdvance: boolean;
  keyAdvance: boolean;
}

export interface ConfirmConfig {
  backToTitle: boolean;
  exitGame: boolean;
  resetSettings: boolean;
}

export interface Settings {
  audio: AudioConfig;
  display: DisplayConfig;
  text: TextConfig;
  game: GameConfig;
  confirm: ConfirmConfig;
}
