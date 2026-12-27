<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/charamove-flat-on-dark.svg">
    <img src="docs/brand/charamove-flat.svg" alt="Charamove" width="480">
  </picture>
</p>

<h1 align="center">Charamove Performance</h1>

<p align="center">
  Speech, singing, touch and idle behaviour for 2.5D characters in the browser.
</p>

<p align="center">
  English · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

Charamove Performance decides how a **figure** moves over time. A figure is a flat drawing split into layers, which can turn its head, blink and speak, and whose hair and clothes swing as it moves. You send what is happening, such as a line of speech, music, a touch or a change of mood, and this library turns it into movement on every frame. The drawing itself is done by [Charamove Player](https://github.com/Myriad-You/charamove-player).

> **Pre-release.** Until 1.0, exported names and data formats may change between versions.

## What it does

- **Speech**: moves the mouth to match the text or audio features you supply, and adds stress when you supply prosody aligned with the audio.
- **Music and singing**: follows the beat and the lyrics.
- **Touch**: reacts according to the part of the figure that was touched.
- **Listening, thinking and idling**: glances, small actions and poses for when the figure is not speaking.
- **Your own behaviour**: a simple default is included. To replace it, implement one interface, `FigureDirection`, which decides what the figure does and when.

It does not turn a drawing into a figure, and it does not include a language model or a voice.

## Install

The package is not on npm yet. Add it from Git, at the commit you want:

```sh
pnpm add "github:Myriad-You/charamove-performance#<commit>"
```

It is TypeScript source under the package name `@myriad/figure`, so your project needs a bundler such as Vite. If you check types, install `@types/node` as well.

## Minimal example

A figure is a `manifest.json` and an `atlas.png`. To try it without one of your own, copy both files from Charamove Player's [test figure](https://github.com/Myriad-You/charamove-player/tree/main/src/fixtures/test-figure) into `public/figure/`. The page needs a `<canvas>` with a size set in CSS.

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

// Say a line. The mouth follows the text.
player.setTarget({ talking: true })
player.enqueueSpeechText('Hello, nice to meet you.', 'en')
```

Idle movement and blinking start by themselves. If the figure only idles and does not speak, call `player.setTarget({ talking: false })` first, or the mouth keeps moving. The [guide](docs/guide.md) (in Chinese) shows how to connect the full runtime for performances and touch, explains what music needs, and lists every entry and the default behaviour.

## Related

| Project | Role | Licence |
| --- | --- | --- |
| [Charamove Player](https://github.com/Myriad-You/charamove-player) | Draws the figure: layers, head turns, physics, light | MIT |
| Charamove Performance (this repository) | Decides how the figure moves over time | Apache-2.0 |

## Develop

Node.js 22.2 or later and pnpm are required.

```sh
pnpm install --frozen-lockfile
pnpm check
```

`pnpm check` runs the lint, the type check, the import rules and the tests.

Bug reports and ideas are welcome as [issues](https://github.com/Myriad-You/charamove-performance/issues). For a bug, include your browser version and the steps.

## Licence

[Apache-2.0](LICENSE). Versions published earlier under AGPL-3.0-only stay available under that licence. The movement parameters and the figure format grew out of [Anime2.5DRig](https://github.com/852wa/Anime2.5DRig) (MIT); the full credits are in [NOTICE](NOTICE).

The licence covers the code. The Charamove name and the logos in `docs/brand/` are not part of it.
