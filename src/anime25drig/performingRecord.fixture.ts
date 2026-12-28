import type { Anime25DDriver } from '@myriad-you/figure-player'
import type { PerformanceCue, PerformanceDirective } from '@myriad-you/figure-player/contract'
import type { BehaviorQuality } from '../motion/behavior'
import type { Anime25DMotionUnit } from './behaviorMotion'
import type { StylizedExpressionMotion } from './stylizedExpressionMotion'
import { IDENTITY_DRIVER } from '@myriad-you/figure-player'
import { BASELINE_EXPRESSIONS, CUE_INTENTS, performanceCuePriority, POSTURES } from '@myriad-you/figure-player/contract'
import { DEFAULT_FRONT_HAIR_SWAY, DEFAULT_REAR_HAIR_SWAY } from '@myriad-you/figure-player/internals'
import { TOUCH_REACTIONS } from '../interaction/touchReaction'
import { compilePerformanceBehaviorPlan } from '../motion/performanceBehaviorPlan'
import { scheduledCueFromUnit } from './performanceCueSchedule'
import { baselineExpressionOffset, PerformanceExpressionController } from './performanceExpression'
import { intentExpressionOffset, OFFSET_KEYS } from './performanceExpressionShared'
import { baselineDriverPatch } from './performanceMotion'
import { StylizedExpressionMotionController } from './stylizedExpressionMotion'
import { touchExpressionPatch } from './touchExpression'

/**
 * Her performing, as this package plays it, for the other platforms to be held to. rust/tests/performing.rs reads it,
 * and performingRecord.test.ts keeps it what the TypeScript gives. Every number is made up.
 */
const FACES = ['anger', 'speechless', 'maniac', 'silly', 'lovestruck'] as const
const MOTION = [
  ...FACES, 'brow', 'browAngL', 'browAngR', 'browAngSym', 'eyeOpen', 'eyeX', 'eyeY', 'irisScale', 'mouthForm', 'mouthOpen',
  'mouthCY', 'mouthCAng', 'mouthScale', 'maniacUpperMouthPulse', 'maniacHeadPulse', 'sillyEyeScale', 'sillyIrisOffsetXL',
  'sillyIrisOffsetYL', 'sillyIrisOffsetXR', 'sillyIrisOffsetYR', 'sillyMouthOpen', 'sillyHeadPulse', 'lovestruckHeartScale',
  'lovestruckFaceScale', 'lovestruckDroolOffsetY', 'lovestruckMouthOpen', 'lovestruckMouthRound', 'lovestruckMouthScale',
  'lovestruckHeadPulse', 'angleX', 'angleY', 'angleZ', 'body', 'ambientScale', 'angerMarkScale', 'angerMarkOffsetY',
  'angerMarkRotation', 'speechlessSweatScale', 'speechlessSweatOffsetX', 'speechlessSweatOffsetY', 'speechlessSweatRotation',
] as const satisfies readonly (keyof StylizedExpressionMotion)[]
const QUALITY = ['extent', 'tempo', 'power', 'fluidity', 'directness', 'rebound', 'asymmetry', 'density'] as const
const BASE = ['browLift', 'browTilt', 'eyeCry', 'eyeDizzy', 'eyeSqueeze', ...FACES] as const

function units(seed: number) {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}
/** Six places are plenty for a made-up number, and the record is read by people too. */
const round = (value: number) => Math.round(value * 1e6) / 1e6
const offset = (of: Partial<Record<(typeof OFFSET_KEYS)[number], number>>) => OFFSET_KEYS.map(key => of[key] ?? 0)

function recordStickers(): unknown[] {
  const next = units(20_261_301)
  return Array.from({ length: 7 }, (_, run) => {
    const controller = new StylizedExpressionMotionController()
    let seconds = run * 3.7
    let wanted = [0, 0, 0, 0, 0]
    return Array.from({ length: 60 }, (_, i) => {
      if (i % 12 === 0) {
        // Each on its own, then several at once, now and then none.
        wanted = run < 5 ? FACES.map((_, face) => face === run && i % 48 !== 36 ? round(0.4 + next() * 0.8) : 0) : FACES.map(() => next() < 0.4 ? round(next() * 1.2) : 0)
      }
      seconds = round(seconds + (i % 20 === 19 ? 0.4 : 0.008 + next() * 0.05))
      const [anger, speechless, maniac, silly, lovestruck] = wanted as [number, number, number, number, number]
      const motion = controller.sample(seconds, anger, speechless, maniac, silly, lovestruck)
      return [seconds, wanted, MOTION.map(key => motion[key])]
    })
  })
}

function recordCues(): unknown[] {
  return CUE_INTENTS.flatMap(intent => [0, 0.2, 0.55, 1, 1.25, 1.6].map((intensity) => {
    const quality = Object.fromEntries(QUALITY.map(key => [key, 1])) as unknown as BehaviorQuality
    const unit: Anime25DMotionUnit = {
      behaviorId: 'a', family: 'performance', form: intent, kind: 'oneShot', intensity, quality,
      timing: { startMs: 0, readyMs: 0, strokeStartMs: 0, strokePeakMs: 0, strokeEndMs: 0, relaxMs: null, endMs: null },
    }
    return [intent, intensity, offset(intentExpressionOffset(intent, intensity)), offset(scheduledCueFromUnit(unit, 0, 0)!.offset)]
  }))
}

function recordTouches(): unknown[] {
  const next = units(20_261_302)
  return TOUCH_REACTIONS.flatMap(reaction => Array.from({ length: 14 }, (_, i) => {
    const signed = () => i === 0 ? 0 : round((next() * 2 - 1) * 1.2)
    const contact = { x: signed(), y: signed(), strokeX: signed(), strokeY: signed(), caress: signed() }
    const amount = round(0.2 + next() * 1.2)
    const age = i === 1 ? -1 : round(next() * [0.2, 0.8, 5][i % 3]!)
    return [reaction, amount, [contact.x, contact.y, contact.strokeX, contact.strokeY, contact.caress], age, offset(touchExpressionPatch(reaction, amount, contact, age))]
  }))
}

function recordBearings(): unknown[] {
  return BASELINE_EXPRESSIONS.flatMap(expression => POSTURES.flatMap(posture => [0.1, 0.62, 1, 1.5].map((motionEnergy) => {
    const baseline = { expression, posture, motionEnergy, attention: 0.5 }
    const hair = baselineDriverPatch(baseline)
    return [expression, posture, motionEnergy, offset(baselineExpressionOffset(baseline)), [hair.rearHairSway! / DEFAULT_REAR_HAIR_SWAY, hair.fhAmp! / DEFAULT_FRONT_HAIR_SWAY, hair.soft]]
  })))
}

function recordPlans(): unknown[] {
  const next = units(20_261_303)
  return Array.from({ length: 80 }, (_, run) => {
    const cues = Array.from({ length: 1 + Math.floor(next() * 4) }, (): PerformanceCue => ({
      intent: CUE_INTENTS[Math.floor(next() * CUE_INTENTS.length)]!,
      atMs: Math.floor(next() * (run % 2 ? 600 : 2_500)),
      intensity: round(0.2 + next() * 1.2),
      tempo: round(0.5 + next() * 1.1),
      fadeInMs: Math.floor(60 + next() * 500),
      fadeOutMs: Math.floor(60 + next() * 900),
      interrupt: (['replace', 'if-lower', 'queue'] as const)[Math.floor(next() * 3)]!,
    }))
    const motionEnergy = round(0.2 + next() * 1.2)
    const origin = 4_000 + run * 10
    const directive: PerformanceDirective = {
      phase: 'reaction', moodRevision: 0, motionStyle: 'even',
      plan: { baseline: { expression: 'steady', posture: 'neutral', attention: 0.5, motionEnergy }, cues },
    }
    const plan = compilePerformanceBehaviorPlan(directive, origin, 'p')
    const at = new Map(plan.pegs.map(peg => [peg.id, peg.atMs]))
    return [
      cues.map(cue => [cue.intent, cue.atMs, cue.intensity, cue.tempo, cue.fadeInMs, cue.fadeOutMs, cue.interrupt, performanceCuePriority(cue.intent)]),
      origin,
      motionEnergy,
      plan.behaviors.map(({ form, timing, resources, quality }) => [
        form.id,
        (['start', 'ready', 'strokeStart', 'strokePeak', 'strokeEnd', 'relax', 'end'] as const).map(role => at.get(timing[role]!)),
        QUALITY.map(key => quality![key]),
        resources,
      ]),
    ]
  })
}

function recordPerforming(): unknown[] {
  const next = units(20_261_304)
  const steps: unknown[] = []
  const quality = () => Object.fromEntries(QUALITY.map(key => [key, round(0.3 + next())])) as unknown as BehaviorQuality
  let id = 0
  const made = (nowMs: number): Anime25DMotionUnit => {
    const touch = next() < 0.35
    const start = Math.round(nowMs - 60 + next() * 260)
    const peak = start + Math.round(next() * 260)
    const relax = peak + Math.round(next() * 700)
    const open = touch ? next() < 0.8 : next() < 0.1
    const signed = () => round(next() * 2 - 1)
    return {
      behaviorId: `u${id++}`,
      family: touch ? 'touch' : 'performance',
      form: touch ? TOUCH_REACTIONS[Math.floor(next() * 4)]! : CUE_INTENTS[Math.floor(next() * CUE_INTENTS.length)]!,
      kind: 'oneShot',
      timing: { startMs: start, readyMs: start, strokeStartMs: start, strokePeakMs: peak, strokeEndMs: peak, relaxMs: open ? null : relax, endMs: open ? null : relax + Math.round(next() * 500) },
      intensity: round(0.2 + next() * 1.2),
      quality: quality(),
      ...(touch ? { touch: { x: signed(), y: signed(), strokeX: signed(), strokeY: signed(), caress: round(next()) } } : {}),
    }
  }
  const given = (unit: Anime25DMotionUnit) => [
    unit.behaviorId, unit.family, unit.form,
    [unit.touch?.x ?? 0, unit.touch?.y ?? 0, unit.touch?.strokeX ?? 0, unit.touch?.strokeY ?? 0, unit.touch?.caress ?? 0],
    [unit.timing.startMs, unit.timing.readyMs, unit.timing.strokeStartMs, unit.timing.strokePeakMs, unit.timing.strokeEndMs, unit.timing.relaxMs, unit.timing.endMs],
    unit.intensity, QUALITY.map(key => unit.quality[key]),
  ]
  for (let run = 0; run < 6; run++) {
    const controller = new PerformanceExpressionController()
    steps.push(['new'])
    let seconds = run * 2
    let playing: Anime25DMotionUnit[] = []
    let base: Partial<Anime25DDriver> = {}
    for (let i = 0; i < 90; i++) {
      seconds = round(seconds + 0.01 + next() * 0.06)
      // Her frames are a little ahead of her clock, not the same from one to the next.
      const nowMs = 50_000 + Math.round(seconds * 1_000)
      const told = next()
      if (told < 0.2) {
        // Some stay as they are, some are restated otherwise, some are dropped, some are new.
        playing = playing.filter(() => next() < 0.7).map((unit) => {
          if (next() < 0.5) return unit
          const other = made(nowMs)
          return unit.family === 'touch' && next() < 0.6
            ? { ...unit, form: next() < 0.5 ? unit.form : TOUCH_REACTIONS[Math.floor(next() * 4)]!, touch: { x: round(next()), y: 0.1, strokeX: 0.2, strokeY: -0.3, caress: 0.4 } }
            : { ...other, behaviorId: unit.behaviorId }
        })
        while (playing.length < 1 + next() * 2) playing.push(made(nowMs))
        controller.playBehaviorUnits(playing, seconds, nowMs)
        steps.push(['play', seconds, nowMs, playing.map(given)])
      } else if (told < 0.23) {
        controller.stopBehaviors(seconds)
        steps.push(['stop', seconds])
      } else if (told < 0.27) {
        const attention = next() < 0.3 ? null : round(next() * 1.2)
        controller.setBearingAttention(attention)
        steps.push(['attend', attention])
      }
      if (i % 15 === 0) {
        base = Object.fromEntries(BASE.map(key => [key, next() < 0.75 ? 0 : key.startsWith('brow') ? round(next() * 1.6 - 0.8) : round(next() * 0.7)]))
      }
      const speaking = Math.floor(i / 20) % 3 === 1
      const asked = offset(controller.sample(round(seconds + 0.004), { ...IDENTITY_DRIVER, ...base }, speaking))
      const quality = controller.getActiveQuality()
      const seen = controller.getSampledTouch()
      steps.push(['sample', round(seconds + 0.004), BASE.map(key => base[key] ?? 0), speaking, asked,
        [controller.getAmbientMotionScale(), controller.getActiveLevel(), controller.getFeelingLevel(), controller.getThinkingLevel(), controller.getTouchShare()],
        quality && QUALITY.map(key => quality[key]), seen && [seen.behaviorId, seen.reaction]])
    }
  }
  return steps
}

export function recordHerPerforming(): Record<string, unknown[]> {
  return { stickers: recordStickers(), cues: recordCues(), touches: recordTouches(), bearings: recordBearings(), plans: recordPlans(), performing: recordPerforming() }
}
