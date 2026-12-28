# Story System Design Document V1.1.0

> 每一个行为为一个**单元事件**
> 单元内按照特定的规则可进行**嵌套**

本版以当前工作区源码为唯一事实来源，对 V1.0.0 的字段名、分线挂载方式、单元字段与实现状态逐项核对后重写。文档中的“现状”均可在源码或资源文件中直接验证，出处见附录 A；尚未落地的设计项统一标记 `*`。

## 文档信息

| 项目 | 内容 |
| --- | --- |
| 文档版本 | V1.1.0 |
| 上一版本 | V1.0.0（提交 `3ad01be`，2026-12-17） |
| 最后核对日期 | 2026-12-28 |
| 适用范围 | VLG 剧本系统：RJS 剧本数据格式、装载链路、演出语义、存档与条件分支 |
| 事实来源 | 当前工作区源码与 `res-dev/` 资源（见附录 A） |
| 实现状态 | RJS 数据层与音频后端可用；演出调度、存档读写、分支与条件支线尚未实现 |

状态标记说明：

| 标记 | 含义 |
| --- | --- |
| 已实现 | 当前源码中可运行、可验证的能力 |
| 样例数据 | 只在 `res-dev/level/` 的样例剧本中出现，前端尚未消费 |
| 未实现 | 仅有设计描述，源码中没有对应实现 |
| 拟定 `*` | 本版为补全设计而新增的字段名/类型名，源码尚未实现，落地时可调整 |

## 1. 术语与总体模型

| 术语 | 含义 |
| --- | --- |
| 单元事件 | 一次可执行的最小演出单位。单元对象用 `types` 标识类型，其余字段是该类型的参数 |
| 单元嵌套 | 单元通过 `per`（前置子单元列表）与 `suffix`（后置子单元列表）携带子单元，子单元本身仍是单元事件 |
| 入口文件 | 交给 `FileAPI.readRjs` 的 `.rjs` 文件，必须导出对象 `main` |
| 主线 | 入口文件 `main.MainStoryline` 数组，按顺序播放 |
| 支线 | 可被主线跳转进入、播放完返回主线的单元序列 |
| 条件支线 | 主线被标记为 END 后，按存档进度决定是否进入的支线 |
| 跳回点 | 支线或跳转结束后回到主线的位置标识 |
| END | 当前章节结束标记 |
| Next | 当前单元结束后推进到下一单元的动作，可被单元自身改写为跳转 |
| 角色数据块 | 描述角色的对象（`name`、`lastName`、`imageList`），可在 RJS 间 `export` / `import` |
| 效果器 | `startFunc` / `endFunc` 的取值，表示进入或收尾时播放的过渡效果 |

总体模型：

```text
入口 RJS： export main { init = { ... }, MainStoryline = [ 单元, 单元, ... ] }
                                              │
                        ┌─────────────────────┴─────────────────────┐
                        │ 单元                                       │
                        │   types     单元类型标识                    │
                        │   per[]     进入前执行的子单元              │
                        │   ...       该类型的其余参数                │
                        │   suffix[]  结束后执行的子单元              │
                        └───────────────────────────────────────────┘
```

关键约束：**剧本数据必须从入口的 `main` 对象可达**。解析器只返回入口模块的 `main`（`src-tauri/src/utils/rjs/mod.rs` 的 `parse_resource`），其它 `export` 只参与求值，不会出现在返回结果里。

## 2. 系统分层与实现现状

| 层 | 文件 | 现状 |
| --- | --- | --- |
| RJS 词法 | `src-tauri/src/utils/rjs/lexer.rs` | 已实现：注释、字符串、数字、标识符、操作符 |
| RJS 语法 | `src-tauri/src/utils/rjs/syntax.rs` | 已实现：import/type/func/export、对象/数组、if/else、for、函数调用 |
| RJS 求值 | `src-tauri/src/utils/rjs/eval.rs` | 已实现：加载期求值、类型校验、作用域与可见性 |
| RJS 解析入口 | `src-tauri/src/utils/rjs/parser.rs`、`mod.rs` | 已实现：import 递归、循环导入检测、入口路径规范化 |
| 资源读取/解密 | `src-tauri/src/utils/crypto/FileAPI.rs` | 已实现：路径校验、符号链接拒绝、AES-256-GCM 解密 |
| IPC 命令 | `src-tauri/src/invoke/file.rs` | 已实现：`read`、`read_json`、`read_rjs`、`write`、`write_json` |
| 前端读取入口 | `src/utils/fileAPI.ts` | 已实现：`readRjs` / `readRjsAs` |
| 剧本样例 | `res-dev/level/` | 可解析样例：`partOne/level1.rjs`（完整单元）、`partOne/test.rjs`（最小）、`character/Murasame.rjs`（角色） |
| 关卡选择数据 | `res-dev/level/levelSelect.rjs` | 不可解析（同时混用 JSON 与 RJS，见 5.2） |
| 演出调度 | 无 | 未实现：没有单元执行器、Next、分支、立绘与转场 |
| 对话框 | `src/components/DialogueBox.vue` | 已实现打字机、点击/滚轮/按键推进、自动播放；但使用硬编码的两行示例，未接 RJS |
| 游戏画面 | `src/views/GameView.vue` | 占位：只显示来自 KV 的背景图与对话框，无角色层与菜单实现 |
| 关卡选择组件 | `src/components/LevelSelect.vue` | 空组件 |
| 存档 | `res-dev/saves/*.json`、`config/user.json` | 仅模板数据；无存档业务读写（通用 `read` / `write` 命令已就绪） |

结论：当前可验证的完整链路只有“加密 RJS 剧本 → 后端解析求值 → 前端得到 JSON 对象”。从 JSON 到实际演出的部分尚未开始实现。

## 3. 分线设计

### 3.1 主线

- 主线是入口文件 `main` 对象中的 `MainStoryline` 数组；注意实际字段名是大写开头的 `MainStoryline`，V1.0.0 中写的 `mainStoryline` 与源码不符。
- 入口文件必须 `export main { ... }`，且 `main` 必须是对象，否则解析失败：``RJS entry '...' must export `main` `` / ``RJS entry '...' export `main` must be an object``。
- 主线不需要显式 ID。V1.0.0 的“主线 ID 固定为 0”在当前源码中没有对应实现；关卡编号由关卡选择数据的 `levelID` 表示（样例中主线关卡为 `1`，其支线为 `11`）。实现演出层时可按约定把主线视为 ID `0`，但这只是约定，不是现有行为。

样例结构（`res-dev/level/partOne/level1.rjs`）：

```text
export main {
  init = { ... },
  MainStoryline = [ { types = "dialogue", ... } ]
}
```

### 3.2 支线

- 支线是“符合单元数组结构的数据块”，必须从入口 `main` 可达：
  - 直接写在 `main` 内联（如 `MainStoryline` 里的单元）；
  - 或在本文件先声明、再被 `main` 内部引用；
  - 或从其它 RJS `import` 后在 `main` 内部引用。
- 仅在文件顶层 `export`、但没有被 `main` 引用到的数据不会出现在返回结果中；`import` 进来的符号只在该文件求值期间可见。
- 挂载字段：设计约定为入口 `main.branchQueue` 数组 `*`。当前源码、样例数据中都没有 `branchQueue`，演出层也没有支线调度实现。
- 样例 `level1.rjs` 顶部的 `branch1 = { }` 是**模块私有值**（没有 `export`），且没有被 `main` 引用，因此当前解析结果中完全不存在这段数据，属于占位草稿。
- 支线 ID `*`：设计上必须自定义，用于分支选项与跳回引用；字段名 `id`，当前未实现。
- 跳回点：支线可声明播放完的返回位置；不声明时约定默认回到主线 `0` 并触发 Next。字段名 `jumpBack` `*`，当前未实现。

### 3.3 条件支线

- 条件支线数据当前位于关卡选择数据中：`levelSelect.rjs` 顶部的 JSON 数组里，每个关卡节点带有 `sideQuest` 数组（样例：关卡 `1` → `partOne/level1.rjs`，条件支线 `11` → `partOne/level1-1.rjs`）。
- V1.0.0 中“挂载至 `LevelSelect.rjs` 的 `Main.ConditionalSideQuest`”与现状不符：实际文件是小写的 `level/levelSelect.rjs`，其中没有 `ConditionalSideQuest` 字段，`export main { }` 也是空的。
- `ConditionalSideQuest` 作为统一挂载字段属于设计项 `*`，未实现。
- 触发流程（设计）：

```text
主线播放到被标记为 END 的单元
  → 读取当前存档的进度/道具
  → 依次匹配条件支线的解锁条件
  → 命中则 Next 跳转到对应支线，否则按章节结束处理
```

- 与分支相关的存档字段（`res-dev/saves/template.json`）只有 `unlockedSideStory`、`unlookedLevel`、`unlookedRes`、`choose`、`pausePoint`，**没有独立的“道具”字段**；V1.0.0 所说的“已获取道具”目前没有数据结构承载，需在实现时明确映射或新增字段。
- 样例引用的 `partOne/level1-1.rjs` 在当前仓库中不存在，条件支线数据不可用。

## 4. 剧本入口与装载

### 4.1 入口路径规则

实现位置：`src-tauri/src/utils/rjs/mod.rs` 的 `entry_resource_path`、`normalize_resource_path`。

- 路径相对 Tauri 资源根目录解析，不相对进程工作目录。
- 允许 `level/partOne/level1.rjs`、`/level/partOne/level1.rjs`，反斜杠会被统一为正斜杠。
- 绝对路径仅在位于资源目录内时接受；Windows 盘符/UNC 且位于资源目录外会直接报错。
- 禁止 `..` 逃逸资源根（`resource path escapes resource root`）。
- 入口扩展名必须是 `.rjs`。

资源根按平台区分：桌面端为 `resource_dir()`；安卓为 `app_data_dir()`（APK 资源在首次启动时按 `config/init.res.list.json` 解包）。

### 4.2 import 规则

实现位置：`resolve_import` 与 `parser.rs`。

- 只能相对当前文件导入，禁止绝对路径。
- 只接受 `.rjs` 与 `.json` 两种扩展名。
- 循环导入会被检测：`cyclic RJS import detected at '...'`。
- `import` 必须出现在首个 `export` 之前。
- JSON 模块的固定导出名是 `json`，且必须起别名：

```text
import { json as conf } from "./settings.json"
```

未起别名或改用别的名字都会被拒绝（`JSON imports require an alias` / `JSON imports must use the fixed name 'json'`）。

### 4.3 解析输出

- `read_rjs` 返回入口 `main` 序列化后的 JSON 字符串；前端 `FileAPI.readRjsAs<T>` 再做 `JSON.parse`。
- 求值在加载期完成：剧本里的函数、if/else、for、类型校验都在解析阶段执行，运行时只拿到普通 JSON。
- `main` 之外的所有符号（包括其它 `export`）不会出现在返回结果中。

### 4.4 加密与 `jsonDecrypt`

- RJS 文件本身**始终按密文读取并解密**（`Loader::load_rjs` 内部固定 `read(path, true)`），与前端参数无关。
- 通过 `import` 引入的 `.json` 是否解密，取决于 `FileAPI.readRjs(path, jsonDecrypt)` 的第二个参数；默认 `false`，即按明文读取。
- 打包配置（`bin/resEncryption/resources.conf`）对 `res-dev/level`、`image`、`audio`、`video`、`text` 执行 `encrypt`，对 `config`、`saves` 执行 `copy`（明文）。
- 因此：`level/` 下的 `.rjs` 是密文，直接 `readRjs` 即可；若把配置文件放到 `level/` 并希望用 `import` 读取，必须传 `jsonDecrypt = true`。放在 `config/` 的 JSON 则应使用 `FileAPI.readJson`（明文，不解密）。

### 4.5 前端加载示例

```ts
import { FileAPI } from "@/utils/fileAPI";

interface StoryMain {
  init?: Record<string, unknown>;
  MainStoryline: Record<string, unknown>[];
}

const story = await FileAPI.readRjsAs<StoryMain>("level/partOne/level1.rjs");
```

## 5. 数据结构

### 5.1 `main` 顶层字段

| 字段 | 类型 | 必填 | 说明 | 状态 |
| --- | --- | --- | --- | --- |
| `init` | object | 否 | 章节初始化数据（见 5.3） | 样例数据 |
| `MainStoryline` | array | 主线必需 | 主线单元列表（解析器本身不校验是否存在） | 样例数据 |
| `branchQueue` `*` | array | 否 | 支线数据块挂载表 | 未实现 |
| `ConditionalSideQuest` `*` | array | 否 | 条件支线表 | 未实现 |

顶层 `export` 的值必须是对象；数组只能作为对象字段出现，不能直接 `export main [...]`。

### 5.2 关卡选择数据 `levelSelect.rjs`

当前文件内容由两部分组成：

```text
[
  { "levelID": 1, "levelFile": "partOne/level1.rjs",
    "sideQuest": [ { "levelID": 11, "levelFile": "partOne/level1-1.rjs" } ] }
]

export main {

}
```

核对结论：

- 该文件**不是合法的 RJS**：解析器顶层只接受 `import` / `type` / `func` / `export` / 私有赋值，遇到开头的 `[` 会报 `RJS parse error at byte 0: expected identifier`。
- 也**不是合法的 JSON**：尾部多出 `export main { }`，`read_json` 整文件解析会失败。
- 当前没有任何读取入口能加载它，关卡选择与条件支线数据仍是草稿；`LevelSelect.vue` 也是空组件。
- 样例中的支线目标 `partOne/level1-1.rjs` 不存在。

落地时需要二选一：

1. 改写为合法 RJS，例如 `export main { levels = [ ... ] }`，用 `readRjsAs` 读取（`level/` 为密文，`readRjs` 会自动解密）；
2. 移到 `config/` 作为明文 JSON，用 `FileAPI.readJson` 读取（`read_json` 不解密，不能读取 `level/` 下的密文）。

### 5.3 `init` 块

`level1.rjs` 的样例：

```text
init = {
  background = {
    audio = "audio/res.ogg",
    image = "image/main.jpg"
  },
  title = "Level1",
  character = Murasame.imageList[0]
}
```

| 字段 | 类型 | 说明 | 状态 |
| --- | --- | --- | --- |
| `background.image` | string | 初始背景图路径 | 样例数据 |
| `background.audio` | string | 初始背景音乐路径 | 样例数据 |
| `title` | string | 章节标题 | 样例数据 |
| `character` | string | 初始角色立绘路径（此处直接取 `imageList[0]`） | 样例数据 |

`init` 未被任何前端代码消费，字段命名也未在类型声明中固定。

### 5.4 单元通用字段

| 字段 | 类型 | 说明 | 来源 |
| --- | --- | --- | --- |
| `types` | string | 单元类型标识。注意字段名是复数 `types`，不是 `type` | 样例 |
| `per` | unit[] | 前置子单元列表，进入主体前执行 | 样例 |
| `suffix` | unit[] | 后置子单元列表，主体结束后执行 | 样例 |
| `target` | string | 资源路径，用于 `upAudio` / `upBackground` | 样例 |
| `startFunc` | string | 进入该子单元时使用的效果器 | 样例 |
| `endFunc` | string | 该子单元收尾时使用的效果器 | 样例 |
| `character` | object | 角色数据块（见 5.5） | 样例 |
| `expression` | number | 表情标识 | 样例 |
| `text` | string | 对话文本，纯文本，不含占位符解析 | 样例 |

V1.0.0 中的“附加单元列表”在样例里拆成了 `per` 与 `suffix` 两组；没有出现的字段不要臆造。

### 5.5 角色数据块

`res-dev/level/character/Murasame.rjs`：

```text
export Murasame {
  name = "丛雨",
  lastName = "有地",
  imageList = ["image/Murasame/01.png"]
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `name` | string | 角色名 |
| `lastName` | string | 姓氏，对话框姓名栏分两段显示 |
| `imageList` | string[] | 立绘路径列表 |

已知不一致（实现演出层时必须先定死语义）：

- `init.character` 取的是 `Murasame.imageList[0]`（字符串路径），而对话单元的 `character` 直接放整个 `Murasame` 对象；同一字段名存在两种形态。
- `expression = 1` 的基址与含义未定义；`imageList` 只有 1 项，按 1 基可以指到唯一立绘，按 0 基则越界，需在演出层约定。
- `image/Murasame/01.png` 在 `res-dev/image/` 中不存在，样例数据缺资源。

### 5.6 数据结构校验

- RJS 只校验显式声明的类型（`type` / 字段注解 / 参数注解），没有针对剧本单元的内置 Schema。
- 仓库中不存在 README 提到的 `schema/levelSelect.schema.json` 与 `res-dev/level/levelSelect.json`，`schema/` 目录缺失。
- `src/types/levelSelect.d.ts` 与数据不符：
  - `sideQuest?: levelSelectNode[]` 引用了未定义的小写类型名 `levelSelectNode`（接口本身叫 `LevelSelectNode`）；
  - `levelID` 声明为 `string`，数据是 `number`；
  - `levelName`、`title` 声明为必填，样例数据没有这两个字段。
- 该文件当前未被任何代码引用，且 `tsconfig.json` 开启了 `skipLibCheck`，所以问题没有在构建中暴露。

## 6. 单元类型目录

### 6.1 总览

| 单元 | 类型标识 | 状态 |
| --- | --- | --- |
| 对话单元 | `dialogue` | 样例数据 |
| 切换背景图片 | `upBackground` | 样例数据 |
| 播放/切换音乐 | `upAudio` | 样例数据 |
| 分支选项 | `branch` `*` | 未实现 |
| 转场动画 | `transition` `*` | 未实现 |
| 展示画中画图片 | `pip` `*` | 未实现 |
| 展示遮罩图片 | `mask` `*` | 未实现 |
| 展示角色立绘 | `showCharacter` `*` | 未实现 |
| 切换角色立绘 | `changeCharacter` `*` | 未实现 |
| 隐藏角色立绘 | `hideCharacter` `*` | 未实现 |
| 开启/关闭景深对话 | `depthDialogue` `*` | 未实现 |
| 播放特效音 | `sfx` `*` | 未实现 |
| 播放视频资源 | `video` `*` | 未实现 |
| 跳回点 | `jump` `*` | 未实现 |

`types` 的取值当前没有任何枚举校验，写错只会在演出层表现为未知单元；实现时应建立类型表并对未知值报错或走默认分支。

### 6.2 已在样例中出现的单元

#### 对话单元 `dialogue`

样例：

```text
{
  types = "dialogue",
  character = Murasame,
  expression = 1,
  text = "这是一段测试文本",
  per = [ ... ],
  suffix = [ ... ]
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `text` | string | 对话文本 |
| `character` | object | 角色数据块 |
| `expression` | number | 表情标识 |
| `per` | unit[] | 进入对话前执行的子单元 |
| `suffix` | unit[] | 对话结束后执行的子单元 |

V1.0.0 中的“语音路径”“内容内含事件占位符”没有对应字段或解析实现：语音由 `per` / `suffix` 里的 `upAudio` 表达；`text` 没有占位符解析，前端唯一的文本显示能力是按纯文本逐字显示。

#### 切换背景图片 `upBackground`

样例：

```text
{ types = "upBackground", target = "image/level1.png",
  startFunc = "SwipeRight", endFunc = "SwipeLeft" }
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `target` | string | 目标背景图路径（单张，不是列表） |
| `startFunc` | string | 切入效果器 |
| `endFunc` | string | 收尾效果器 |

V1.0.0 的“背景路径列表”“帧率”未落地；前端目前没有背景切换动画，唯一的动画工具 `playFadeInOut` 基于 Web Animations / CSS，不接收帧率参数。

#### 播放/切换音乐 `upAudio`

样例：

```text
{ types = "upAudio", target = "audio/level1.ogg",
  startFunc = "fade", endFunc = "fade" }
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `target` | string | 音频路径 |
| `startFunc` | string | 进入时的效果器，样例取值 `play` / `fade` |
| `endFunc` | string | 收尾时的效果器，样例取值 `stop` / `fade` |

对应的音频能力已在 Rust 侧实现（BGM / 对白 / 音效三组播放器，支持 `fadePlay`、`fadeOutStop`），但剧本里的 `upAudio` 还没有被任何代码消费。

### 6.3 设计中的单元（未实现）

以下字段名 `*` 为本版拟定，落地时可调整。所有单元都尚未被解析之外的任何代码处理。

#### 分支选项 `branch`

| 字段 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `options` | object[] | — | 选项列表 |
| `options[].text` | string | — | 选项文案 |
| `options[].branchID` | number | — | 目标支线 ID |
| `options[].unlockItem` | string | `""` | 解锁所需道具 |
| `options[].isEnd` | boolean | `false` | 是否把当前章节标记为 END |

#### 转场动画 `transition`

| 字段 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `effect` | string | 待定 | 效果器名称。V1.0.0 写的是数值枚举“默认 0”，样例用的是字符串，二者未统一 |
| `blur` | boolean | `false` | 是否模糊镜头 |

#### 展示画中画图片 `pip`

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `images` | string[] | 道具图片路径列表 |
| `fps` | number | 帧率（设计项，当前无实现） |

#### 展示遮罩图片 `mask`

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `images` | string[] | 遮罩图片路径列表 |
| `fps` | number | 帧率（设计项） |

#### 展示角色立绘 `showCharacter`

| 字段 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `images` | string[] | — | 立绘列表 |
| `loop` | boolean | `false` | 是否循环 |
| `position` | number[5] | — | `[X, Y, Z, R, HR]`，依次为水平、垂直、纵深、旋转、中心旋转 |
| `depth` | number | `0` | 景深效果 |
| `fps` | number | 待定 | 帧率 |

#### 切换角色立绘 `changeCharacter`

字段与 `showCharacter` 相同，另加：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `slot` | number | 目标立绘槽位（V1.0.0 中的“位置”） |

#### 隐藏角色立绘 `hideCharacter`

| 字段 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `slot` | number | — | 目标立绘槽位 |
| `exit` | number | `0` | 离场方式 |

#### 开启/关闭景深对话 `depthDialogue`

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `effect` | string | 景深效果器 |

#### 播放特效音 `sfx`

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `target` | string | 音频路径 |

后端已有 `playSfx` / `stopAllSfx` / `fadePlaySfx` 命令，可直接复用。

#### 播放视频资源 `video`

| 字段 | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| `target` | string | — | 视频路径 |
| `skippable` | boolean | `false` | 是否可跳过 |

前端目前没有视频播放组件；`src/types/mime.ts` 已支持 `mp4` / `webm` 的 MIME 推断。

#### 跳回点 `jump`

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `jumpID` | number | 跳回目标 ID |

存档模板中的 `pausePoint` 数组可能与该设计相关，但源码未使用，语义未定。

注意与 3.2 的 `jumpBack` 区分：`jump` 是可执行的单元，`jumpBack` 是支线数据块自身声明的返回位置。

### 6.4 效果器清单

| 名称 | 出处 | 实现状态 |
| --- | --- | --- |
| `fade` | `level1.rjs` 的 `upAudio` | 存在两类可复用能力（视觉 `playFadeInOut`、音频 `fadePlay` / `fadeOutStop`），但效果器到具体能力的映射未定义 |
| `play` / `stop` | `level1.rjs` 的 `upAudio` | 音频命令已实现，剧本未接入 |
| `SwipeRight` / `SwipeLeft` | `level1.rjs` 的 `upBackground` | 未实现，源码中没有对应动画 |
| `FragmentLeft` / `SwipeUp` | `level1.rjs` 的 `suffix.upBackground` | 未实现 |

样例同时使用小写（`fade`、`play`、`stop`）与帕斯卡命名（`SwipeRight`），实现时需要一张显式映射表；未知名称的兜底行为尚未定义。

## 7. 演出语义

### 7.1 单元执行顺序（设计）

```text
读取单元
  → 依次执行 per 子单元
  → 执行单元主体（对话、切背景、放音乐……）
  → 依次执行 suffix 子单元
  → 触发 Next
```

按样例推断，`startFunc` 对应子单元进入时的效果，`endFunc` 对应其收尾效果；具体时机（与主体对话的结束时刻如何对齐）在演出层实现时固化。

### 7.2 Next 的去向（设计）

优先级建议如下，当前均未实现：

```text
单元显式跳转（分支选项 / 跳回点）
  > END 判定（条件支线匹配）
  > 顺序执行下一个单元
  > 章节结束
```

### 7.3 嵌套

- 当前数据中唯一确定的嵌套入口是 `per` / `suffix`；没有“单元直接引用另一个单元数组”的通用字段。
- 设计上，任何单元都可以放进 `per` / `suffix`，因此理论上可递归嵌套。
- 源码没有嵌套深度限制，也没有防自引用机制；演出层必须补一个深度上限并在超限时报错，具体数值待定。
- RJS 求值层对 `for` 有 100 万次迭代上限、对 import 有循环检测，但函数递归没有深度限制。

### 7.4 已实现的交互能力

`DialogueBox.vue` 已实现、可在演出层直接复用：

| 能力 | 依据 |
| --- | --- |
| 点击推进 | `game.clickAdvance` |
| 滚轮推进 | `game.wheelAdvance` |
| 空格/回车推进 | `game.keyAdvance` |
| 打字机逐字显示 | `utils/typewriter.ts`，文本速度 10–100 映射为 91ms–8ms |
| 自动播放 | `text.isAuto` + `text.autoDelay` |
| 推进时切断语音 | `audio.voiceCut` |
| 对话框外观 | `text.opacity/fontSize/lineHeight/font/dialogBg/dialogText` |

`GameView.vue` 只提供一个背景层、一个占位角色层、一个 30% 高度的对话框区域，尚无关卡/章节状态。

## 8. 资源与加密约定

| 目录 | 打包方式 | 读取方式 |
| --- | --- | --- |
| `image/` `audio/` `video/` `level/` `text/` | 加密（AES-256-GCM） | `FileAPI.read(path)` / `readAsBlobUrl`（默认解密） |
| `config/` `saves/` | 明文拷贝 | `FileAPI.readJson`（`read_json` 不解密） |

- 剧本路径使用资源根相对路径，例如 `level/partOne/level1.rjs`、`image/main.jpg`、`audio/res.ogg`。
- `bundle.resources` 把 `res/*` 映射到应用资源根下的同名目录，路径前缀必须与剧本里写的一致。
- 安卓首次启动按 `config/init.res.list.json`（`["config","audio","image","level","saves","text","video"]`）解包到应用数据目录；该文件与 `res-dev/config/init.res.list.json` 保持同步。

## 9. 存档与解锁

`res-dev/saves/template.json` 与 `default.json` 内容完全相同：

| 字段 | 类型 | 示例 | 设计含义 | 源码使用 |
| --- | --- | --- | --- | --- |
| `id` | number | `1` | 存档槽 ID | 无 |
| `name` | string | `"default"` | 存档名 | 无 |
| `isInit` | boolean | `false` | 是否已初始化 | 无 |
| `currentLevel` | string | `"1"` | 当前关卡 | 无 |
| `pausePoint` | array | `[]` | 暂停点/跳回点记录 | 无 |
| `unlockedSideStory` | array | `[]` | 已解锁支线 | 无 |
| `unlookedRes` | array | `[]` | 未鉴赏资源 | 无 |
| `choose` | array | `[]` | 历史选择 | 无 |
| `unlookedLevel` | array | `[1]` | 未完成关卡 | 无 |

- `config/user.json` 的 `usedSave` 指向当前存档文件名（`"default.json"`）。
- 前后端都没有存档读写代码；`FileAPI.writeJson` 与后端 `write_json` 命令已就绪。
- “已获取道具”没有独立字段。条件支线实现前必须先定义道具模型，或明确复用 `choose` / `unlookedRes` / `unlockedSideStory` 中的某一项。

## 10. 校验与错误处理

### 10.1 RJS 解析期规则

| 规则 | 错误示例 |
| --- | --- |
| 入口必须导出对象 `main` | ``RJS entry '...' must export `main` `` |
| 入口扩展名必须是 `.rjs` | `resource '...' must use .rjs extension` |
| `import` 必须在首个 `export` 之前 | `imports must appear before the first export` |
| JSON 导入必须是 `json` 且带别名 | `JSON imports require an alias` / `JSON imports must use the fixed name 'json'` |
| 顶层/导入符号不可重名 | `duplicate symbol '...'` |
| `export` 值必须是对象 | `export '...' must be an object` |
| 命名类型必须先声明后使用 | `type '...' references an unknown or forward type` |
| 函数参数类型必须已知 | `function '...' uses an unknown or forward parameter type` |
| 可变参数必须在最后 | `variadic parameter must be last` |
| `if` 链必须以 `else` 收尾 | `if branch chain must end with else` |
| `for` 只支持 `i++` / `i--` | `for update must use i++ or i--` |
| 循环上限 100 万次 | `for loop exceeded 1,000,000 iterations` |
| 循环导入 | `cyclic RJS import detected at '...'` |
| 路径不得逃逸资源根 | `resource path escapes resource root` |
| 读取索引必须是非负整数且在范围内 | `array index is out of range` |

### 10.2 表达式与词法限制

- 支持：`+ - * / %`、`> < >= <=`、`== !=`、`&& ||`、`!`、一元 `-`、成员访问、下标、函数调用、数组/对象字面量、`len()`。
- 不支持：`===` / `!==`、复合赋值（`+=` 等）、`while`、多参数箭头函数；箭头函数只支持 `() => { ... }`。
- 对象字面量用 `=` 而不是 `:`，例如 `{ name = "丛雨" }`。
- 标识符允许 `$` 与 `-`，所以 `a-b` 会被词法分析成一个标识符而不是减法，写减法时两侧要留空格。
- 字符串转义只支持 `\"`、`\\`、`\n`、`\r`、`\t`、`\0`。
- 函数使用动态作用域：可见调用链上已存在的局部变量、自身参数，以及调用点已经定义的全局变量；定义时未定义、调用前已定义的全局可以读到。对象按引用共享，函数可以修改全局对象的字段。

### 10.3 静态检查

`rjs-vscode/` 提供语法高亮、片段、补全、悬停、大纲与跳转定义，并对括号、字符串、重复声明、`import` 顺序、`if` 缺少 `else` 等给出诊断。它不执行 RJS、不解密资源，**Rust 解析器才是权威**。

### 10.4 当前已知数据问题

| 问题 | 位置 | 影响 |
| --- | --- | --- |
| 文件混用 JSON 数组与 RJS 语句 | `res-dev/level/levelSelect.rjs` | 两种读取方式都无法加载 |
| 条件支线目标文件缺失 | `partOne/level1-1.rjs` | 条件支线不可播放 |
| 角色立绘路径缺失 | `image/Murasame/01.png` | `Murasame.imageList` 指向空资源 |
| `expression` 语义未定义 | `partOne/level1.rjs` | 无法确定表情下标基址 |
| `character` 字段两种形态 | `init.character` 与对话单元 | 演出层需分别处理 |
| 类型声明与数据不符 | `src/types/levelSelect.d.ts` | 未引用，问题被 `skipLibCheck` 掩盖 |

## 11. 剧本样例

完整样例 `res-dev/level/partOne/level1.rjs`（保持源码原样）：

```text
import { Murasame } from "../character/Murasame.rjs"

branch1 = {

}

export main {
  init = {
    background = {
      audio = "audio/res.ogg",
      image = "image/main.jpg"
    },
    title = "Level1",
    character = Murasame.imageList[0]
  },
  MainStoryline = [
    {
      types = "dialogue",
      character = Murasame,
      expression = 1,
      text = "这是一段测试文本",
      per = [
        {
          types = "upAudio",
          target = "audio/level1.ogg",
          startFunc = "fade",
          endFunc = "fade"
        },
        {
          types = "upBackground",
          target = "image/level1.png",
          startFunc = "SwipeRight",
          endFunc = "SwipeLeft"
        }
      ],
      suffix = [
        {
          types = "upAudio",
          target = "audio/res.ogg",
          startFunc = "play",
          endFunc = "stop"
        },
        {
          types = "upBackground",
          target = "image/main.jpg",
          startFunc = "FragmentLeft",
          endFunc = "SwipeUp"
        }
      ]
    }
  ]
}
```

阅读要点：

1. `branch1` 是私有值且未被引用，解析后不存在；支线要生效必须从 `main` 可达。
2. 对话单元先执行 `per`（切 BGM 到 `level1.ogg`、切背景到 `level1.png`），再显示文本，最后执行 `suffix`（恢复 `res.ogg` 与 `main.jpg`）。
3. `Murasame` 作为角色数据块直接内联进单元，`init.character` 则只取了立绘路径。
4. 文件内 `per` / `suffix` 的箭头全部使用 `Swipe*`、`Fragment*`，这些效果器在当前前端没有实现。

## 12. 与 V1.0.0 的差异

| V1.0.0 描述 | 当前事实 | 本版处理 |
| --- | --- | --- |
| `Main.mainStoryline` | 实际是 `main.MainStoryline` | 修正大小写 |
| 主线 ID 固定为 0 | 无主线 ID 概念，关卡用 `levelID`（1、11） | 改为“约定”，标注未实现 |
| 支线挂载到 `Main.branchQueue` | 无 `branchQueue`；样例 `branch1` 私有且未被引用 | 保留为设计字段 `*`，说明可达性约束 |
| 条件支线挂载到 `LevelSelect.rjs` 的 `Main.ConditionalSideQuest` | 实际文件为 `level/levelSelect.rjs`，`main` 为空，数据在文件顶部 JSON 的 `sideQuest` | 修正文件名与字段，标注未实现 |
| 对话单元“语音路径”“附加单元列表” | 无 `voice` 字段；附加单元拆为 `per` / `suffix` | 重写字段表 |
| 背景“路径列表”“帧率” | 样例为单张 `target` + `startFunc` / `endFunc` | 按样例修正，列表/帧率标为设计项 |
| 转场“效果器默认 0” | 样例使用字符串效果器，无数值枚举 | 标注两种方案未统一 |
| 音乐“是否需要淡入淡出” | 样例用 `startFunc` / `endFunc`（`play` / `fade` / `stop`）表达 | 按样例修正 |
| 立绘坐标、景深、帧率等 | 无任何实现与数据 | 保留设计，补字段名并标 `*` |
| “已获取道具” | 存档模板无道具字段 | 标为待定义 |
| 未提及装载链路与 RJS 规则 | 已有完整解析器与命令 | 新增第 4、10 章 |
| 未提及实现状态 | 演出层尚未开始 | 新增第 2 章与状态标记 |

## 13. 待办清单

1. 修正 `levelSelect.rjs`：拆成合法 RJS 或移至 `config/` 的明文 JSON，并补齐 `partOne/level1-1.rjs`。
2. 定义单元 JSON Schema（各 `types` 的字段、默认值、必填项），在演出层入口统一校验。
3. 实现演出调度器：顺序执行、`per` / `suffix`、Next、END、嵌套深度保护。
4. 把 `DialogueBox.vue` 接入 `dialogue` 单元，替换硬编码示例行。
5. 实现背景、音频、立绘、转场、画中画、遮罩、景深、视频等单元与效果器映射表。
6. 实现分支选项、支线 `branchQueue`、条件支线与跳回点。
7. 定义道具模型并实现存档读写（`saves/*.json`、`config/user.json`）。
8. 修正 `src/types/levelSelect.d.ts` 的类型名、`levelID` 类型与必填字段。
9. 补齐 `image/Murasame/01.png` 等缺失资源，明确 `expression` 的取值规则。

## 14. 修订记录

| 版本 | 日期 | 说明 |
| --- | --- | --- |
| V1.0.0 | 2026-12-17 | 初版：单元事件、分线设计与单元类型草案 |
| V1.1.0 | 2026-12-28 | 按当前源码补全术语、装载链路、数据结构、单元字段、演出语义、存档、校验与样例；修正主线字段名、条件支线文件名与字段、单元字段名；标注实现状态与已知数据问题 |

## 附录 A 事实来源

| 文件 | 用于核对 |
| --- | --- |
| `src-tauri/src/utils/rjs/mod.rs` | 入口路径、import 解析、循环检测、只返回 `main` |
| `src-tauri/src/utils/rjs/lexer.rs` / `syntax.rs` / `parser.rs` / `eval.rs` | RJS 语法、求值、类型校验、控制流限制 |
| `src-tauri/src/invoke/file.rs` | `read_rjs` 的 `jsonDecrypt` 参数 |
| `src-tauri/src/utils/crypto/FileAPI.rs` | 路径安全、明文/密文读取 |
| `src/utils/fileAPI.ts` | 前端读取入口与默认参数 |
| `src/utils/animations.ts` / `typewriter.ts` / `audioPlayer.ts` | 效果器、打字机、音频能力 |
| `src/components/DialogueBox.vue` / `src/views/GameView.vue` | 已实现的交互与占位页面 |
| `src/types/levelSelect.d.ts` | 类型声明与数据的差异 |
| `res-dev/level/**/*.rjs` | 剧本样例与字段命名 |
| `res-dev/saves/*.json`、`res-dev/config/user.json` | 存档字段 |
| `bin/resEncryption/resources.conf` | 加密/明文目录约定 |
| `rjs-vscode/` | 编辑器侧静态检查能力 |
