<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/charamove-flat-on-dark.svg">
    <img src="docs/brand/charamove-flat.svg" alt="Charamove" width="480">
  </picture>
</p>

<h1 align="center">Charamove Performance</h1>

<p align="center">
  2.5D キャラクターに、発話、歌、タッチへの反応、待機中の動きを加えるブラウザ用ライブラリです。
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · 日本語
</p>

Charamove Performance は、**フィギュア**が時間とともにどう動くかを決めます。フィギュアは、平面のイラストをレイヤーに分けて動くようにした 2.5D キャラクターで、顔の向きを変え、まばたきし、話します。髪や服も動きに合わせて揺れます。台詞、音楽、タッチ、気分の変化などを伝えると、毎フレームの動きに変換します。描画は [Charamove Player](https://github.com/Myriad-You/charamove-player) が行います。

> **プレリリース版です。** 1.0 までは、公開している名前やデータ形式がバージョンによって変わることがあります。

## できること

- **発話**：テキスト、または渡された音声の特徴に合わせて口を動かします。音声にそろえた韻律データを渡すと、強調も加わります。
- **音楽と歌**：拍と歌詞に合わせて動きます。
- **タッチ**：触れられた部位に応じて反応します。
- **聞く、考える、待機**：話していないときの視線、小さな動作、姿勢を補います。
- **独自の動作**：簡単な既定の動作が付属しています。差し替えるには、何をいつするかを決めるインターフェイス `FigureDirection` を実装します。

イラストからフィギュアを作る機能はなく、言語モデルや音声も含まれていません。

## インストール

npm ではまだ公開していません。コミットを指定して Git から追加します。

```sh
pnpm add "github:Myriad-You/charamove-performance#<コミット>"
```

パッケージ名は `@myriad/figure` で、中身は TypeScript のソースです。Vite などのバンドラーが必要です。型チェックを行う場合は `@types/node` も追加してください。

## 最小の例

フィギュアは `manifest.json` と `atlas.png` の二つのファイルです。手元にない場合は、Charamove Player の[テスト用フィギュア](https://github.com/Myriad-You/charamove-player/tree/main/src/fixtures/test-figure)の両ファイルを `public/figure/` にコピーして試せます。ページには、CSS で大きさを指定した `<canvas>` が必要です。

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

// 台詞を話す。口はテキストに合わせて動く
player.setTarget({ talking: true })
player.enqueueSpeechText('Hello, nice to meet you.', 'en')
```

待機中の動きとまばたきは自動で始まります。話さずに待機だけさせる場合は、先に `player.setTarget({ talking: false })` を呼び出してください。呼び出さないと口が動き続けます。演技の指示とタッチを扱うランタイムの組み込み例、音楽に必要な条件、エントリの一覧、既定の動作は[使用ガイド](docs/guide.md)（中国語）にあります。

## 関連プロジェクト

| プロジェクト | 役割 | ライセンス |
| --- | --- | --- |
| [Charamove Player](https://github.com/Myriad-You/charamove-player) | フィギュアの描画：レイヤー、顔の向き、物理計算、光 | MIT |
| Charamove Performance（このリポジトリ） | 時間とともにどう動くかの決定 | Apache-2.0 |

## 開発

Node.js 22.2 以降と pnpm が必要です。

```sh
pnpm install --frozen-lockfile
pnpm check
```

`pnpm check` は、リント、型チェック、インポート規則の確認、テストを実行します。

不具合の報告や提案は [issue](https://github.com/Myriad-You/charamove-performance/issues) で歓迎します。不具合の報告には、ブラウザのバージョンと手順を添えてください。

## ライセンス

[Apache-2.0](LICENSE) です。以前 AGPL-3.0-only で公開したバージョンは、引き続きそのライセンスで利用できます。動きのパラメータとフィギュアの形式は [Anime2.5DRig](https://github.com/852wa/Anime2.5DRig)（MIT）を基にしています。すべてのクレジットは [NOTICE](NOTICE) に記載しています。

ライセンスの対象はコードです。Charamove の名称と `docs/brand/` のロゴは含まれません。
