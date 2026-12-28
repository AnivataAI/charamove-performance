import type { MeropePerformanceEventDetail } from '@myriad-you/figure-player/contract'
import type { TouchObservation, TouchRegion } from '../interaction/touchGesture'
import type { TouchReaction } from '../interaction/touchReaction'
import type { BehaviorPlan } from './behavior'
import { moodBand } from '@myriad-you/figure-player/contract'
import { FigureChannel } from '../channel'
import { TouchAppraisal } from '../interaction/touchAppraisal'
import { TouchEncounter } from '../interaction/touchEncounter'
import { TouchGestureTracker } from '../interaction/touchGesture'
import { TOUCH_REACTIONS } from '../interaction/touchReaction'
import { NO_TRACE } from '../trace'
import { HumanPerformanceRuntime } from './humanPerformanceRuntime'
import { PerformanceLifecycleController } from './performanceLifecycle'

/**
 * What reaches her and what she is in the middle of, as this package has it, for the other platforms to be held to.
 * rust/tests/interacting.rs reads it, and interactingRecord.test.ts keeps it what the TypeScript gives. Every number
 * is made up. `pass` moves the clock `setTimeout` runs by.
 */
const ROLES = ['start', 'ready', 'strokeStart', 'strokePeak', 'strokeEnd', 'relax', 'end'] as const
const REGIONS = ['hair', 'face', 'body', 'accessory'] as const

function units(seed: number) {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}
const round = (value: number) => Math.round(value * 1e6) / 1e6

interface Given { id: string, at: (number | null)[], extent: number, tempo: number }

function planOf(given: readonly Given[]): BehaviorPlan {
  const peg = (id: string, role: string) => `${id}:${role}`
  return {
    id: 'made-up',
    originMs: 0,
    pegs: given.flatMap(({ id, at }) => at.flatMap((atMs, i) => atMs === null ? [] : [{ id: peg(id, ROLES[i]!), atMs, revision: 0 }])),
    behaviors: given.map(({ id, at, extent, tempo }) => ({
      id, function: 'express', kind: 'oneShot', source: 'performance', resources: ['face.expression'], channels: ['expression'],
      timing: Object.fromEntries(ROLES.map((role, i) => [role, at[i] === null ? null : peg(id, role)])) as never,
      form: { family: 'made-up', id: 'made-up' } as never, intensity: 1, quality: { extent, tempo },
    })),
  }
}

function recordSchedule(): unknown[] {
  const next = units(20_261_311)
  return Array.from({ length: 6 }, () => {
    const runtime = new HumanPerformanceRuntime()
    let now = 1000
    let given: Given[] = []
    return Array.from({ length: 90 }, () => {
      now += Math.floor(next() * 260)
      const does = next()
      if (does < 0.3) {
        let id = 'abcdef'[Math.floor(next() * 6)]!
        const start = now + Math.floor((next() - 0.3) * 500)
        const steps = [0, 60, 40, 80, 90, 500, 400].map((most, i) => i ? Math.floor(next() * most) : 0)
        const at: (number | null)[] = steps.map((_, i) => start + steps.slice(0, i + 1).reduce((sum, step) => sum + step, 0))
        // One in four goes on until it is dropped; one in ten is out of order, and never taken up.
        if (next() < 0.25) {
          at[5] = at[6] = null
        } else if (next() < 0.1) {
          at[3] = at[0]! - 5
          id = 'x'
        }
        given = [...given.filter(other => other.id !== id), { id, at, extent: round(next() < 0.3 ? 0.1 : 0.1 + next() * 1.7), tempo: round(next() < 0.3 ? 0.3 : 0.3 + next() * 1.6) }]
      } else if (does < 0.5 && given.length) {
        const drop = Math.floor(next() * given.length)
        given = given.filter((_, i) => i !== drop)
      } else if (does < 0.72 && given.length) {
        const which = Math.floor(next() * given.length)
        const by = Math.floor((next() - 0.5) * 700)
        const role = Math.floor(next() * 9)
        given = given.map((one, i) => {
          if (i !== which) return one
          const moved = (all: boolean) => one.at.map((at, j) => at === null || (!all && j !== role) ? at : Math.max(0, at + by))
          const at = moved(role > 6)
          const known = at.filter(at => at !== null)
          return { ...one, at: known.every((at, j) => !j || at >= known[j - 1]!) ? at : moved(true) }
        })
      }
      runtime.frame([planOf(given)], now)
      const now2 = now + Math.floor(next() * 3)
      const held = runtime.snapshots(now2).map(one => [one.id, one.phase, [one.startedAtMs, one.readyAtMs, one.strokeStartAtMs,
        one.strokePeakAtMs, one.strokeEndAtMs, one.relaxAtMs, one.endsAtMs], one.remainingMs])
      return [now, given.map(one => [one.id, one.at, one.extent, one.tempo]), now2, held]
    })
  })
}

function recordAdmission(): unknown[] {
  const next = units(20_261_312)
  return Array.from({ length: 4 }, (_, run) => {
    let why = ''
    let takes = true
    let cleared = false
    const channel = new FigureChannel({
      ...NO_TRACE,
      drop: () => { why = 'stale' },
      mark: (_name: string, detail?: Record<string, unknown>) => { why = String(detail?.reason) },
    })
    const controller = new PerformanceLifecycleController({
      applyPerformanceDirective: () => takes,
      clearPerformanceDirective: () => { cleared = true },
    }, channel)
    // The third run fills up the lines cut off that she remembers, the last what she was given: one more than she
    // does, then the second of them again, and the first.
    const full = [150, 250, 35, 131][run]!
    // The second is given much the same again and again.
    const few = run === 1 ? 1 : 3
    return Array.from({ length: full }, (_, i) => {
      const line = run < 2 ? `m${Math.floor(next() * 2 * few)}` : `m${i < full - 2 ? i : full - 1 - i}`
      const does = run < 2 ? next() : run === 2 && i < full - 2 ? 0.1 : 1
      if (does < 0.08) {
        const generation = Math.floor(next() * 3)
        channel.setGeneration(generation)
        return ['turn', generation]
      }
      if (does < 0.2) {
        cleared = false
        controller.handleSpeech({ phase: 'cancel', messageId: line } as never)
        return ['cancel', line, cleared]
      }
      const generation = run > 1 || next() < 0.4 ? undefined : Math.floor(next() * 3)
      const source = run > 1 ? 'reply' : (['reply', 'proactive', 'mood'] as const)[Math.floor(next() * 3)]!
      const messageId = run > 1 || next() < 0.75 ? line : undefined
      const runId = run < 2 && next() < 0.5 ? `r${Math.floor(next() * few)}` : undefined
      const motionIntentId = run < 2 && next() < 0.2 * few ? `i${Math.floor(next() * 5)}` : undefined
      const content = `c${run > 1 ? 0 : Math.floor(next() * few)}`
      takes = run > 1 || next() < 0.9
      why = ''
      controller.handle({ performance: { content }, generation, source, messageId, runId, motionIntentId } as unknown as MeropePerformanceEventDetail)
      return ['performance', i, generation ?? null, source, messageId ?? null, runId ?? null, motionIntentId ?? null, content, takes, why || null]
    })
  })
}

function observed(touch: TouchObservation | null) {
  return touch && [touch.id, touch.phase, touch.gesture, touch.region, touch.durationMs, touch.distance, touch.speed, touch.repeatCount, touch.x, touch.y]
}

async function recordTouching(pass: (ms: number) => void): Promise<unknown[]> {
  const next = units(20_261_313)
  const steps: unknown[] = []
  for (let run = 0; run < 2; run += 1) {
    let now = 1000
    const tracker = new TouchGestureTracker()
    const answers: ((raw: unknown) => void)[] = []
    let asks: unknown = null
    let applied: number | null = null
    const appraisal = new TouchAppraisal({
      request: (touch) => {
        asks = [answers.length + 1, touch.region, touch.gesture, touch.durationMs, touch.repeatCount]
        return new Promise((resolve) => { answers.push(resolve) })
      },
      apply: (revision) => { applied = revision },
      now: () => now,
    })
    let told: unknown = null
    const encounter = new TouchEncounter((over) => {
      told = [now, over.region, over.gesture, over.durationMs, over.repeatCount, over.displayedReaction]
    }, () => now)
    const settle = async () => {
      for (let i = 0; i < 8; i += 1) await Promise.resolve()
    }
    let revision = 1
    let x = 0.5
    let y = 0.5
    let region: TouchRegion = 'hair'
    let kind = 0
    const on = async (does: string, touch: TouchObservation | null, given: unknown[]) => {
      const shown: TouchReaction | null = next() < 0.3 ? null : TOUCH_REACTIONS[Math.floor(next() * 4)]!
      if (touch) {
        asks = null
        if (next() < 0.03) revision += 1
        appraisal.observe(touch, revision)
        encounter.observe(touch, shown)
        await settle()
      }
      steps.push([does, now, given, observed(touch), touch && [revision, shown, asks]])
    }
    const wait = async (ms: number) => {
      told = null
      // One at a time, as timers run by the host's clock.
      for (let left = ms; left > 0; left -= 1) {
        now += 1
        pass(1)
      }
      await settle()
      if (told) steps.push(['told', told])
    }
    for (let contact = 0; contact < 110; contact += 1) {
      // Several in a row are much alike, so that taps follow on taps.
      const alike = contact % 40 > 25 || next() < 0.4
      if (!alike) {
        kind = next()
        if (next() < 0.6) region = REGIONS[Math.floor(next() * 4)]!
      }
      await wait(contact % 12 === 11 ? 26_000 + Math.floor(next() * 5000) : Math.floor(next() * (contact % 40 > 25 ? 500 : 1100)))
      const pointer = Math.floor(next() * 2)
      const sample = (id = pointer, off = false) => ({ pointerId: id, atMs: now, x, y, region: off ? null : region })
      const given = (id = pointer, off = false) => [id, x, y, off ? null : region]
      await on('begin', tracker.begin(sample()), given())
      if (next() < 0.05) await on('begin', tracker.begin(sample()), given())
      const long = kind < 0.4 ? 2 : kind < 0.75 ? 10 : 45
      for (let i = 0; i < long; i += 1) {
        await wait(next() < 0.04 ? 0 : 8 + Math.floor(next() * (long > 40 ? 260 : 130)))
        const far = kind < 0.4 ? 0.045 : kind < 0.5 ? 0.004 : 0.09
        x = round(x + (next() - 0.5) * far)
        y = round(y + (next() - 0.5) * far)
        if (next() < 0.02) region = REGIONS[Math.floor(next() * 4)]!
        const id = next() < 0.02 ? 9 : pointer
        const off = next() < 0.004
        await on('update', tracker.update(sample(id, off)), given(id, off))
        if (answers.length && next() < 0.05) {
          const number = next() < 0.8 ? answers.length : 1 + Math.floor(next() * answers.length)
          applied = null
          answers[number - 1]!({ reaction: 'accept' })
          await settle()
          steps.push(['answer', now, number, applied])
        }
      }
      if (next() < 0.1) await on('cancel', tracker.cancel(now), [])
      else await on('end', tracker.end(sample()), given())
    }
    steps.push(['anew', now])
  }
  return steps
}

export async function recordHerInteracting(pass: (ms: number) => void): Promise<Record<string, unknown[]>> {
  return {
    bands: [0, 10, 10.5, 54.9, 55, 70, 100].flatMap(mood => [0, 54.9, 55, 100].map(arousal => [mood, arousal, moodBand(mood, arousal)])),
    schedule: recordSchedule(),
    admission: recordAdmission(),
    touching: await recordTouching(pass),
  }
}
