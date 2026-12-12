<script lang="ts" setup>
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from "vue";

const textSpeed = ref(50);
const autoReadTime = ref(1500);
const dialogOpacity = ref(80);
const dialogTextSize = ref(16);
const uiTextSize = ref(14);
const language = ref("zh-CN");

const settings = [
  { key: "textSpeed", label: "文本速度", min: 10, max: 100, unit: "", step: 1 },
  {
    key: "autoReadTime",
    label: "自动阅读间隔",
    min: 500,
    max: 5000,
    unit: "ms",
    step: 100,
  },
  {
    key: "dialogOpacity",
    label: "对话框透明度",
    min: 0,
    max: 100,
    unit: "%",
    step: 1,
  },
  {
    key: "dialogTextSize",
    label: "对话文字大小",
    min: 12,
    max: 32,
    unit: "px",
    step: 1,
  },
  {
    key: "uiTextSize",
    label: "UI文字大小",
    min: 12,
    max: 24,
    unit: "px",
    step: 1,
  },
] as const;

type SettingKey = (typeof settings)[number]["key"];

const getSettingValue = (key: SettingKey): number => {
  switch (key) {
    case "textSpeed":
      return textSpeed.value;
    case "autoReadTime":
      return autoReadTime.value;
    case "dialogOpacity":
      return dialogOpacity.value;
    case "dialogTextSize":
      return dialogTextSize.value;
    case "uiTextSize":
      return uiTextSize.value;
  }
};

const updateSettingValue = (key: SettingKey, event: Event) => {
  const value = Number((event.target as HTMLInputElement).value);

  switch (key) {
    case "textSpeed":
      textSpeed.value = value;
      break;
    case "autoReadTime":
      autoReadTime.value = value;
      break;
    case "dialogOpacity":
      dialogOpacity.value = value;
      break;
    case "dialogTextSize":
      dialogTextSize.value = value;
      break;
    case "uiTextSize":
      uiTextSize.value = value;
      break;
  }
};

const langOptions = [
  { label: "简体中文", value: "zh-CN" },
  { label: "繁體中文", value: "zh-TW" },
  { label: "English", value: "en-US" },
  { label: "日本語", value: "ja-JP" },
];

const isLangOpen = ref(false);

const currentLangLabel = computed(
  () =>
    langOptions.find((o) => o.value === language.value)?.label || "选择语言",
);

const selectLang = (value: string) => {
  language.value = value;
  isLangOpen.value = false;
};

type ColorTarget = "ui" | "dialogBg" | "dialogText";

const currentTarget = ref<ColorTarget>("dialogBg");

const colors = ref<Record<ColorTarget, string>>({
  ui: "#1d4ed8",
  dialogBg: "#ffffff",
  dialogText: "#0f172a",
});

const targetList = [
  { key: "ui", label: "UI 主题色", desc: "按钮与界面强调色" },
  { key: "dialogBg", label: "对话框背景", desc: "对话内容区域背景" },
  { key: "dialogText", label: "对话框文字", desc: "对话内容文字颜色" },
] as const;

const hexToHsv = (hex: string) => {
  let r = 0,
    g = 0,
    b = 0;

  if (hex.length === 4) {
    r = parseInt(hex[1] + hex[1], 16);
    g = parseInt(hex[2] + hex[2], 16);
    b = parseInt(hex[3] + hex[3], 16);
  } else {
    r = parseInt(hex.slice(1, 3), 16);
    g = parseInt(hex.slice(3, 5), 16);
    b = parseInt(hex.slice(5, 7), 16);
  }

  r /= 255;
  g /= 255;
  b /= 255;

  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const d = max - min;

  let h = 0;
  const s = max === 0 ? 0 : d / max;
  const v = max;

  if (d !== 0) {
    switch (max) {
      case r:
        h = ((g - b) / d + (g < b ? 6 : 0)) / 6;
        break;
      case g:
        h = ((b - r) / d + 2) / 6;
        break;
      case b:
        h = ((r - g) / d + 4) / 6;
        break;
    }
  }

  return { h: h * 360, s: s * 100, v: v * 100 };
};

const hsvToHex = (h: number, s: number, v: number) => {
  s /= 100;
  v /= 100;

  const i = Math.floor(h / 60);
  const f = h / 60 - i;
  const p = v * (1 - s);
  const q = v * (1 - f * s);
  const t = v * (1 - (1 - f * s));

  let r = 0,
    g = 0,
    b = 0;

  switch (i % 6) {
    case 0:
      r = v;
      g = t;
      b = p;
      break;
    case 1:
      r = q;
      g = v;
      b = p;
      break;
    case 2:
      r = p;
      g = v;
      b = t;
      break;
    case 3:
      r = p;
      g = q;
      b = v;
      break;
    case 4:
      r = t;
      g = p;
      b = v;
      break;
    case 5:
      r = v;
      g = p;
      b = q;
      break;
  }

  const hex = (n: number) =>
    Math.round(n * 255)
      .toString(16)
      .padStart(2, "0");

  return `#${hex(r)}${hex(g)}${hex(b)}`;
};

const hsv = ref({ h: 220, s: 0, v: 100 });

const previewBg = computed(() => {
  const hex = colors.value.dialogBg;
  const r = parseInt(hex.slice(1, 3), 16);
  const g = parseInt(hex.slice(3, 5), 16);
  const b = parseInt(hex.slice(5, 7), 16);

  return `rgba(${r},${g},${b},${dialogOpacity.value / 100})`;
});

const canvasRef = ref<HTMLCanvasElement | null>(null);

let dragMode: "ring" | "triangle" | null = null;

watch(currentTarget, () => {
  hsv.value = hexToHsv(colors.value[currentTarget.value]);
  drawWheel();
});

watch(
  () => colors.value[currentTarget.value],
  (value) => {
    const next = hexToHsv(value);

    if (
      Math.abs(next.h - hsv.value.h) > 1 ||
      Math.abs(next.s - hsv.value.s) > 1 ||
      Math.abs(next.v - hsv.value.v) > 1
    ) {
      hsv.value = next;
      drawWheel();
    }
  },
);

const drawCursor = (
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  color: string,
) => {
  ctx.beginPath();
  ctx.arc(x, y, 12, 0, Math.PI * 2);
  ctx.fillStyle = color;
  ctx.fill();
  ctx.lineWidth = 4;
  ctx.strokeStyle = "#fff";
  ctx.stroke();
};

const drawWheel = () => {
  const canvas = canvasRef.value;
  const ctx = canvas?.getContext("2d");

  if (!canvas || !ctx) return;

  const size = canvas.width;
  const cx = size / 2;
  const cy = size / 2;

  const outerR = size / 2 - 20;
  const innerR = outerR - 40;
  const triR = innerR - 20;

  ctx.clearRect(0, 0, size, size);

  for (let i = 0; i < 360; i++) {
    const start = ((i - 0.5) * Math.PI) / 180;
    const end = ((i + 0.5) * Math.PI) / 180;

    ctx.beginPath();
    ctx.arc(cx, cy, outerR, start, end);
    ctx.arc(cx, cy, innerR, end, start, true);
    ctx.closePath();
    ctx.fillStyle = `hsl(${i},100%,50%)`;
    ctx.fill();
  }

  const top = [cx, cy - triR * 0.85];
  const left = [cx - triR * 0.75, cy + triR * 0.5];
  const right = [cx + triR * 0.75, cy + triR * 0.5];

  ctx.save();
  ctx.beginPath();
  ctx.moveTo(top[0], top[1]);
  ctx.lineTo(left[0], left[1]);
  ctx.lineTo(right[0], right[1]);
  ctx.closePath();
  ctx.clip();

  ctx.fillStyle = `hsl(${hsv.value.h},100%,50%)`;
  ctx.fillRect(0, 0, size, size);

  const gradient = ctx.createLinearGradient(
    left[0],
    left[1],
    right[0],
    right[1],
  );
  gradient.addColorStop(0, "rgba(0,0,0,0)");
  gradient.addColorStop(1, "#000");

  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, size, size);

  const white = ctx.createLinearGradient(top[0], top[1], top[0], left[1]);
  white.addColorStop(0, "#fff");
  white.addColorStop(1, "rgba(255,255,255,0)");

  ctx.fillStyle = white;
  ctx.fillRect(0, 0, size, size);
  ctx.restore();

  const angle = (hsv.value.h * Math.PI) / 180;
  const radius = (outerR + innerR) / 2;

  drawCursor(
    ctx,
    cx + Math.cos(angle) * radius,
    cy + Math.sin(angle) * radius,
    `hsl(${hsv.value.h},100%,50%)`,
  );

  const v = 1 - hsv.value.v / 100;
  const u = hsv.value.s / 100 - v;

  const tx = top[0] * (1 - u - v) + left[0] * u + right[0] * v;
  const ty = top[1] * (1 - u - v) + left[1] * u + right[1] * v;

  drawCursor(ctx, tx, ty, colors.value[currentTarget.value]);
};

const updateColorFromMouse = (e: MouseEvent) => {
  if (!dragMode) return;

  const canvas = canvasRef.value;
  if (!canvas) return;

  const rect = canvas.getBoundingClientRect();
  const x = ((e.clientX - rect.left) * canvas.width) / rect.width;
  const y = ((e.clientY - rect.top) * canvas.height) / rect.height;

  const size = canvas.width;
  const cx = size / 2;
  const cy = size / 2;

  const outerR = size / 2 - 20;
  const innerR = outerR - 40;
  const triR = innerR - 20;

  if (dragMode === "ring") {
    let angle = (Math.atan2(y - cy, x - cx) * 180) / Math.PI;
    if (angle < 0) angle += 360;
    hsv.value.h = angle;
  } else {
    const topX = cx;
    const topY = cy - triR * 0.85;
    const halfW = triR * 0.75;
    const bottomY = cy + triR * 0.5;

    let u = 0.5 * ((y - topY) / (bottomY - topY) - (x - topX) / halfW);
    let v = 0.5 * ((y - topY) / (bottomY - topY) + (x - topX) / halfW);

    u = Math.max(0, Math.min(1, u));
    v = Math.max(0, Math.min(1, v));

    if (u + v > 1) {
      const sum = u + v;
      u /= sum;
      v /= sum;
    }

    hsv.value.s = (u + v) * 100;
    hsv.value.v = (1 - v) * 100;
  }

  colors.value[currentTarget.value] = hsvToHex(
    hsv.value.h,
    hsv.value.s,
    hsv.value.v,
  );

  drawWheel();
};

const onMouseDown = (e: MouseEvent) => {
  const canvas = canvasRef.value;
  if (!canvas) return;

  const rect = canvas.getBoundingClientRect();
  const x = ((e.clientX - rect.left) * canvas.width) / rect.width;
  const y = ((e.clientY - rect.top) * canvas.height) / rect.height;

  const size = canvas.width;
  const cx = size / 2;
  const cy = size / 2;

  const outerR = size / 2 - 20;
  const innerR = outerR - 40;
  const distance = Math.hypot(x - cx, y - cy);

  if (distance >= innerR && distance <= outerR) {
    dragMode = "ring";
  } else if (distance < innerR) {
    dragMode = "triangle";
  } else {
    return;
  }

  updateColorFromMouse(e);

  window.addEventListener("mousemove", updateColorFromMouse);
  window.addEventListener("mouseup", onMouseUp);
};

const onMouseUp = () => {
  dragMode = null;
  window.removeEventListener("mousemove", updateColorFromMouse);
  window.removeEventListener("mouseup", onMouseUp);
};

const closeLang = () => {
  isLangOpen.value = false;
};

onMounted(() => {
  window.addEventListener("click", closeLang);
  nextTick(drawWheel);
});

onUnmounted(() => {
  window.removeEventListener("click", closeLang);
  onMouseUp();
});
</script>

<template>
  <div class="text-settings" :style="{ '--theme-color': colors.ui }">
    <header class="page-header">
      <div>
        <h1>文字设置</h1>
        <p>自定义阅读体验、界面文字与对话显示效果</p>
      </div>
      <span class="header-note">TEXT SETTINGS</span>
    </header>

    <section class="settings-card color-card">
      <div class="card-heading">
        <div>
          <h2>颜色设置</h2>
          <p>选择需要调整的颜色，再使用调色盘进行修改</p>
        </div>
        <span class="current-hex">{{
          colors[currentTarget].toUpperCase()
        }}</span>
      </div>

      <div class="color-targets">
        <button
          v-for="item in targetList"
          :key="item.key"
          class="color-target"
          :class="{ selected: currentTarget === item.key }"
          @click="currentTarget = item.key"
        >
          <span
            class="target-swatch"
            :style="{ background: colors[item.key] }"
          ></span>
          <span class="target-copy">
            <strong>{{ item.label }}</strong>
            <small>{{ item.desc }}</small>
          </span>
          <span class="target-value">{{ colors[item.key].toUpperCase() }}</span>
        </button>
      </div>

      <div class="color-workspace">
        <div class="picker-area">
          <span class="sub-heading">颜色选择器</span>
          <div class="wheel-container">
            <canvas
              ref="canvasRef"
              width="400"
              height="400"
              @mousedown.prevent="onMouseDown"
            ></canvas>
          </div>
          <p class="picker-tip">
            拖动色环选择色相，拖动内部区域调整饱和度与明度。
          </p>
        </div>

        <div class="preview-area">
          <div class="preview-heading">
            <div>
              <span class="sub-heading">LIVE PREVIEW</span>
              <h3>对话框预览</h3>
            </div>
            <span class="live-label">实时效果</span>
          </div>

          <div class="preview-stage">
            <div class="preview-dialog" :style="{ backgroundColor: previewBg }">
              <div class="preview-dialog-top">
                <span class="preview-avatar">V</span>
                <div>
                  <strong>VLG</strong>
                  <small>Visual Literature Gateway</small>
                </div>
                <span class="preview-more">•••</span>
              </div>

              <div
                class="preview-message"
                :style="{
                  color: colors.dialogText,
                  fontSize: dialogTextSize + 'px',
                }"
              >
                欢迎来到 Visual Literature Gateway。
                <br />
                在这里，自定义你的阅读体验。
              </div>

              <div class="preview-footer">
                <span>DEVELOPER · KESHESTUDIO</span>
                <button :style="{ background: colors.ui }">继续阅读</button>
              </div>
            </div>
          </div>
          <div class="preview-palette">
            <span><i :style="{ background: colors.ui }"></i>主题色</span>
            <span
              ><i :style="{ background: colors.dialogBg }"></i>对话背景</span
            >
            <span
              ><i :style="{ background: colors.dialogText }"></i>对话文字</span
            >
          </div>
        </div>
      </div>
    </section>

    <div class="settings-columns">
      <section class="settings-card">
        <div class="card-heading">
          <div>
            <h2>对话设置</h2>
            <p>调整文本播放速度、自动阅读与对话框显示</p>
          </div>
        </div>

        <div class="setting-list">
          <div
            v-for="item in settings.filter((item) => item.key !== 'uiTextSize')"
            :key="item.key"
            class="setting-item"
          >
            <div class="setting-top">
              <label>{{ item.label }}</label>
              <span class="setting-value">
                {{
                  item.key === "autoReadTime"
                    ? (autoReadTime / 1000).toFixed(1) + "s"
                    : item.key === "textSpeed"
                      ? textSpeed
                      : item.key === "dialogOpacity"
                        ? dialogOpacity + "%"
                        : dialogTextSize + "px"
                }}
              </span>
            </div>
            <input
              type="range"
              :min="item.min"
              :max="item.max"
              :step="item.step"
              :value="getSettingValue(item.key)"
              @input="updateSettingValue(item.key, $event)"
            />
            <div class="range-scale">
              <span>{{ item.min }}{{ item.unit }}</span>
              <span>{{ item.max }}{{ item.unit }}</span>
            </div>
          </div>
        </div>
      </section>
      
      <section class="settings-card">
        <div class="card-heading">
          <div>
            <h2>UI 设置</h2>
            <p>调整界面文字大小与显示语言</p>
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-top">
            <label>UI 文字大小</label>
            <span class="setting-value">{{ uiTextSize }}px</span>
          </div>
          <input
            type="range"
            min="12"
            max="24"
            step="1"
            :value="uiTextSize"
            @input="updateSettingValue('uiTextSize', $event)"
          />
          <div class="range-scale">
            <span>12px</span>
            <span>24px</span>
          </div>
        </div>

        <div class="setting-item language-item">
          <div class="setting-top">
            <label>界面语言</label>
            <span class="setting-value">LANGUAGE</span>
          </div>
          <div
            class="language-select"
            :class="{ active: isLangOpen }"
            @click.stop="isLangOpen = !isLangOpen"
          >
            <span>{{ currentLangLabel }}</span>
            <span class="select-arrow">⌄</span>
            <transition name="dropdown">
              <ul v-if="isLangOpen" class="language-options">
                <li
                  v-for="item in langOptions"
                  :key="item.value"
                  :class="{ selected: language === item.value }"
                  @click.stop="selectLang(item.value)"
                >
                  {{ item.label }}
                  <span v-if="language === item.value">✓</span>
                </li>
              </ul>
            </transition>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
<style lang="scss" scoped>
.text-settings {
  --primary: var(--theme-color, #1d4ed8);
  --primary-soft: #eff6ff;
  --primary-line: #bfdbfe;
  --ink: #0f172a;
  --muted: #64748b;

  display: flex;
  flex-direction: column;
  gap: 1.25em;
  width: 100%;
  min-width: 0;
  color: var(--ink);
  font-size: 14px;
  box-sizing: border-box;

  * {
    box-sizing: border-box;
  }

  button,
  input {
    font: inherit;
  }
}

.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1em;
  padding: 0.2em 0;

  h1 {
    margin: 0;
    color: var(--primary);
    font-size: 1.55em;
    font-weight: 800;
    letter-spacing: 0.02em;
  }

  p {
    margin: 0.35em 0 0;
    color: var(--muted);
    font-size: 0.85em;
  }
}

.header-note {
  padding: 0.45em 0.7em;
  border-radius: 0.45em;
  background: var(--primary-soft);
  color: var(--primary);
  font-size: 0.68em;
  font-weight: 800;
  letter-spacing: 0.06em;
}

.settings-card {
  min-width: 0;
  padding: 1.2em;
  border: 1px solid var(--primary-line);
  border-radius: 0.9em;
  background: rgba(255, 255, 255, 0.72);
  box-shadow: 0 2px 12px rgba(15, 23, 42, 0.035);
}

.card-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1em;
  margin-bottom: 1em;
  padding-bottom: 0.75em;
  border-bottom: 1px solid var(--primary-line);

  h2 {
    margin: 0;
    color: #3b82f6;
    font-size: 1.08em;
    font-weight: 750;
  }

  p {
    margin: 0.25em 0 0;
    color: var(--muted);
    font-size: 0.76em;
  }
}

.current-hex {
  padding: 0.4em 0.65em;
  border-radius: 0.45em;
  background: var(--primary-soft);
  color: var(--primary);
  font-family: monospace;
  font-size: 0.8em;
  font-weight: 750;
}

.color-targets {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.7em;
  margin-bottom: 1.2em;
}

.color-target {
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.65em;
  padding: 0.75em;
  border: 1px solid #e2e8f0;
  border-radius: 0.7em;
  background: #fff;
  color: var(--ink);
  text-align: left;
  cursor: pointer;
  transition:
    border-color 0.18s,
    background 0.18s;

  &:hover {
    border-color: #93c5fd;
    background: #f8fbff;
  }

  &.selected {
    border-color: var(--primary);
    background: var(--primary-soft);
  }
}

.target-swatch {
  width: 1.8em;
  height: 1.8em;
  flex: 0 0 auto;
  border: 1px solid rgba(15, 23, 42, 0.12);
  border-radius: 0.45em;
}

.target-copy {
  flex: 1;
  min-width: 0;

  strong,
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    font-size: 0.8em;
    font-weight: 700;
  }

  small {
    margin-top: 0.2em;
    color: var(--muted);
    font-size: 0.66em;
  }
}

.target-value {
  color: var(--muted);
  font-family: monospace;
  font-size: 0.68em;
  white-space: nowrap;
}

.color-workspace {
  display: grid;
  grid-template-columns: minmax(220px, 0.72fr) minmax(0, 1.6fr);
  gap: 1.25em;
  align-items: stretch;
}

.picker-area,
.preview-area {
  min-width: 0;
}

.wheel-container {
  width: min(100%, 250px);
  aspect-ratio: 1;
  margin: 0 auto;
  padding: 0.35em;
  border: 1px solid #e2e8f0;
  border-radius: 50%;
  background: #f8fafc;

  canvas {
    display: block;
    width: 100%;
    height: 100%;
    cursor: crosshair;
    touch-action: none;
  }
}

.picker-tip {
  max-width: 270px;
  margin: 0.7em auto 0;
  color: var(--muted);
  font-size: 0.68em;
  line-height: 1.6;
  text-align: center;
}

.preview-area {
  padding: 1em;
  border: 1px solid #dbeafe;
  border-radius: 0.75em;
  background: #f8fbff;
}

.preview-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5em;
  margin-bottom: 0.8em;

  h3 {
    margin: 0;
    font-size: 0.92em;
    font-weight: 800;
  }
}

.live-label {
  color: #16a34a;
  font-size: 0.7em;
  font-weight: 750;
}

.preview-stage {
  display: flex;
  align-items: center;
  padding: 0.7em;
  border-radius: 0.65em;
  background-color: #e2e8f0;
  background-image:
    linear-gradient(45deg, #cbd5e1 25%, transparent 25%),
    linear-gradient(-45deg, #cbd5e1 25%, transparent 25%),
    linear-gradient(45deg, transparent 75%, #cbd5e1 75%),
    linear-gradient(-45deg, transparent 75%, #cbd5e1 75%);
  background-size: 16px 16px;
  background-position:
    0 0,
    0 8px,
    8px -8px,
    -8px 0;
}

.preview-dialog {
  width: 100%;
  min-height: 185px;
  padding: 1em;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 1em;
  border: 1px solid rgba(0, 0, 0, 0.1);
  border-radius: 0.7em;
  box-shadow: 0 6px 20px rgba(15, 23, 42, 0.08);
  transition: background-color 0.2s;
}

.preview-dialog-top {
  display: flex;
  align-items: center;
  gap: 0.6em;

  strong,
  small {
    display: block;
  }

  strong {
    font-size: 0.8em;
  }

  small {
    margin-top: 0.15em;
    font-size: 0.62em;
    opacity: 0.6;
  }
}

.preview-avatar {
  width: 2em;
  height: 2em;
  display: grid;
  place-items: center;
  flex: 0 0 auto;
  border-radius: 0.5em;
  background: var(--primary);
  color: #fff;
  font-weight: 900;
}

.preview-more {
  margin-left: auto;
  opacity: 0.5;
}

.preview-message {
  font-weight: 650;
  line-height: 1.8;
  word-break: break-word;
}

.preview-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5em;

  span {
    font-size: 0.58em;
    font-weight: 750;
    opacity: 0.55;
  }

  button {
    padding: 0.5em 0.8em;
    border: 0;
    border-radius: 0.4em;
    color: #fff;
    font-size: 0.7em;
    font-weight: 750;
  }
}

.preview-palette {
  display: flex;
  flex-wrap: wrap;
  gap: 1em;
  margin-top: 0.75em;

  span {
    display: inline-flex;
    align-items: center;
    gap: 0.35em;
    color: var(--muted);
    font-size: 0.68em;
  }

  i {
    width: 0.75em;
    height: 0.75em;
    border: 1px solid #cbd5e1;
    border-radius: 50%;
  }
}

.settings-columns {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.25em;
}

.setting-list {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  column-gap: 1.5em;
}

.setting-item {
  min-width: 0;
  padding: 0.8em 0;
  border-bottom: 1px dashed rgba(15, 23, 42, 0.1);
}

.setting-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8em;
  margin-bottom: 0.65em;

  label {
    color: var(--ink);
    font-size: 0.85em;
    font-weight: 650;
  }
}

.setting-value {
  color: var(--primary);
  font-family: monospace;
  font-size: 0.8em;
  font-weight: 750;
  white-space: nowrap;
}

.range-scale {
  display: flex;
  justify-content: space-between;
  margin-top: 0.3em;
  color: #94a3b8;
  font-size: 0.66em;
}

.language-item {
  border-bottom: 0;
}

.language-select {
  position: relative;
  min-height: 2.55em;
  padding: 0 0.8em;
  display: flex;
  align-items: center;
  justify-content: space-between;
  border: 1px solid #dbeafe;
  border-radius: 0.6em;
  background: #fff;
  color: var(--ink);
  cursor: pointer;
  font-size: 0.84em;
  transition:
    border-color 0.18s,
    background 0.18s;

  &:hover,
  &.active {
    border-color: var(--primary);
    background: #f8fbff;
  }
}

.select-arrow {
  color: var(--primary);
  font-size: 1.15em;
}

.language-options {
  position: absolute;
  top: calc(100% + 0.35em);
  left: 0;
  z-index: 20;
  width: 100%;
  padding: 0.3em;
  margin: 0;
  list-style: none;
  border: 1px solid #dbeafe;
  border-radius: 0.65em;
  background: #fff;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.12);

  li {
    display: flex;
    justify-content: space-between;
    padding: 0.65em 0.75em;
    border-radius: 0.4em;
    cursor: pointer;
    font-size: 0.82em;

    &:hover,
    &.selected {
      color: var(--primary);
      background: var(--primary-soft);
    }
  }
}

.dropdown-enter-active,
.dropdown-leave-active {
  transition:
    opacity 0.15s,
    transform 0.15s;
}

.dropdown-enter-from,
.dropdown-leave-to {
  opacity: 0;
  transform: translateY(-5px);
}
</style>