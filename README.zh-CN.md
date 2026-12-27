<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/charamove-flat-on-dark.svg">
    <img src="docs/brand/charamove-flat.svg" alt="Charamove" width="480">
  </picture>
</p>

<h1 align="center">Charamove Performance</h1>

<p align="center">
  让 2.5D 角色在浏览器中说话、唱歌、回应触摸并自然待机。
</p>

<p align="center">
  <a href="README.md">English</a> · 简体中文 · <a href="README.ja.md">日本語</a>
</p>

Charamove Performance 决定**形象**随时间怎样动。形象是把平面立绘分成图层后做成的 2.5D 角色，能转头、眨眼、说话，头发和衣服会随动作摆动。你把正在发生的事告诉它，例如一句台词、音乐、一次触摸或心情变化，它会换算成每一帧的动作。画面由 [Charamove Player](https://github.com/Myriad-You/charamove-player) 绘制。

> **预发布版本。** 1.0 之前，导出的名称和数据格式可能随版本变化。

## 功能

- **说话**：按文字或你提供的音频特征对口型；提供与音频对齐的韵律数据时，还会加上重音。
- **音乐和唱歌**：跟随节拍和歌词。
- **触摸**：根据触摸的部位作出反应。
- **倾听、思考和待机**：不说话时的目光、小动作和姿势。
- **自定义行为**：附带一套简单的默认行为。要替换它，实现 `FigureDirection` 这一个接口即可，由它决定做什么、何时做。

它不能把一张画做成形象，也不包含语言模型和语音。

## 安装

目前没有发布到 npm，请从 Git 安装，并指定提交：

```sh
pnpm add "github:Myriad-You/charamove-performance#<提交>"
```

包名是 `@myriad/figure`，内容是 TypeScript 源码，项目需要使用 Vite 等打包工具。如果要做类型检查，还需安装 `@types/node`。

## 最小示例

一个形象由 `manifest.json` 和 `atlas.png` 组成。手上没有形象时，可以把 Charamove Player 的[测试形象](https://github.com/Myriad-You/charamove-player/tree/main/src/fixtures/test-figure)的这两个文件复制到 `public/figure/` 试用。页面上要有一个用 CSS 设好尺寸的 `<canvas>`。

```ts
import { Anime25DPlayer, isAnime25DPlayback } from '@myriad/figure/anime25drig'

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

// 说一句话，口型跟随文字
player.setTarget({ talking: true })
player.enqueueSpeechText('Hello, nice to meet you.', 'en')
```

待机动作和眨眼会自动进行。只待机、不说话时，先调用 `player.setTarget({ talking: false })`，否则嘴会一直动。接入完整运行时（表演指令、触摸）的示例、音乐的接入条件、全部入口和默认行为，见[使用指南](docs/guide.md)。

## 相关项目

| 项目 | 作用 | 许可 |
| --- | --- | --- |
| [Charamove Player](https://github.com/Myriad-You/charamove-player) | 绘制形象：图层、转头、物理、光照 | MIT |
| Charamove Performance（本仓库） | 决定形象随时间怎样动 | Apache-2.0 |

## 开发

需要 Node.js 22.2 及以上和 pnpm。

```sh
pnpm install --frozen-lockfile
pnpm check
```

`pnpm check` 依次运行代码规范检查、类型检查、导入规则检查和测试。

欢迎通过 [issue](https://github.com/Myriad-You/charamove-performance/issues) 报告问题和提出建议。报告问题时请写明浏览器版本和操作步骤。

## 许可

采用 [Apache-2.0](LICENSE) 许可。更早以 AGPL-3.0-only 发布的版本仍可按该许可使用。动作参数和形象格式源于 [Anime2.5DRig](https://github.com/852wa/Anime2.5DRig)（MIT），完整署名见 [NOTICE](NOTICE)。

许可只涵盖代码，不包括 Charamove 这个名称和 `docs/brand/` 中的标志。
