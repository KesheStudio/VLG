/**
 * 剧本效果器映射表。
 * 样例剧本同时使用了小写（`fade`）与帕斯卡命名（`SwipeRight`），
 * 因此这里按「完整名称 → 小写名称」两级查找，未知名称统一回退到 `fade` 并给出告警。
 */

export interface EffectSpec {
  /** 对应 CSS 类名的后缀，例如 `swipe-right` */
  className: string;
  /** 基准时长（毫秒），实际时长会再按动画设置缩放 */
  duration: number;
}

const fallback: EffectSpec = { className: "fade", duration: 620 };

const backgroundEffects: Record<string, EffectSpec> = {
  fade: { className: "fade", duration: 620 },
  swiperight: { className: "swipe-right", duration: 560 },
  swipeleft: { className: "swipe-left", duration: 560 },
  swipeup: { className: "swipe-up", duration: 560 },
  swipedown: { className: "swipe-down", duration: 560 },
  fragmentleft: { className: "fragment-left", duration: 640 },
  fragmentright: { className: "fragment-right", duration: 640 },
  zoomin: { className: "zoom-in", duration: 680 },
  zoomout: { className: "zoom-out", duration: 680 },
};

const transitionEffects: Record<string, EffectSpec> = {
  fade: { className: "fade", duration: 900 },
  black: { className: "fade", duration: 1100 },
  flash: { className: "flash", duration: 520 },
  blur: { className: "blur", duration: 900 },
};

function lookup(
  table: Record<string, EffectSpec>,
  name: string | undefined,
  label: string,
): EffectSpec {
  if (!name) return fallback;
  const key = String(name).trim().toLowerCase();
  const spec = table[key];
  if (spec) return spec;
  console.warn(`[Story] 未定义${label}效果器 '${name}'，回退到 fade`);
  return fallback;
}

/** 背景切换效果器 */
export function backgroundEffect(name?: string): EffectSpec {
  return lookup(backgroundEffects, name, "背景");
}

/** 转场效果器 */
export function transitionEffect(name?: string): EffectSpec {
  return lookup(transitionEffects, name, "转场");
}

/** 角色退场动画时长 */
export function characterExitDuration(exit?: number): number {
  switch (exit) {
    case 1:
    case 2:
    case 3:
      return 280;
    default:
      return 240;
  }
}

/** 景深对话效果器：返回背景与立绘层的模糊半径（px），0 表示关闭 */
export function depthBlurOf(effect?: string): number {
  if (effect === undefined) return 8;
  const key = String(effect).trim().toLowerCase();
  if (key === "" || key === "clear" || key === "off" || key === "none" || key === "0") {
    return 0;
  }
  const numeric = Number(key);
  if (Number.isFinite(numeric)) return Math.max(0, numeric);
  return 8;
}
