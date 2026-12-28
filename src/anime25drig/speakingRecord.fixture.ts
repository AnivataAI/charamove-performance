import type { BehaviorQuality, ScheduledBehavior } from '../motion/behavior'
import type { SpeechAccentAnchor, SpeechProsodyPlan } from '../speech/prosody'
import type { TextVisemeCue } from '../speech/textVisemes'
import type { VisemeSpan } from '../speech/visemeTimeline'
import type { Anime25DBehaviorMotionSample, Anime25DMotionUnit } from './behaviorMotion'
import { HumanPerformanceRuntime } from '../motion/humanPerformanceRuntime'
import { MUSIC_MODES } from '../singing/musicSignal'
import { SPEECH_GESTURES, unquotedSpeechText } from '../speech/phraseGestures'
import { speechProsodyTimeline } from '../speech/prosody'
import { Anime25DBehaviorMotionController, completeBehaviorQuality } from './behaviorMotion'
import { resolvePoseResponseScale } from './poseResponse'
import { CoSpeechExpressionController } from './speechExpression'
import { AutoSpeechController } from './speechMotion'

/**
 * Her body as she speaks, as this package moves it, for the other platforms to be held to: how her voice's beats and
 * her music's play out, what they do to her pose, and how quickly she follows. rust/tests/speaking.rs reads it, and
 * speakingRecord.test.ts keeps it what the TypeScript gives. The lines are made up; what a line's beats are is
 * decided elsewhere.
 */
const FORMS = ['accent', 'presence', ...SPEECH_GESTURES] as const

function chances(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}

const QUALITY = ['extent', 'tempo', 'power', 'fluidity', 'directness', 'rebound', 'asymmetry', 'density'] as const
const qualityValues = (quality: Readonly<BehaviorQuality>) => QUALITY.map(key => quality[key])

const gestureValues = (gesture: Anime25DBehaviorMotionSample['coSpeechGesture']) => [gesture.question, gesture.contrast, gesture.laugh, gesture.laughPulse, gesture.hesitate, gesture.tease, gesture['check-in']]

function made(next: () => number): Record<(typeof QUALITY)[number], number> {
  return Object.fromEntries(QUALITY.map(key => [key, next() * 1.9 - 0.1])) as Record<(typeof QUALITY)[number], number>
}

export async function recordSpeaking() {
  const next = chances(20_261_228)
  const range = (low: number, high: number) => low + (high - low) * next()
  const pick = <T>(of: readonly T[]): T => of[Math.floor(next() * of.length)]!
  const beats: unknown[] = []
  const pose: unknown[] = []
  const motion = new Anime25DBehaviorMotionController()
  const speaking = new CoSpeechExpressionController()
  let units: Anime25DMotionUnit[] = []
  let made_ = 0
  let energy: number | null = null
  // Her player's clock and the wall's are apart.
  const wall = (now: number) => 1_000_000 + (now - 3) * 1_000

  const unit = (id: string, start: number): Anime25DMotionUnit => {
    const music = next() < 0.25
    const held = next() < 0.2
    const at = [0]
    for (let i = 0; i < 6; i += 1) at.push(at.at(-1)! + (next() < 0.08 ? 0 : range(30, 260)))
    const [startMs, readyMs, strokeStartMs, strokePeakMs, strokeEndMs, relaxMs, endMs] = at.map(ms => start + ms) as [number, number, number, number, number, number, number]
    return {
      behaviorId: id,
      family: music ? 'music' : 'co-speech',
      form: music ? pick(MUSIC_MODES) : pick(FORMS),
      kind: held ? 'state' : 'oneShot',
      timing: { startMs, readyMs, strokeStartMs, strokePeakMs, strokeEndMs, relaxMs: held ? null : relaxMs, endMs: held ? null : endMs },
      intensity: range(0.1, 1.5),
      quality: completeBehaviorQuality(made(next)),
    }
  }
  const replace = (now: number) => {
    motion.replace(units, wall(now), now)
    beats.push(['replace', now, wall(now), units.map(({ behaviorId, family, form, timing, intensity, quality }) => [
      behaviorId,
      family,
      form,
      [timing.startMs, timing.readyMs, timing.strokeStartMs, timing.strokePeakMs, timing.strokeEndMs, timing.relaxMs, timing.endMs],
      intensity,
      qualityValues(quality),
    ])])
  }
  const plan = (now: number) => {
    const accents: SpeechAccentAnchor[] = []
    for (let offsetMs = range(100, 500); accents.length < 5; offsetMs += range(200, 700))
      accents.push({ textOffset: accents.length * 4, offsetMs, intensity: range(0.4, 1.1), ...(next() < 0.5 ? { gesture: pick([...SPEECH_GESTURES, 'none'] as const) } : {}) })
    const startedAtMs = wall(now) + range(-600, 200)
    const prosody: SpeechProsodyPlan = { utteranceId: `line-${pose.length}`, startedAtMs, durationMs: accents.at(-1)!.offsetMs + 200, accents }
    speaking.setProsody(prosody, now, wall(now))
    pose.push(['line', now, wall(now), startedAtMs, prosody.durationMs, accents.map(accent => [accent.textOffset, accent.gesture ?? null, accent.offsetMs, accent.intensity])])
  }

  let now = 3
  for (let frame = 0; frame < 900; frame += 1) {
    now += pick([1 / 60, 1 / 60, 1 / 90, 1 / 30, 0.09])
    if (next() < 0.06) {
      // Some go on, a few of them turned into another gesture; some are dropped; one or two are new.
      units = units.filter(() => next() < 0.7).map(old => next() < 0.5 ? { ...old, form: old.family === 'music' ? pick(MUSIC_MODES) : pick(FORMS) } : old)
      for (let i = 0; i < 1 + Math.floor(next() * 2); i += 1) units.push(unit(`unit-${made_ += 1}`, wall(now) + range(-150, 250)))
      replace(now)
    } else if (next() < 0.008) {
      motion.clear(now)
      units = []
      beats.push(['clear', now])
    }
    const beating = motion.sample(now)
    const gesture = beating.coSpeechGesture
    const gestures = gestureValues(gesture)
    beats.push(['sample', now, gestures, [beating.coSpeech, beating.coSpeechPower], qualityValues(beating.coSpeechQuality), [beating.music, beating.musicPower], qualityValues(beating.musicQuality), beating.musicMode])

    // She talks for five seconds, rests for one; now by a plan, now by her voice's loudness alone, now by neither.
    const active = now % 6 < 5
    if (frame % 140 === 20) {
      plan(now)
    } else if (frame % 140 === 100 && next() < 0.5) {
      speaking.setProsody(null, now, wall(now))
      pose.push(['line', now, wall(now), null, null, []])
    }
    if (next() < 0.15) energy = next() < 0.15 ? null : range(-0.1, 1.1)
    const words = [next() < 0.9 ? 1 : 0, next() < 0.1 ? next() : 0, next() < 0.1 ? next() : 0] as const
    const offset = speaking.sample(now, active, energy, ...words, beating.coSpeechQuality, gesture)
    pose.push(['sample', now, active, energy, words, qualityValues(beating.coSpeechQuality), gestures, [offset.brow, offset.eyeOpen, offset.angleY, offset.angleZ, offset.body, offset.armY, offset.armPos, speaking.smile]])
  }

  // One let pass and one that is not, both while she talks.
  now = 6 * Math.ceil(now / 6)
  const passed: SpeechProsodyPlan = { utteranceId: 'passed', startedAtMs: wall(now), durationMs: 1_600, accents: [{ textOffset: 0, offsetMs: 300, intensity: 0.9, gesture: 'none' }, { textOffset: 4, offsetMs: 1_100, intensity: 0.9 }] }
  speaking.setProsody(passed, now, wall(now))
  pose.push(['line', now, wall(now), passed.startedAtMs, passed.durationMs, passed.accents.map(accent => [accent.textOffset, accent.gesture ?? null, accent.offsetMs, accent.intensity])])
  const still = motion.sample(now)
  for (let frame = 0; frame < 100; frame += 1) {
    now += 1 / 60
    const offset = speaking.sample(now, true, null, 1, 0, 0, still.coSpeechQuality, still.coSpeechGesture)
    const gesture = still.coSpeechGesture
    pose.push(['sample', now, true, null, [1, 0, 0], qualityValues(still.coSpeechQuality), gestureValues(gesture), [offset.brow, offset.eyeOpen, offset.angleY, offset.angleZ, offset.body, offset.armY, offset.armPos, speaking.smile]])
  }
  // One dropped, and stated again as another gesture while it settles.
  const again: Anime25DMotionUnit = { behaviorId: 'again', family: 'co-speech', form: 'question', kind: 'oneShot', timing: { startMs: wall(now), readyMs: wall(now) + 60, strokeStartMs: wall(now) + 120, strokePeakMs: wall(now) + 200, strokeEndMs: wall(now) + 900, relaxMs: wall(now) + 1_000, endMs: wall(now) + 1_400 }, intensity: 1, quality: completeBehaviorQuality(made(next)) }
  for (const stated of [[again], [], [{ ...again, form: 'tease' }]]) {
    units = stated
    replace(now)
    for (let frame = 0; frame < (stated.length ? 18 : 4); frame += 1) {
      now += 1 / 60
      const beating = motion.sample(now)
      const gesture = beating.coSpeechGesture
      beats.push(['sample', now, gestureValues(gesture), [beating.coSpeech, beating.coSpeechPower], qualityValues(beating.coSpeechQuality), [beating.music, beating.musicPower], qualityValues(beating.musicQuality), beating.musicMode])
    }
  }

  const response = Array.from({ length: 40 }, (_, i) => {
    const moving = Array.from({ length: i % 4 }, () => ({ weight: range(-0.2, 1.2), quality: made(next) }))
    return [moving.map(each => [each.weight, qualityValues(each.quality)]), resolvePoseResponseScale(moving)]
  })
  const styled = (['restrained', 'even', 'open'] as const).flatMap(style => Array.from({ length: 10 }, () => {
    const quality = made(next)
    const performance = new HumanPerformanceRuntime()
    performance.setMotionStyle(style)
    const behavior = { id: 'a', function: 'emphasize', kind: 'oneShot', source: 'coSpeech', resources: [], timing: { start: 'at', strokePeak: 'at', end: 'at' }, form: { family: 'co-speech', id: 'accent' }, intensity: 1, quality } as unknown as ScheduledBehavior
    const { plan } = performance.frame([{ id: 'plan', originMs: 0, pegs: [{ id: 'at', atMs: 1, revision: 0 }], behaviors: [behavior] }], 0)
    return [style, qualityValues(quality), qualityValues(plan!.behaviors[0]!.quality as BehaviorQuality)]
  }))
  const quoted = [
    'plain words, nothing quoted',
    '他说「真的吗？」然后走了',
    '“但是”和‘不过’都不算，"however" 也不算',
    'run `a ? b : c` then\n```\nwhy?\n``` ok?',
    '```never closed? but',
    '『開いたまま？ でも',
    'see https://example.com/a?b=c，好吗？ and http:// alone?',
    'http://a　全角空格后面？',
    '😀「😀？」😀？',
    'tick ` alone',
    '“”""「」``?',
  ].map(text => [text, unquotedSpeechText(text)])
  const heard = Array.from({ length: 30 }, (_, i) => {
    let endsAt = 0
    const spans: VisemeSpan[] = Array.from({ length: i * 4 }, () => ({ viseme: pick(['rest', 'open', 'wide', 'closed'] as const), endsAt: endsAt += range(-0.01, 0.3), emphasis: next() < 0.35 }))
    const seconds = Math.max(0, endsAt + range(-0.4, 0.2))
    return [spans.map(span => [span.endsAt, span.emphasis]), seconds, speechProsodyTimeline(spans, seconds).accents.map(accent => [accent.offsetMs, accent.intensity])]
  })
  // Lines whose shapes are known when she starts them, one of them with no shape at all.
  const lines: unknown[] = []
  // A stressed vowel, a full stop, and the next stressed vowel sooner than two may follow within a phrase.
  const stopped: TextVisemeCue[] = [{ viseme: 'open', duration: 0.05, emphasis: true }, { viseme: 'rest', duration: 0.32, emphasis: false }, { viseme: 'open', duration: 0.3, emphasis: true }]
  for (let i = 0; i < 10; i += 1) {
    const cues: TextVisemeCue[] = i === 9 ? stopped : Array.from({ length: i * 5 }, () => next() < 0.25
      ? { viseme: 'rest', duration: pick([0.05, 0.18, 0.24, 0.32, 0.5]), emphasis: false }
      : { viseme: pick(['closed', 'open', 'wide', 'round', 'narrow'] as const), duration: range(0.015, 0.26), emphasis: next() < 0.4, ...(next() < 0.4 ? { openness: pick([0.65, 0.72]) } : {}) })
    const seed = 77 + i
    const speech = new AutoSpeechController(chances(seed), async () => cues)
    speech.enqueueText('a line')
    await new Promise(setImmediate)
    const frames: unknown[] = []
    for (let at = 2 + i; frames.length < 40 + i * 30; at += pick([1 / 60, 1 / 60, 1 / 30, 0.09])) {
      const pose = speech.sample(at, true)
      frames.push([at, [pose.mouthOpen, pose.mouthWide, pose.mouthRound, pose.mouthNarrow, pose.mouthSeal, pose.phraseActivity, pose.browAccent, pose.headAccent], speech.takePause()])
    }
    lines.push([cues.map(cue => [cue.viseme, cue.duration, cue.emphasis, cue.openness ?? 1]), seed, frames])
  }
  return { beats, pose, response, styled, quoted, heard, lines }
}
