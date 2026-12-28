import { AudioPlayer } from "@/utils/audioPlayer";

export interface StoryBgmOptions {
  isPlay: boolean;
  isFadePlay: boolean;
  fadeTime?: number;
  volume?: number;
}

type StartFunc = "play" | "fade";
type EndFunc = "stop" | "fade";

function normalizeStart(value?: string): StartFunc {
  return String(value ?? "").trim().toLowerCase() === "fade" ? "fade" : "play";
}

function normalizeEnd(value?: string): EndFunc {
  return String(value ?? "").trim().toLowerCase() === "stop" ? "stop" : "fade";
}

/**
 * 背景音乐调度：负责切换 BGM 并落实 `startFunc` / `endFunc`。
 *
 * 约定（设计文档 6.2 `upAudio`）：
 * - `startFunc` 决定新曲目如何进场（`play` 直接播放 / `fade` 淡入）；
 * - `endFunc` 被记录为当前曲目的收尾方式，在该曲目被替换时生效（`stop` 直接停止 / `fade` 淡出）。
 *
 * 这样 `per` 里的 `upAudio { startFunc = "fade", endFunc = "fade" }` 会淡入新曲，
 * 随后的 `upAudio { startFunc = "play", endFunc = "stop" }` 会先淡出旧曲、再立即播放新曲。
 */
export class StoryBgm {
  private current = "";
  private endFunc: EndFunc = "fade";
  /** suspend 时记住的曲目，供 restore 恢复 */
  private suspended = "";

  public constructor(private readonly options: () => StoryBgmOptions) {}

  public get path(): string {
    return this.current;
  }

  public async switchTo(
    target: string,
    startFunc?: string,
    endFunc?: string,
  ): Promise<void> {
    if (!target) return;

    if (target === this.current) {
      this.endFunc = normalizeEnd(endFunc);
      return;
    }

    await this.stop();
    this.current = target;
    this.endFunc = normalizeEnd(endFunc);

    const options = this.options();
    if (!options.isPlay) {
      console.info(`[Story] 背景音乐已在设置中关闭，跳过播放: ${target}`);
      return;
    }

    const fadeTime = Math.max(0, Math.round(options.fadeTime ?? 1500));
    const volume = options.volume ?? 1;

    try {
      if (normalizeStart(startFunc) === "fade" && options.isFadePlay && fadeTime > 0) {
        await AudioPlayer.bgm.fadePlay(target, fadeTime, {
          startingVolume: 0,
          targetVolume: volume,
        });
      } else {
        await AudioPlayer.bgm.setVolume(volume);
        await AudioPlayer.bgm.play(target);
      }
      console.info(`[Story] 背景音乐 -> ${target}`);
    } catch (error) {
      console.error(`[Story] 背景音乐播放失败: ${target}`, error);
    }
  }

  public async stop(): Promise<void> {
    if (!this.current) return;

    const options = this.options();
    const fadeTime = Math.max(0, Math.round(options.fadeTime ?? 1500));
    try {
      if (this.endFunc === "fade" && options.isFadePlay && fadeTime > 0) {
        await AudioPlayer.bgm.fadeOutStop(fadeTime, options.volume ?? 1);
      } else {
        await AudioPlayer.bgm.stop();
      }
    } catch (error) {
      console.error("[Story] 背景音乐停止失败", error);
    }
    this.current = "";
  }

  /** 临时离开（设置页等）：停止播放但记住曲目，返回后原样恢复 */
  public async suspend(): Promise<void> {
    this.suspended = this.current;
    try {
      await AudioPlayer.bgm.stop();
    } catch (error) {
      console.error("[Story] 背景音乐暂停失败", error);
    }
  }

  /** 恢复被 suspend 暂停的曲目 */
  public async restore(): Promise<void> {
    const target = this.suspended || this.current;
    this.suspended = "";
    if (!target) return;

    const options = this.options();
    if (!options.isPlay) return;

    try {
      await AudioPlayer.bgm.setVolume(options.volume ?? 1);
      await AudioPlayer.bgm.play(target);
      this.current = target;
    } catch (error) {
      console.error("[Story] 背景音乐恢复失败", error);
    }
  }

  public async reset(): Promise<void> {
    await this.stop();
    this.current = "";
    this.suspended = "";
    this.endFunc = "fade";
  }

  /** 离开章节时立即静音，避免和标题画面的音乐叠加 */
  public async stopNow(): Promise<void> {
    this.current = "";
    this.suspended = "";
    this.endFunc = "fade";
    try {
      await AudioPlayer.bgm.stop();
    } catch (error) {
      console.error("[Story] 背景音乐立即停止失败", error);
    }
  }
}
