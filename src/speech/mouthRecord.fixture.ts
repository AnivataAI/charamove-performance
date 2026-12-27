import type { SpeechViseme } from './articulation'
import type { AudioVoicing } from './visemeTimeline'
import { pinyin } from 'pinyin-pro'
import { speechArticulationDriverPatch, speechEnergyDriverPatch } from '../anime25drig/speechDriver'
import { estimateVisualSpeechDurationMs, estimateVisualSpeechTailMs, visualSpeechPrefixMs } from './textTiming'
import { compileTextVisemes } from './textVisemes'
import { alignVisemeTimelineToAudio, articulationOnAudio, audioVoicing, textTimeOnAudio } from './visemeTimeline'

/**
 * Her mouth as this package moves it, for the other platforms to be held to: every number here is what the TypeScript
 * gives, to the last bit. rust/tests/mouth.rs reads it, and mouthRecord.test.ts keeps it what the TypeScript gives.
 */
const LINES: readonly (readonly [text: string, locale: string | null])[] = [
  ['', null],
  ['你好，我是小夏。今天过得怎么样？', 'zh-CN'],
  ['他了解情况，喝了水就走了；长大以后，银行行长说：“重庆很重要！”', 'zh'],
  ['女儿五岁，绿色的旅行箱，自己吃四十只柿子……日出。', 'zh-Hans'],
  ['嗯，哦，啊！呃——好的。', null],
  ['重複了兩次，我們一起聽聽看？', 'zh-TW'],
  ['々了了，〇一二三，佚名𠮷野家，㐂。', 'zh'],
  ['おはよう、きょうはいい天気だね！', 'ja'],
  ['ちょっとまって、っていうか、えっっそう？ばかなのっ。', 'ja'],
  ['えっっそう', 'ja'],
  ['えっっそうなんだっっけ', 'ja'],
  ['ちょっとまって', 'ja'],
  ['コーヒーとティーをトゥナイト、ファンタジー、ヴァイオリン。', 'ja-JP'],
  ['しんぶん、さんぽ、あんまり、ほんとう、ねぇ、ありがとぅ、ん。', 'ja'],
  ['ｶﾞｷﾞｸﾞﾊﾟﾋﾟ、ﾔｯﾀｰ！', 'ja'],
  ['ー、三ヶ月と一ヵ所で人々がA社へ。', 'ja'],
  ['おはよう、今日はいい天気だね！', 'zh'],
  ['ふふ、へへ、あはは・・・', 'en'],
  ['Hello, how are you today? I\'m so happy to see you - really.', 'en-US'],
  ['The moon owes a queen; boys, fuzzy words, judge quickly: rhythm!', 'en'],
  ['Don’t eat the pie. Hmmm... xylophone, vow, you, oar, ow, hey, weigh, eie', 'en'],
  ['Café naïve, Straße, ŁÓDŹ, ﬁne ＦＵＬＬ ｗｉｄｔｈ, K 10km', 'en'],
  ['안녕하세요, 오늘은 어때요? 각 한국', 'ko-KR'],
  ['漢字 한국 かな', 'ko'],
  ['Room 101, 3.14 or 2026-12-27; ½ Ⅻ ③ ٣ 1234567890', 'en'],
  ['a\tb\r\nc　d\u00A0e\uFEFFf\u0085g', null],
  ['e\u0301te\u0301 か\u3099き\u3099 はか\u3099', 'ja'],
  ['😀好😀吗👩‍👩‍👧？', 'zh'],
  ['Привет, γειά, שלום, नमस्ते, ไทย', null],
  ['今日はgood morning、明日はMyriad 3Dだよ。', 'ja'],
  ['我喜欢 coffee 和 バナナ，真的。', 'zh'],
  [`${'a'.repeat(1999)}😀bc`, 'en'],
  [`${'好'.repeat(1998)}，！啊`, 'zh'],
  ['一二三四五六七八九十百千万', 'ja'],
]

/** Sound as stretches of a sawtooth: [how many samples, how loud]. Loud enough and quiet stretches make the voicing. */
const SOUNDS: readonly { rate: number, parts: readonly (readonly [count: number, amplitude: number])[] }[] = [
  { rate: 16_000, parts: [[3200, 0], [12_800, 0.4], [4800, 0], [11_200, 0.5], [1600, 0]] },
  { rate: 24_000, parts: [[24_000, 0.3], [2000, 0.001], [9000, 0.3], [4000, 0.002], [30_000, 0.6], [5000, 0], [12_345, 0.2]] },
  { rate: 44_100, parts: [[500, 0], [20_000, 0.8], [6000, 0.02], [40_001, 0.7], [9000, 0.01], [22_050, 0.9]] },
  { rate: 48_000, parts: [[4800, 0]] },
  { rate: 11_025, parts: [[9000, 0.003]] },
  { rate: 8000, parts: [[37, 0.5]] },
  { rate: 8000, parts: [] },
]

const AMOUNTS = [-0.5, 0, 0.05, 0.06, 0.3, 0.77, 0.9, 1, 1.4]
const OPENNESSES = [null, 0, 0.65, 0.72, 1, 1.5, -1]
const VISEMES: readonly SpeechViseme[] = ['rest', 'closed', 'open', 'wide', 'round', 'narrow']

function samplesOf(parts: readonly (readonly [number, number])[]): Float32Array {
  const samples = new Float32Array(parts.reduce((sum, [count]) => sum + count, 0))
  let at = 0
  for (const [count, amplitude] of parts) {
    for (let i = 0; i < count; i += 1) samples[at + i] = (((i * 37) % 200) / 100 - 1) * amplitude
    at += count
  }
  return samples
}

/** The runs a line's Chinese is read in, and how each reads. */
function readings(text: string, locale: string | null) {
  if (locale?.toLowerCase().startsWith('ja')) return []
  const runs = text.normalize('NFKC').slice(0, 2000).match(/\p{Script=Han}+/gu) ?? []
  return runs.map((run) => [run, pinyin(run, { toneType: 'none', type: 'array' })])
}

export async function recordMouth() {
  const sounds = SOUNDS.map(({ rate, parts }) => {
    const samples = samplesOf(parts)
    return { rate, parts, duration: samples.length / rate, voicing: audioVoicing(samples, rate) }
  })
  const lines = []
  for (const [text, locale] of LINES) {
    const cues = await compileTextVisemes(text, locale ?? undefined)
    const prefix = visualSpeechPrefixMs(text, locale ?? undefined)
    lines.push({
      text,
      locale,
      readings: readings(text, locale),
      cues: cues.map((cue) => [cue.viseme, cue.duration, cue.emphasis, cue.openness ?? 1, cue.consonant ?? false, cue.stop ?? false]),
      prefix,
      duration: estimateVisualSpeechDurationMs(text, locale ?? undefined),
      tail: estimateVisualSpeechTailMs(text, locale ?? undefined),
      // The long ones are here for where they are cut.
      onSounds: (text.length > 200 ? [] : sounds).map(({ duration, voicing }) => laid(text, cues, duration, voicing)),
    })
  }
  return {
    sounds,
    lines,
    jaw: {
      loudness: [null, ...AMOUNTS].map((energy) => [energy, mouth(speechEnergyDriverPatch(energy))]),
      articulation: VISEMES.flatMap((viseme) => AMOUNTS.flatMap((amount) => OPENNESSES.map((openness) => [
        viseme,
        amount,
        openness,
        mouth(speechArticulationDriverPatch({ energy: null, viseme, amount, ...(openness === null ? {} : { openness }) })),
      ]))),
    },
  }
}

function laid(text: string, cues: Awaited<ReturnType<typeof compileTextVisemes>>, duration: number, voicing: AudioVoicing | null) {
  const spans = alignVisemeTimelineToAudio(cues, duration, voicing)
  const place = textTimeOnAudio(text, voicing)
  // A few places are enough: between anchors they are on a line.
  const offsets = Array.from({ length: 12 }, (_, i) => Math.round((text.length * i) / 10) - 1)
  return {
    spans: spans.map((span) => [span.viseme, span.endsAt, span.emphasis, span.openness ?? 1]),
    places: place && offsets.map((offset) => [offset, place(offset)]),
    mouths: Array.from({ length: 14 }, (_, i) => {
      const seconds = (duration * i) / 11 - 0.05
      const loudness = ((i * 7) % 12) / 10
      const { viseme, amount, energy, openness } = articulationOnAudio(spans, seconds, loudness)
      return [seconds, loudness, energy, viseme, amount, openness ?? 1]
    }),
  }
}

function mouth(patch: ReturnType<typeof speechArticulationDriverPatch>): number[] {
  return [patch.jaw, patch.mouthWide, patch.mouthRound, patch.mouthNarrow, patch.mouthSeal]
}
