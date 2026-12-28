/**
 * 对话框点击推进入口的共享注册点。
 * 对话框内部把「补完打字 / 推进下一句」的完整逻辑注册进来，
 * 画面其他区域点击时复用同一套逻辑，避免两处行为不一致。
 */
let handler: (() => void) | undefined;

export function setDialogueClickHandler(fn?: () => void): void {
  handler = fn;
}

export function triggerDialogueClick(): void {
  handler?.();
}
