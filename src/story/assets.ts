import { FileAPI } from "@/utils/fileAPI";
import type { BlobUrl } from "@/utils/blobUrl";

interface CachedAsset {
  url: string;
  handle: BlobUrl;
}

/**
 * 剧本资源缓存：把加密资源读取并解密后转成 Blob URL，同一路径只读一次。
 * 剧本切换背景、立绘、画中画、遮罩与视频都复用这里的缓存。
 */
export class StoryAssets {
  private readonly cached = new Map<string, CachedAsset>();
  private readonly pending = new Map<string, Promise<string>>();

  public async url(path: string): Promise<string> {
    const hit = this.cached.get(path);
    if (hit) return hit.url;

    const running = this.pending.get(path);
    if (running) return running;

    const task = FileAPI.readAsBlobUrl(path)
      .then((handle) => {
        this.cached.set(path, { url: handle.url, handle });
        return handle.url;
      })
      .finally(() => {
        this.pending.delete(path);
      });

    this.pending.set(path, task);
    return task;
  }

  /** 逐个加载，单个失败只记录日志，不影响整段演出 */
  public async urlList(paths: string[]): Promise<string[]> {
    const urls: string[] = [];
    for (const path of paths) {
      try {
        urls.push(await this.url(path));
      } catch (error) {
        console.error(`[Story] 资源加载失败: ${path}`, error);
      }
    }
    return urls;
  }

  /**
   * 只保留指定路径的缓存，其余释放。
   * 用于章节切换：后续章节（含支线）还会用到的资源继续复用，不再使用的才丢弃。
   */
  public retain(paths: string[]): void {
    const keep = new Set(paths);
    for (const [path, asset] of [...this.cached.entries()]) {
      if (keep.has(path)) continue;
      asset.handle.revoke();
      this.cached.delete(path);
    }
  }

  public clear(): void {
    for (const asset of this.cached.values()) asset.handle.revoke();
    this.cached.clear();
    this.pending.clear();
  }
}
