# Charamove Performance 使用指南

包 `@myriad/figure` 的用法和接口细节。先看 [README](../README.zh-CN.md) 里的安装和最小示例。

## 分层定位

| 层级 | 所属包 / 仓库 | 许可 | 职责 |
| --- | --- | --- | --- |
| **渲染层** | [`@myriad-you/figure-player`](https://github.com/Myriad-You/charamove-player) | MIT | WebGL2 舞台、网格变形、头壳转头、物理结算、命中检测与姿势快照 |
| **机制层（本仓库）** | `@myriad/figure` | Apache-2.0 | 表演驱动与行为协调（`anime25drig/`、`motion/`、`speech/`、`singing/`、`interaction/`、`events/`）、通道 `FigureChannel`、错误 `FigureError`、轨迹 `FigureTrace`、`FigureDirection` 接口与默认方向 `DEFAULT_DIRECTION` |

## 引入方式

本包目前未发布到 npm，外部项目通过 Git 依赖（`github:Myriad-You/charamove-performance#<提交>`）或工作区子模块直接引入 TypeScript 源码：

- **默认方向开箱即用**：直接使用 `./anime25drig`、`./motion`、`./speech` 等标准入口，内部会自动接好 `DEFAULT_DIRECTION`。
- **接入自定义方向**：通过 `./direction` 实现 `FigureDirection` 接口，并从 `./shared/*`（`./shared/anime25drig`、`./shared/motion`、`./shared/speech`、`./shared/testing`）取用未绑定默认方向的纯机制模块自行组装。

页面与形象实例之间的通信通过 `FigureChannel` 派发：表演指令、说话、状态变更与对方打字信号均走同一通道；运行报错使用带结构化错误码与参数的 `FigureError`（附英文兜底文案，页面可按码自行翻译）。

包以 TypeScript 源码提供，由宿主的打包工具（如 Vite）编译。用 `tsc` 检查自己的项目时会一并检查这些源码，因此项目里要装 `@types/node`，否则会报 `unref` 不存在。

## 用运行时驱动

只要说话和待机时，直接用 `Anime25DPlayer` 即可（见 README）。`talking` 默认开着，不说话时要先调用 `player.setTarget({ talking: false })`，否则嘴会一直动。要用上表演指令、触摸、音乐和倾听，并由运行时协调它们，就把 `MotionRuntime` 接到播放器上：

```ts
import { FigureChannel } from '@myriad/figure'
import { activityExpressionDriverPatch, Anime25DPlayer, idleSpeechDriverPatch, isAnime25DPlayback, realizeAnime25DBehaviorPlan, speechArticulationDriverPatch, speechEnergyDriverPatch } from '@myriad/figure/anime25drig'
import { bindCharacterTouch } from '@myriad/figure/interaction'
import { applyMotionFrame, createMotionApplyState, createPreviewMotionRuntime } from '@myriad/figure/motion'
import { dispatchMeropeSpeechUtterance } from '@myriad/figure/speech'

const canvas = document.querySelector('canvas')!
const manifest = await (await fetch('/figure/manifest.json')).json()
const playback = manifest.anime25dPlayback
if (!isAnime25DPlayback(playback))
  throw new Error('This player cannot read the figure.')

const player = new Anime25DPlayer(canvas, playback)
player.resize(canvas.clientWidth, canvas.clientHeight, window.devicePixelRatio)
await player.loadAtlas('/figure/atlas.png')

let last = performance.now()
requestAnimationFrame(function frame(now) {
  player.tick((now - last) / 1000)
  last = now
  requestAnimationFrame(frame)
})

// 运行时只写这一组方法，由页面接到播放器上
type Rig = Parameters<typeof applyMotionFrame>[0]
const rig: Rig = {
  setMotionPolicy: policy => player.setMotionPolicy(policy),
  setBearing: bearing => player.setBearing(bearing),
  setScore: score => player.setScore(score, performance.now()),
  // 不说话时，嘴角随心情变化；活动为 thinking 时摆出思考的姿势
  setMood(mood, activity) {
    const { mouth, expression } = player.getMotionPolicy()
    const thinking = activity === 'thinking'
    if (mouth === 'idle') player.setTarget(idleSpeechDriverPatch(mood, false))
    player.setTarget({
      thinking,
      ...(expression === 'idle' || expression === 'mood' ? activityExpressionDriverPatch(thinking) : {}),
    })
  },
  setSpeechActive: active => player.setSpeechActive(active),
  setAutoSpeech(active) {
    if (!active) player.clearSpeechText()
    player.setTarget({ talking: active, jaw: 0, mouthWide: 0, mouthRound: 0, mouthNarrow: 0, mouthSeal: 0 })
  },
  setSpeechEnergy: energy => player.setTarget(speechEnergyDriverPatch(energy)),
  setSpeechArticulation: articulation => player.setTarget(speechArticulationDriverPatch(articulation)),
  setSpeechProsody: prosody => player.setSpeechProsody(prosody),
  enqueueSpeechText: (text, locale) => player.enqueueSpeechText(text, locale),
  setSinging: active => player.setSinging(active),
  setSingingTrack: track => player.setSingingTrack(track),
  setMusicSignal: signal => player.setMusicSignal(signal),
  playBehaviorPlan(plan) {
    const now = performance.now()
    const { units, reports } = realizeAnime25DBehaviorPlan(plan, now)
    player.setBehaviorMotionUnits(units, now)
    return reports
  },
  stopBehaviorPlan: () => player.clearBehaviorMotionUnits(),
}

// 页面往通道里派发指令、说话和状态，运行时据此决定每帧怎么动
const channel = new FigureChannel()
const runtime = createPreviewMotionRuntime(channel)
const state = createMotionApplyState()
const stopWriting = runtime.subscribe((frame) => {
  // 播放器做不了的动作要告诉运行时
  applyMotionFrame(rig, frame, state, ({ planId, behaviorId, result, atMs, reason }) => {
    runtime.reportBehaviorRealizer(planId, behaviorId, result, atMs, reason)
  })
})
const release = runtime.retain()

// 心情（0–100）和活动，变化时再调用
runtime.mood.set(70, 'idle')

// 点击和触摸
const touch = bindCharacterTouch(
  canvas,
  (x, y) => player.hitTestTouch(x, y),
  (observation, now) => {
    runtime.touch.notePresented('page', player.getPresentedTouch(), now)
    runtime.touch.update('page', observation, now)
  },
  () => runtime.touch.release('page'),
)

// 说一句话，说完自动合嘴
dispatchMeropeSpeechUtterance(channel, {
  messageId: 'hello',
  utteranceId: 'hello-1',
  source: 'reply',
  text: 'Hello, nice to meet you.',
  locale: 'en',
})

// 离开页面时收尾
window.addEventListener('pagehide', () => {
  touch.unbind()
  stopWriting()
  release()
  player.dispose()
}, { once: true })
```

- 形象不再需要时，先停掉帧循环，再做示例最后的几步。
- 心情和活动由页面调用 `runtime.mood.set()` 设定。只往通道派发状态，嘴角和思考姿势不会变。
- `messageId` 与 `utteranceId` 由页面起名，每句话用不同的 `utteranceId`。
- 每个运行时都有自己的协调器。`createPreviewMotionRuntime` 用自带的时钟推进，不需要音乐来源；要跟随音乐时改用 `createLiveMotionRuntime(协调器, 音乐来源, 通道)`：先建一个 `RigMotionCoordinator`，构造 `MusicMotionSource` 和这个运行时都用它。

## 入口一览

消费方**只能**通过 `package.json` 的 `exports` 引入以下入口，其余内部路径不作外部承诺：

| 分类 | 入口 | 说明 |
| --- | --- | --- |
| **核心与通道** | `.` | `FigureChannel`、`FigureError`、`FIGURE_ERROR_TEXT`、`isFigureErrorCode`、`FigureTrace`、`NO_TRACE` |
| **标准机制（含默认方向）** | `./anime25drig` | `Anime25DPlayer`、`idleSpeechDriverPatch`、姿势读写与舞台调度封装 |
| | `./motion` | 运动协调器、运行时工厂（`createLiveMotionRuntime`、`createPreviewMotionRuntime`）、`MusicMotionSource`、`TouchMotionSource` |
| | `./speech` | 说话事件、文本/音频韵律对齐（`alignTextProsody`）与口型驱动 |
| | `./singing` | 音乐节拍信号、歌词处理 |
| | `./interaction` | 触摸区域与交互事件 |
| | `./events` | 表演与状态派发事件（`sanitizePerformanceDirective`、`meropePerformanceEventDetail`、`meropeStateEventDetail`） |
| | `./performance` | 表演活动与心情分档（`MeropeActivity`、`MoodBand`、`moodBand` 及来自渲染层 `./contract` 的相关类型） |
| **方向接口** | `./direction` | `FigureDirection` 完整接口定义、`DEFAULT_DIRECTION`、`OWNERSHIP_ONLY_POSE_ARBITER` |
| **共享纯机制（不含默认方向）** | `./shared/anime25drig` | 仅机制自身导出，不含绑定 `DEFAULT_DIRECTION` 的类与工厂 |
| | `./shared/motion` | 同上（供自定义方向组合协调器与运行时） |
| | `./shared/speech` | 同上 |
| | `./shared/testing` | 不含默认方向假设的测试辅助与黄金帧基础工具 |
| **工作台与 rig 占位** | `./workbench` | 工作台所需的表情预设、姿势修正定位、探针等导出 |
| | `./rig` | 仅保留调用形状、类型与校验器（如 `isRigManifest`、`isLiveMeropeManifest`）；实际制作工具已抽离（见下文） |
| | `./rig/node` | 同上（Node 入口占位与类型导出） |
| **内部与测试** | `./internals` | 机制内部零件，不作稳定承诺 |
| | `./testing` | 带默认方向的测试夹具 |
| | `./testing/node` | Node 环境下的测试夹具与默认方向黄金帧跑法 |

## 默认方向（`DEFAULT_DIRECTION`）

未向播放器、运行时、音乐源或说话源传入自定义 `FigureDirection` 时，均使用 `./direction` 导出的 `DEFAULT_DIRECTION`（源码在 `src/defaultDirection/`），按以下固定规则运行：

- **闲时与目光**：闲时动作按固定顺序每 4–7 秒轮转；目光定时向旁瞥视后收回，只动眼部与头部。
- **思考**：保持固定的思考姿势——视线向上并偏向一侧、头部保持不低垂。
- **倾听**：对方正在输入时持续维持一个 `listen` 提示，停止输入 2.5 秒后释放。
- **站姿与微笑**：站姿不随心情改变，采用单一中性姿态；不说话且心情值超过 60 时嘴角微微上扬。
- **唱歌与跟音乐**：唱歌采用单一固定动势并在每个锁定节拍点头一次；音乐来源停止时保持静止，检测到歌词句时进入唱歌，其余段落为倾听。
- **说话**：仅按页面音频对齐韵律中的重音（`alignTextProsody` 每个分句一个）驱动口型，不做手势，不使用服务端短语。
- **触摸与姿势仲裁**：每个命中部位对应固定反应；外部提示按指令直演；每帧姿势归属仅由通道占用来仲裁。

如需替换以上行为，请实现 `FigureDirection` 并在构造播放器、运行时或数据源时传入。

## 关于 rig 制作工具

从分层图片制作或诊断 rig 的工具（PSD 导入与后处理、图层诊断等）**不在本包实现中**。`./rig` 与 `./rig/node` 仍保留同名导出与完整函数签名，但实际调用时会统一返回错误码为 `rigToolsAbsent` 的 `FigureError`（参数 `tool` 为被调用的函数名；返回 Promise 的函数拒绝，其余同步抛出）。

与此同时，播放既成 rig 包所需的词表、数据类型及校验函数（`isRigManifest`、`isLiveMeropeManifest` 等，转自渲染层 `@myriad-you/figure-player`）均完整保留。

## 开发与检查

环境要求见 `package.json` 中的 `packageManager`（pnpm）与 `engines`（Node >= 22.2）：

```sh
pnpm install --frozen-lockfile
pnpm check
```

`pnpm check` 会依次运行 lint、类型检查、导入边界检查（`scripts/boundaries.mjs`）以及单元测试（包含默认方向的黄金帧哈希校验，基准在 `src/golden/hashes/`）。
