import type { Anime25DDriver } from '@myriad-you/figure-player'
import type { SingingGroovePose } from '../singing/singingGroove'
import type { AmbientPose } from './ambientMotion'
import type { PerformanceExpressionOffset } from './performanceExpression'
import type { PoseGate } from './poseGate'
import type { RandomActionFrame } from './randomAction'
import type { CoSpeechExpressionOffset } from './speechExpression'
import type { AutoSpeechPose } from './speechMotion'
import type { StylizedExpressionMotion } from './stylizedExpressionMotion'
import type { ThinkingMotionPose } from './thinkingMotion'
import { IDENTITY_DRIVER } from '@myriad-you/figure-player'
import { applyAnime25DComposedPose, applyAnime25DSpeechExtras, applyAnime25DStylizedExpression, resolveAnime25DStylizedTargets } from './driverComposition'
import { expressiveEyeOpenOffset } from './expressiveMotionEnvelope'
import { zeroOccupancyOffset } from './poseCompositor'
import { POSE_KEYS } from './poseGate'

/**
 * What moves her landed on her, as this package lands it, for the other platforms to be held to. rust/tests/compose.rs
 * reads it, and composeRecord.test.ts keeps it what the TypeScript gives. Every number is made up.
 */
const FACE = ['lidL', 'lidR', 'irisScale', 'browTilt', 'browTiltL', 'browTiltR', 'eyeSmile', 'eyeWide', 'eyeDizzy', 'eyeSqueeze', 'eyeCry', 'anger', 'speechless', 'maniac', 'silly', 'lovestruck', 'lipCurve', 'jaw', 'mouthWide', 'mouthRound', 'mouthNarrow', 'mouthSeal', 'mouthCY', 'mouthCAng', 'mouthScale', 'bust'] as const
/** Those that only run from 0. */
const UNSIGNED: ReadonlySet<string> = new Set(['eyeSmile', 'eyeWide', 'eyeDizzy', 'eyeSqueeze', 'eyeCry', 'anger', 'speechless', 'maniac', 'silly', 'lovestruck', 'jaw', 'mouthWide', 'mouthRound', 'mouthNarrow', 'mouthSeal'])
const POSE_FIELDS = ['headYaw', 'headPitch', 'headRoll', 'bodyLean', 'armY', 'armPos', 'gazeX', 'gazeY', 'browLift'] as const
const CLIP = ['angleX', 'angleY', 'angleZ', 'body', 'eyeX', 'eyeY', 'brow', 'browAngSym', 'eyeOpen', 'irisScale', 'eyeSmile', 'eyeWide', 'wink', 'mouthForm', 'mouthOpen', 'mouthRound', 'armY', 'armPos'] as const
const THINKING = ['angleX', 'angleY', 'angleZ', 'eyeX', 'eyeY', 'brow', 'mouthCY', 'mouthCAng', 'mouthScale'] as const
const ACTING = ['angleY', 'angleZ', 'body', 'armY', 'armPos', 'eyeX', 'eyeY', 'brow', 'browAngSym', 'eyeOpen', 'irisScale', 'eyeSmile', 'eyeWide', 'eyeDizzy', 'eyeSqueeze', 'eyeCry', 'mouthForm', 'anger', 'speechless', 'maniac', 'silly', 'lovestruck', 'bust'] as const
const STICKER = ['angleX', 'angleY', 'angleZ', 'body', 'eyeX', 'eyeY', 'brow', 'browAngSym', 'browAngL', 'browAngR', 'eyeOpen', 'irisScale', 'mouthForm', 'mouthOpen', 'mouthCY', 'mouthCAng', 'mouthScale', 'lovestruckMouthOpen', 'lovestruckMouthRound', 'lovestruckMouthScale'] as const
const SOURCES = ['ambient', 'random', 'groove', 'thinking', 'performance', 'stylized', 'coSpeech'] as const
const SHOWN = ['anger', 'speechless', 'maniac', 'silly', 'lovestruck'] as const

function chances(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}

export function recordCompose(): unknown[] {
  const next = chances(20_261_229)
  const signed = (reach: number) => next() < 0.3 ? 0 : (next() * 2 - 1) * reach
  const made = <K extends string>(keys: readonly K[], reach: number) => Object.fromEntries(keys.map(key => [key, signed(reach)])) as Record<K, number>
  const values = <K extends string>(keys: readonly K[], of: Readonly<Record<K, number>>) => keys.map(key => of[key])
  const weight = () => next() < 0.15 ? 0 : next() < 0.2 ? 1 : next() * 1.2 - 0.1

  return Array.from({ length: 160 }, (_, i) => {
    // Now gentle, now more than she can show.
    const reach = [0.15, 0.4, 0.9, 1.6][i % 4]!
    const target: Anime25DDriver = { ...IDENTITY_DRIVER }
    for (const field of [...POSE_FIELDS, ...FACE]) {
      if (next() < 0.5) target[field] = field === 'bust' ? next() * 4 : UNSIGNED.has(field) ? next() : IDENTITY_DRIVER[field] + signed(1)
    }
    // A lid all but shut, which nothing opens a little.
    if (i % 5 === 0) target.lidL = next() * 0.12
    const before = [values(POSE_FIELDS, target), values(FACE, target)]

    const weights = Object.fromEntries(SOURCES.map(source => [source, { gaze: weight(), headBody: weight(), expression: weight() }])) as unknown as Omit<PoseGate, 'speechMouth' | 'grooveMouth'>
    const gate: PoseGate = { ...weights, speechMouth: weight(), grooveMouth: weight() }
    const ambient: AmbientPose = made(['angleX', 'angleY', 'angleZ', 'body', 'eyeX', 'eyeY'], reach)
    const randomAction: RandomActionFrame = { ...made(CLIP, reach), ambientScale: 1 }
    const groove = made(POSE_KEYS, reach) as unknown as SingingGroovePose
    const thinking: ThinkingMotionPose = made(THINKING, reach)
    const idleSway = made(['angleX', 'angleY', 'angleZ', 'body'], reach)
    const performance: PerformanceExpressionOffset = made(ACTING, reach)
    const stylized = made(STICKER, reach) as unknown as StylizedExpressionMotion
    const coSpeech = made(['brow', 'eyeOpen', 'angleY', 'angleZ', 'body', 'armY', 'armPos'], reach) as CoSpeechExpressionOffset

    const shown = resolveAnime25DStylizedTargets({ anger: 0, speechless: 0, maniac: 0, silly: 0, lovestruck: 0 }, target, performance)
    const riding = zeroOccupancyOffset()
    applyAnime25DComposedPose(target, gate, { ambient, randomAction, groove, thinking, idleSway, performance, stylized, coSpeech }, zeroOccupancyOffset(), riding)
    const posed = [values(POSE_FIELDS, target), values(FACE, target)]

    const rest = next() * 1.2 - 0.1
    applyAnime25DStylizedExpression(target, performance, stylized, rest, gate.performance.expression, gate.stylized.expression)
    const mouth = Array.from({ length: 5 }, () => next() < 0.5 ? 0 : next())
    const smile = next() < 0.5 ? 0 : next()
    // As the composer gives her voice to her face.
    const plays = gate.coSpeech.expression
    const eyes = { brow: coSpeech.brow * plays, eyeOpen: coSpeech.eyeOpen * plays, angleY: coSpeech.angleY * gate.coSpeech.headBody }
    eyes.eyeOpen += expressiveEyeOpenOffset(eyes)
    const [mouthOpen, mouthWide, mouthRound, mouthNarrow, mouthSeal] = mouth
    applyAnime25DSpeechExtras(target, { mouthOpen, mouthWide, mouthRound, mouthNarrow, mouthSeal } as AutoSpeechPose, eyes, smile * plays)

    return {
      before,
      gate: [...SOURCES.map(source => [gate[source].gaze, gate[source].headBody, gate[source].expression]), [gate.speechMouth, gate.grooveMouth, 0]],
      looking: values(['angleX', 'angleY', 'angleZ', 'body', 'eyeX', 'eyeY'], ambient),
      clip: values(CLIP, randomAction),
      groove: values(POSE_KEYS, groove as unknown as Record<(typeof POSE_KEYS)[number], number>),
      thinking: values(THINKING, thinking),
      sway: values(['angleX', 'angleY', 'angleZ', 'body'], idleSway),
      acting: values(ACTING, performance as Record<(typeof ACTING)[number], number>),
      sticker: values(STICKER, stylized),
      speaking: values(['brow', 'eyeOpen', 'angleY', 'angleZ', 'body', 'armY', 'armPos'], coSpeech),
      shown: values(SHOWN, shown),
      riding: values(POSE_KEYS, riding),
      posed,
      rest,
      mouth,
      smile,
      after: values(FACE, target),
    }
  })
}
