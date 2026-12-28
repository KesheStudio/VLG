import type { StoryMain, StoryUnit } from "@/types/story";

export interface StoryResources {
  /** 图片 / 视频等需要转 Blob URL 的资源 */
  media: string[];
  /** 背景音乐 */
  bgm: string[];
  /** 特效音 */
  sfx: string[];
}

/**
 * 收集整份剧本引用到的资源，用于进入章节前一次性预加载，
 * 避免演出过程中切背景、换立绘时出现空档或闪烁。
 */
export function collectStoryResources(main: StoryMain): StoryResources {
  const media = new Set<string>();
  const bgm = new Set<string>();
  const sfx = new Set<string>();

  const addMedia = (value: unknown): void => {
    if (typeof value === "string" && value.trim() !== "") media.add(value);
  };

  addMedia(main?.init?.background?.image);
  addMedia(main?.init?.character);
  if (typeof main?.init?.background?.audio === "string") {
    bgm.add(main.init.background.audio);
  }

  const visit = (units: StoryUnit[] | undefined): void => {
    if (!Array.isArray(units)) return;

    for (const unit of units) {
      if (!unit || typeof unit !== "object") continue;

      visit(unit.per);
      visit(unit.suffix);

      switch (unit.types) {
        case "upBackground":
        case "video":
          addMedia(unit.target);
          break;
        case "showCharacter":
        case "changeCharacter":
        case "pip":
        case "mask":
          if (Array.isArray(unit.images)) unit.images.forEach(addMedia);
          break;
        case "upAudio":
          if (typeof unit.target === "string" && unit.target.trim() !== "") {
            bgm.add(unit.target);
          }
          break;
        case "sfx":
          if (typeof unit.target === "string" && unit.target.trim() !== "") {
            sfx.add(unit.target);
          }
          break;
        default:
          break;
      }

      // 对话单元内联的角色数据块：表情立绘同样需要预加载
      if (Array.isArray(unit.character?.imageList)) {
        unit.character.imageList.forEach(addMedia);
      }
    }
  };

  visit(main?.MainStoryline);
  for (const branch of main?.branchQueue ?? []) visit(branch.storyline);
  for (const quest of main?.ConditionalSideQuest ?? []) visit(quest.storyline);

  return {
    media: [...media],
    bgm: [...bgm],
    sfx: [...sfx],
  };
}
