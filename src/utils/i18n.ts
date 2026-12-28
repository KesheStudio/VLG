import { computed, effectScope, ref, watch, type EffectScope } from "vue";
import { useSettingsStore } from "@/stores/settings";
import { FileAPI } from "@/utils/fileAPI";
import type { LanguageConfig, LanguageOption } from "@/types/config/languages";

/** 语言资源根目录：每种语言的语言包与剧本都放在 `text/<language>/` 下 */
export const textRoot = "text";
export const defaultLanguage = "zh-CN";
const languageConfigPath = "config/languages.json";

/** 界面语言包路径：`text/<language>/ui.json` */
export function uiPackPath(language: string): string {
  return `${textRoot}/${language}/ui.json`;
}

/** 剧本目录：`text/<language>/level`，剧本内引用的图片音频仍以资源根为基准 */
export function levelRoot(language: string): string {
  return `${textRoot}/${language}/level`;
}

const options = ref<LanguageOption[]>([]);

/** 下拉菜单的语言项来自 `config/languages.json`，新增语言只需加配置与 `text/<value>/` 目录 */
export const languageOptions = computed<LanguageOption[]>(() => options.value);

/** 读取语言配置，语言列表不再写死在代码里 */
export async function loadLanguageConfig(): Promise<void> {
  try {
    const config = await FileAPI.readJson<LanguageConfig>(languageConfigPath);
    const items = Array.isArray(config?.items) ? config.items : [];
    options.value = items
      .filter((item) => typeof item?.value === "string" && item.value.trim() !== "")
      .map((item) => ({
        value: item.value.trim(),
        label: item.label?.trim() || item.value.trim(),
      }));
  } catch (error) {
    console.error(`[i18n] 语言配置加载失败: ${languageConfigPath}`, error);
    options.value = [];
  }
}

function commonPrefixLength(a: string, b: string): number {
  const limit = Math.min(a.length, b.length);
  let index = 0;
  while (index < limit && a[index].toLowerCase() === b[index].toLowerCase()) {
    index += 1;
  }
  return index;
}

function charGap(value: string, target: string, index: number): number {
  if (index >= value.length) return 0;
  if (index >= target.length) return 26;
  return Math.abs(value.charCodeAt(index) - target.charCodeAt(index));
}

/**
 * 语言标识逐字符比较：公共前缀越长越接近，前缀相同再看第一个不同字符的差距，
 * 依旧相同则按 A~Z 排序。返回的数组按接近程度从近到远排列，用于缺失语言的顶替。
 */
export function sortLanguagesByProximity(requested: string, candidates: string[]): string[] {
  const target = requested ?? "";
  return [...new Set(candidates.filter((value) => value && value !== target))].sort((a, b) => {
    const prefixA = commonPrefixLength(a, target);
    const prefixB = commonPrefixLength(b, target);
    if (prefixA !== prefixB) return prefixB - prefixA;

    const gapA = charGap(a, target, prefixA);
    const gapB = charGap(b, target, prefixB);
    if (gapA !== gapB) return gapA - gapB;

    return a < b ? -1 : a > b ? 1 : 0;
  });
}

type LanguagePack = Record<string, string>;

const packs = new Map<string, LanguagePack>();
const loading = new Map<string, Promise<LanguagePack>>();
const messages = ref<LanguagePack>({});
const requested = ref<string>(defaultLanguage);

async function loadPack(language: string): Promise<LanguagePack> {
  const cached = packs.get(language);
  if (cached) return cached;

  const running = loading.get(language);
  if (running) return running;

  const task = FileAPI.readJsonEncrypted<LanguagePack>(uiPackPath(language))
    .then((pack) => {
      packs.set(language, pack);
      return pack;
    })
    .finally(() => {
      loading.delete(language);
    });

  loading.set(language, task);
  return task;
}

/**
 * 加载指定语言的界面语言包。切换语言时旧请求的结果会被丢弃，
 * 保证界面最终显示的是当前设置的语言。
 */
export async function loadLanguagePack(language: string): Promise<void> {
  requested.value = language;

  try {
    const pack = await loadPack(language);
    if (requested.value === language) messages.value = pack;
  } catch (error) {
    console.error(`[i18n] 语言包加载失败: ${uiPackPath(language)}`, error);
    if (requested.value === language) messages.value = {};
  }
}

let scope: EffectScope | undefined;

/** 在应用根组件调用一次，让语言包跟随设置中的界面语言切换 */
export function initI18n(): void {
  if (scope) return;

  // 放在独立作用域里，避免根组件重挂载（如开发期热更新）时监听被销毁
  scope = effectScope(true);
  scope.run(() => {
    const store = useSettingsStore();
    watch(
      () => store.settings.display.language,
      (language) => {
        void loadLanguagePack(language);
      },
      { immediate: true },
    );
  });
}

export function useI18n() {
  const t = (key: string): string => messages.value[key] ?? key;
  return { t };
}
