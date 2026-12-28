export interface TypewriterOptions {
  speed: number;
  onUpdate: (text: string) => void;
  onDone?: () => void;
}

export interface TypewriterHandle {
  stop: () => void;
}

/**
 * 文本速度 10 ~ 100 映射为逐字间隔 91ms ~ 8ms。
 */
export function speedToInterval(speed: number): number {
  const clamped = Math.min(100, Math.max(10, speed));
  return Math.max(6, Math.round(100 - clamped * 0.92));
}

/**
 * 按设置中的文本速度逐字显示文本。
 */
export function typeText(
  text: string,
  options: TypewriterOptions,
): TypewriterHandle {
  let index = 0;
  let timer: ReturnType<typeof setInterval> | undefined;
  let stopped = false;

  options.onUpdate("");

  timer = setInterval(() => {
    if (stopped) return;

    index += 1;
    options.onUpdate(text.slice(0, index));

    if (index >= text.length) {
      if (timer !== undefined) clearInterval(timer);
      timer = undefined;
      options.onDone?.();
    }
  }, speedToInterval(options.speed));

  return {
    stop() {
      stopped = true;
      if (timer !== undefined) clearInterval(timer);
      timer = undefined;
    },
  };
}
