import { invoke } from "@tauri-apps/api/core";
import { BlobUrl } from "@/utils/blobUrl";
import { type MimeType, mimeFromPath } from "@/types/mime";

export interface ReadOptions {
  path: string;
  requiresDecrypt?: boolean;
}

export class FileAPI {
  static async read(path: string, requiresDecrypt = true): Promise<ArrayBuffer> {
    return invoke<ArrayBuffer>("read", { path, requiresDecrypt });
  }

  static async readJson<T = unknown>(path: string): Promise<T> {
    return invoke<T>("read_json", { path });
  }

  /** 读取加密目录下的 JSON（如 `text/*`），先解密再解析 */
  static async readJsonEncrypted<T = unknown>(path: string): Promise<T> {
    const buf = await this.read(path);
    return JSON.parse(new TextDecoder().decode(buf)) as T;
  }

  static async readAsBlobUrl(
    path: string,
    mime?: MimeType,
    requiresDecrypt = true,
  ): Promise<BlobUrl> {
    const buf = await this.read(path, requiresDecrypt);
    return new BlobUrl(buf, mime ?? mimeFromPath(path));
  }

  static async readRjs(path: string, jsonDecrypt = false): Promise<string> {
    return invoke<string>("read_rjs", { path, jsonDecrypt });
  }

  static async readRjsAs<T>(path: string, jsonDecrypt = false): Promise<T> {
    const jsonStr = await this.readRjs(path, jsonDecrypt);
    return JSON.parse(jsonStr) as T;
  }

  static async write(
    path: string,
    data: ArrayBuffer | Uint8Array,
  ): Promise<void> {
    const bytes = data instanceof Uint8Array ? data : new Uint8Array(data);
    return invoke<void>("write", { path, data: Array.from(bytes) });
  }

  static async writeJson<T>(path: string, data: T): Promise<void> {
    return invoke<void>("write_json", { path, data });
  }
}