<script lang="ts" setup>
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { hexToHsv, hsvToHex, normalizeHex } from "@/utils/color";

const props = defineProps<{
  modelValue: string;
  disabled?: boolean;
}>();

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
}>();

const containerRef = ref<HTMLDivElement | null>(null);
const canvasRef = ref<HTMLCanvasElement | null>(null);

let observer: ResizeObserver | undefined;
let dragMode: "ring" | "triangle" | null = null;
let size = 0;
let hsv = hexToHsv(props.modelValue);

const clamp01 = (value: number) => Math.min(1, Math.max(0, value));

const geometry = () => {
  const outerRadius = size / 2 - Math.max(6, size * 0.025);
  const ringWidth = Math.max(14, size * 0.11);
  const innerRadius = outerRadius - ringWidth;
  const triangleRadius = Math.max(innerRadius - Math.max(8, size * 0.07), size * 0.1);
  return { outerRadius, innerRadius, triangleRadius };
};

const drawCursor = (
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  color: string,
) => {
  ctx.beginPath();
  ctx.arc(x, y, Math.max(7, size * 0.032), 0, Math.PI * 2);
  ctx.fillStyle = color;
  ctx.fill();
  ctx.lineWidth = Math.max(2, size * 0.014);
  ctx.strokeStyle = "#fff";
  ctx.stroke();
};

const draw = () => {
  const canvas = canvasRef.value;
  const ctx = canvas?.getContext("2d");
  if (!canvas || !ctx || size <= 0) return;

  const dpr = canvas.width / size;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, size, size);

  const center = size / 2;
  const { outerRadius, innerRadius, triangleRadius } = geometry();

  for (let degree = 0; degree < 360; degree++) {
    const start = ((degree - 0.5) * Math.PI) / 180;
    const end = ((degree + 0.5) * Math.PI) / 180;

    ctx.beginPath();
    ctx.arc(center, center, outerRadius, start, end);
    ctx.arc(center, center, innerRadius, end, start, true);
    ctx.closePath();
    ctx.fillStyle = `hsl(${degree},100%,50%)`;
    ctx.fill();
  }

  const top: [number, number] = [center, center - triangleRadius * 0.85];
  const left: [number, number] = [
    center - triangleRadius * 0.75,
    center + triangleRadius * 0.5,
  ];
  const right: [number, number] = [
    center + triangleRadius * 0.75,
    center + triangleRadius * 0.5,
  ];

  ctx.save();
  ctx.beginPath();
  ctx.moveTo(top[0], top[1]);
  ctx.lineTo(left[0], left[1]);
  ctx.lineTo(right[0], right[1]);
  ctx.closePath();
  ctx.clip();

  ctx.fillStyle = `hsl(${hsv.h},100%,50%)`;
  ctx.fillRect(0, 0, size, size);

  const dark = ctx.createLinearGradient(left[0], left[1], right[0], right[1]);
  dark.addColorStop(0, "rgba(0,0,0,0)");
  dark.addColorStop(1, "#000");
  ctx.fillStyle = dark;
  ctx.fillRect(0, 0, size, size);

  const white = ctx.createLinearGradient(top[0], top[1], top[0], left[1]);
  white.addColorStop(0, "#fff");
  white.addColorStop(1, "rgba(255,255,255,0)");
  ctx.fillStyle = white;
  ctx.fillRect(0, 0, size, size);
  ctx.restore();

  const angle = (hsv.h * Math.PI) / 180;
  const hueRadius = (outerRadius + innerRadius) / 2;
  drawCursor(
    ctx,
    center + Math.cos(angle) * hueRadius,
    center + Math.sin(angle) * hueRadius,
    `hsl(${hsv.h},100%,50%)`,
  );

  const bottomWeight = 1 - hsv.v / 100;
  const leftWeight = hsv.s / 100 - bottomWeight;
  const topWeight = 1 - leftWeight - bottomWeight;
  const cursorX =
    top[0] * topWeight + left[0] * leftWeight + right[0] * bottomWeight;
  const cursorY =
    top[1] * topWeight + left[1] * leftWeight + right[1] * bottomWeight;

  drawCursor(ctx, cursorX, cursorY, hsvToHex(hsv.h, hsv.s, hsv.v));
};

const resize = () => {
  const container = containerRef.value;
  const canvas = canvasRef.value;
  if (!container || !canvas) return;

  const rect = container.getBoundingClientRect();
  const next = Math.max(1, Math.round(rect.width));
  const dpr = Math.min(window.devicePixelRatio || 1, 3);
  const width = Math.round(next * dpr);

  if (canvas.width !== width || canvas.height !== width || size !== next) {
    size = next;
    canvas.width = width;
    canvas.height = width;
  }

  draw();
};

const localPoint = (event: PointerEvent) => {
  const canvas = canvasRef.value;
  if (!canvas || size <= 0) return null;

  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return null;

  return {
    x: ((event.clientX - rect.left) * size) / rect.width,
    y: ((event.clientY - rect.top) * size) / rect.height,
  };
};

const applyPoint = (x: number, y: number) => {
  const center = size / 2;

  if (dragMode === "ring") {
    let angle = (Math.atan2(y - center, x - center) * 180) / Math.PI;
    if (angle < 0) angle += 360;
    hsv = { ...hsv, h: angle };
  } else if (dragMode === "triangle") {
    const { triangleRadius } = geometry();
    const topY = center - triangleRadius * 0.85;
    const bottomY = center + triangleRadius * 0.5;
    const halfWidth = triangleRadius * 0.75;

    let leftWeight =
      0.5 * ((y - topY) / (bottomY - topY) - (x - center) / halfWidth);
    let bottomWeight =
      0.5 * ((y - topY) / (bottomY - topY) + (x - center) / halfWidth);

    leftWeight = clamp01(leftWeight);
    bottomWeight = clamp01(bottomWeight);

    if (leftWeight + bottomWeight > 1) {
      const total = leftWeight + bottomWeight;
      leftWeight /= total;
      bottomWeight /= total;
    }

    hsv = {
      h: hsv.h,
      s: (leftWeight + bottomWeight) * 100,
      v: (1 - bottomWeight) * 100,
    };
  } else {
    return;
  }

  emit("update:modelValue", hsvToHex(hsv.h, hsv.s, hsv.v));
  draw();
};

const onPointerDown = (event: PointerEvent) => {
  if (props.disabled) return;

  const point = localPoint(event);
  if (!point) return;

  const center = size / 2;
  const { outerRadius, innerRadius } = geometry();
  const distance = Math.hypot(point.x - center, point.y - center);

  if (distance >= innerRadius && distance <= outerRadius + 8) {
    dragMode = "ring";
  } else if (distance < innerRadius) {
    dragMode = "triangle";
  } else {
    return;
  }

  canvasRef.value?.setPointerCapture(event.pointerId);
  applyPoint(point.x, point.y);
};

const onPointerMove = (event: PointerEvent) => {
  if (!dragMode) return;
  const point = localPoint(event);
  if (!point) return;
  applyPoint(point.x, point.y);
};

const onPointerUp = (event: PointerEvent) => {
  dragMode = null;
  const canvas = canvasRef.value;
  if (canvas?.hasPointerCapture(event.pointerId)) {
    canvas.releasePointerCapture(event.pointerId);
  }
};

watch(
  () => props.modelValue,
  (value) => {
    if (dragMode) return;
    const next = normalizeHex(value);
    if (next === hsvToHex(hsv.h, hsv.s, hsv.v)) return;
    hsv = hexToHsv(next);
    draw();
  },
);

onMounted(() => {
  const container = containerRef.value;
  if (container) {
    observer = new ResizeObserver(resize);
    observer.observe(container);
  }
  window.addEventListener("resize", resize);
  requestAnimationFrame(resize);
});

onBeforeUnmount(() => {
  observer?.disconnect();
  observer = undefined;
  window.removeEventListener("resize", resize);
});
</script>

<template>
  <div ref="containerRef" class="color-wheel">
    <canvas
      ref="canvasRef"
      @pointerdown.prevent="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="onPointerUp"
    ></canvas>
  </div>
</template>

<style lang="scss" scoped>
.color-wheel {
  width: 100%;
  aspect-ratio: 1;
  user-select: none;
  touch-action: none;

  canvas {
    display: block;
    width: 100%;
    height: 100%;
    cursor: crosshair;
  }
}
</style>
