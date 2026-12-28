import type { Anime25DDriver } from '@myriad-you/figure-player'
import type { BodyControl, BodyPose, ScoreBeat, ScoreMove } from '@myriad-you/figure-player/contract'
import type { MotionSourceId } from '../motion/channels'
import type { ResolvedScore, SpokenUtterance } from '../motion/scoreTimeline'
import type { PoseKey } from './poseGate'
import { IDENTITY_DRIVER } from '@myriad-you/figure-player'
import { BODY_CONTROLS, CUE_INTENTS, FACE_PRESETS, faceLife, facePose, faceShift, SCORE_MOVES } from '@myriad-you/figure-player/contract'
import { ScoreTimeline } from '../motion/scoreTimeline'
import { mappedControlValue } from './actingField'
import { BODY_CONTROL_DRIVERS, DirectedPoseController } from './directedPose'
import { intentExpressionOffset } from './performanceExpressionShared'
import { POSE_KEYS } from './poseGate'
import { scoreMoveOffsets, scoreMoveSeconds } from './scoreMoves'

/**
 * Her directed, as this package plays it, for the other platforms to be held to. rust/tests/directed.rs reads it, and
 * directedRecord.test.ts keeps it what the TypeScript gives. The looks and how she gets to them are the performance
 * contract's; every other number is made up.
 */
const CONTROLS = Object.keys(BODY_CONTROLS) as BodyControl[]
const LOOKS = ['plain', ...Object.keys(FACE_PRESETS).filter(face => face !== 'plain')]
const SHIFTS = ['ease', 'snap', 'slow', 'pause']
const KINDS = Object.keys(SCORE_MOVES) as ScoreMove['kind'][]
const DIRECTIONS = ['left', 'right', 'up', 'down', 'up-left', 'up-right', 'down-left', 'down-right'] as const
const SIDES = ['left', 'right', 'both'] as const

/** The same draws in the same order as the test's. */
function units(seed: number) {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}
const round = (value: number, places = 4) => Math.round(value * 10 ** places) / 10 ** places
const posed = (pose: BodyPose | null | undefined) => pose ? [Object.entries(pose.targets), pose.transitionMs, pose.holdMs] : null
const moved = (move: ScoreMove | undefined) => move ? [move.kind, move.side ?? null, move.direction ?? null, move.amount, move.count, move.tempo] : null

function someMove(next: () => number): ScoreMove {
  const of = <T>(all: readonly T[]) => all[Math.floor(next() * all.length)]!
  return {
    kind: of(KINDS),
    ...(next() < 0.5 ? { side: of(SIDES) } : {}),
    ...(next() < 0.7 ? { direction: of(DIRECTIONS) } : {}),
    amount: round(0.1 + next() * 0.9),
    count: 1 + Math.floor(next() * 4),
    tempo: round(0.5 + next() * 1.3),
  }
}

function somePose(next: () => number, count: number): BodyPose {
  const targets: Partial<Record<BodyControl, number>> = {}
  for (let i = 0; i < count; i++) {
    const control = CONTROLS[Math.floor(next() * CONTROLS.length)]!
    const { min, max } = BODY_CONTROLS[control]
    targets[control] = round(min + (max - min) * next())
  }
  return { targets, transitionMs: Math.floor(80 + next() * 900), holdMs: next() < 0.5 ? 0 : Math.floor(200 + next() * 1500) }
}

function recordMoves(): unknown[] {
  const next = units(20_261_401)
  return Array.from({ length: 160 }, (_, i) => {
    const move = { ...someMove(next), kind: KINDS[i % KINDS.length]! }
    const seconds = scoreMoveSeconds(move)
    return [moved(move), seconds, [-0.1, 0, 0.04, ...Array.from({ length: 6 }, () => round(next() * seconds)), seconds].map((elapsed) => {
      const out: Partial<Record<BodyControl, number>> = {}
      const share = scoreMoveOffsets(move, elapsed, out)
      return [elapsed, share, Object.entries(out)]
    })]
  })
}

/** What she says, the words the beats are on, and when it is timed: some words come twice, and some not in the first form given. */
const LINES = ['你好呀，今天天气真好，你好好休息。', 'Ｈｅｌｌｏ there, hello again 😀 hello!', 'ｶﾞﾝﾊﾞﾚ、がんばれ、もう一回がんばれ', 'さあ、いこう']
const WORDS = [['你好', '天气', '你好', '休息', '没有'], ['Hello', 'hello', '😀', 'hello', 'there'], ['ガンバレ', 'がんばれ', 'がんばれ'], ['いこう', 'さあ']]

function recordTimelines(): unknown[] {
  const next = units(20_261_402)
  return Array.from({ length: 40 }, (_, run) => {
    const timeline = new ScoreTimeline()
    let now = 1000
    let noted: SpokenUtterance | null = null
    return Array.from({ length: 34 }, (_, i) => {
      now = round(now + next() * (i % 3 ? 160 : 700), 2)
      const line = Math.floor(next() * LINES.length)
      const kind = i === 0 && run % 2 ? 0.9 : next()
      let did: unknown[]
      if (kind < 0.12) {
        const beats: ScoreBeat[] = Array.from({ length: 1 + Math.floor(next() * 5) }, () => ({
          ...(next() < 0.7 ? { text: WORDS[line]![Math.floor(next() * WORDS[line]!.length)]!, atMs: 0 } : { atMs: Math.floor(next() * 3000) }),
          offsetMs: Math.floor(next() * 400 - 200),
          move: { kind: 'nod', amount: 0.5, count: 1, tempo: 1 },
        }))
        const loopMs = next() < 0.2 ? 4000 : null
        const message = next() < 0.9 ? `m${line}` : null
        timeline.set(beats, message, now, loopMs === null ? undefined : { loopMs })
        did = ['set', now, message, loopMs, beats.map(beat => [beat.text ?? null, beat.atMs, beat.offsetMs])]
        if (loopMs !== null) return [...did, scored(timeline.currentStanding())]
      } else if (kind < 0.15) {
        timeline.clear()
        did = ['clear']
      } else {
        const text = LINES[line]!
        // Now and then the last one again, a little off.
        const utterance: SpokenUtterance = noted && next() < 0.5 ? { ...noted, startedAtMs: round(noted.startedAtMs + next() * 3, 2) } : {
          messageKey: `m${line}`,
          utteranceId: `u${line}${Math.floor(next() * 2) + (run % 5 === 0 ? i : 0)}`,
          text,
          startedAtMs: round(now - next() * 600, 2),
          durationMs: next() < 0.4 ? 0 : Math.floor(1200 + next() * 3000),
          accents: Array.from({ length: Math.floor(next() * 4) }, () => ({ textOffset: Math.floor(next() * text.length), offsetMs: Math.floor(next() * 2500), intensity: 1 }))
            .sort((a, b) => a.textOffset - b.textOffset),
        }
        noted = utterance
        timeline.noteUtterance(utterance, now)
        did = ['note', now, utterance.messageKey, utterance.utteranceId, utterance.text, utterance.startedAtMs, utterance.durationMs, utterance.accents.map(accent => [accent.textOffset, accent.offsetMs])]
      }
      return [...did, scored(timeline.current())]
    })
  })
}
const scored = (score: ResolvedScore | null) => score && [score.id, score.beats.map(beat => [Number(beat.id.split(':')[1]), beat.atMs])]

function recordRuns(): unknown[] {
  return Array.from({ length: 9 }, (_, run) => {
    const next = units(20_261_500 + run)
    const of = <T>(all: readonly T[]) => all[Math.floor(next() * all.length)]!
    const seed = 77 + run
    const controller = new DirectedPoseController(units(seed))
    const standing = run % 3 === 2
    controller.setStanding(standing)
    const has = run % 4 === 3 ? CONTROLS.filter(() => next() < 0.7) : CONTROLS
    // Told by capability, as a figure's are.
    const capabilities = new Set(has.map(control => BODY_CONTROLS[control].capability))
    controller.setCapabilities([...capabilities])
    let base = CONTROLS.map(control => control.startsWith('eyeOpen') ? 0.9 : control === 'torsoRise' && run === 4 ? 1.3 : round((next() - 0.5) * 0.4, 3))
    let backHair = 0.8
    let time = round(next() * 20)
    let scores = 0
    let beats: ResolvedScore['beats'] = []
    let standingLast = false
    const steps: unknown[] = [['base', base, backHair]]
    let last: unknown[] | null = null
    // Some hold one look for long; some ask again every time for a pose that runs out, by way of other looks.
    const long = run % 4 === 1
    const insists = run % 4 === 2
    for (let i = 0; i < 130; i++) {
      const now = round(time * 1000 + 5000)
      const chance = long ? 1 : next()
      if (insists && i % 45 === 0) {
        const pose = { ...somePose(next, 8), holdMs: 700 }
        last = ['hold', posed(pose), 'smug', 'pause', ['surprised', 'worried']]
        controller.set(pose, time, 'smug', 'pause', ['surprised', 'worried'])
        steps.push(last)
      } else if (long ? i === 0 : i === 0 || chance < 0.06) {
        const face = long ? LOOKS.filter(look => faceLife(look))[run]! : next() < 0.85 ? of(LOOKS) : null
        const via = next() < 0.35 ? [of(LOOKS), of(LOOKS)].filter(stop => stop !== face) : []
        const pose = next() < 0.7 ? (face ? facePose(face) : null) : next() < 0.7 ? somePose(next, 6) : null
        const shift = of(SHIFTS)
        last = ['hold', posed(pose), face, shift, via]
        controller.set(pose, time, face, shift, via)
        steps.push(last)
      } else if (chance < (insists ? 0.7 : 0.16) && last) {
        // As a host does that hands over what it holds every frame.
        const [, pose, face, shift, via] = last as [string, [Array<[BodyControl, number]>, number, number] | null, string | null, string, string[]]
        controller.set(pose && { targets: Object.fromEntries([...pose[0]].reverse()), transitionMs: pose[1], holdMs: pose[2] }, time, face, shift, via)
        steps.push(last)
      } else if (chance < (insists ? 0.75 : 0.24)) {
        const loopMs = next() < 0.4 ? of([0, 2500, 4000]) : null
        const again = next() < 0.6 && scores > 0 && loopMs === null && !standingLast
        standingLast = loopMs !== null
        if (!again) scores += 1
        // The same score again has its beats at other times.
        beats = again ? beats.map(beat => ({ ...beat, atMs: round(beat.atMs + (next() - 0.3) * 400) })) : Array.from({ length: 1 + Math.floor(next() * 3) }, (_, index) => ({
          id: `${scores}:${index}`,
          atMs: round(now - 100 + next() * 1500),
          ...(next() < 0.6 ? { pose: somePose(next, 3) } : {}),
          ...(next() < 0.7 ? { move: someMove(next) } : {}),
        }))
        controller.setScore({ id: scores, beats, ...(loopMs === null ? {} : { standing: { loopMs } }) }, time, now)
        steps.push(['score', scores, now, loopMs, beats.map(beat => [beat.atMs, posed(beat.pose), moved(beat.move)])])
      } else if (chance < 0.28) {
        const owner = () => of(['performance', 'performance', 'idle', 'coSpeech', run === 5 ? 'preview' : 'mood'] as const satisfies readonly MotionSourceId[])
        const [expression, gaze, headBody] = [owner(), owner(), owner()]
        const touch = next() < 0.6 ? 0 : round(next() * 1.1)
        controller.setPolicy({ mouth: 'idle', expression, gaze, headBody })
        controller.setTouchShare(touch)
        steps.push(['owners', expression, gaze, headBody, touch])
      } else if (chance < 0.32) {
        const intent = of(CUE_INTENTS)
        const out = next() < 0.3 ? 0 : round(next())
        controller.setTransientMotion(intentExpressionOffset(intent, 1), out)
        steps.push(['cues', intent, out])
      } else if (chance < 0.35) {
        base = base.map(value => round(value * 0.7, 3))
        backHair = round(next(), 3)
        steps.push(['base', base, backHair])
      }
      const dt = i % 40 === 39 ? 0.6 : i % 53 === 52 ? 0 : round(0.008 + next() * (long ? 0.6 : 0.05))
      time = round(time + dt)
      const voiced = i % 60 > 38
      const riding = Object.fromEntries(POSE_KEYS.map(key => [key, i % 4 ? 0 : round((next() - 0.5) * 0.2)])) as Record<PoseKey, number>
      const driver: Anime25DDriver = { ...IDENTITY_DRIVER, rearHairSway: backHair }
      CONTROLS.forEach((control, index) => { driver[BODY_CONTROL_DRIVERS[control]] = base[index]! })
      const before = { ...driver }
      controller.setSpeaking(voiced)
      controller.step(dt, time, driver)
      controller.write(driver, voiced, riding)
      steps.push([
        'step',
        dt,
        time,
        voiced,
        i % 4 ? null : POSE_KEYS.map(key => riding[key]),
        CONTROLS.flatMap((control, index) => driver[BODY_CONTROL_DRIVERS[control]] === before[BODY_CONTROL_DRIVERS[control]] ? [] : [[index, driver[BODY_CONTROL_DRIVERS[control]]]]),
        driver.rearHairSway,
        [controller.lidsMoving(), controller.holdsFeeling()],
        [controller.weight('headTurn'), controller.weight('browLift'), controller.weight('gazeHorizontal')],
      ])
    }
    return [seed, standing, CONTROLS.map(control => capabilities.has(BODY_CONTROLS[control].capability)), steps]
  })
}

export function recordHerDirected(): Record<string, unknown[]> {
  return {
    controls: CONTROLS.map((control) => {
      const { min, max, rest = 0 } = BODY_CONTROLS[control] as { min: number, max: number, rest?: number }
      return [control, min, max, rest, [min, -0.6, -0.1, 0, 0.2, 0.5, 0.9, max].map(value => [value, mappedControlValue(control, value)])]
    }),
    kinds: KINDS.map(kind => [kind, SCORE_MOVES[kind].controls]),
    looks: LOOKS.map((face) => {
      const life = faceLife(face)
      return [face, posed(facePose(face)), life && [life.periodMs, life.beats.map(beat => [beat.atMs, posed(beat.pose), moved(beat.move)])]]
    }),
    shifts: SHIFTS.map((name) => {
      const shift = faceShift(name)
      return [name, [shift.durationMs, shift.staggerMs, shift.pauseMs, shift.damping, shift.anticipation, shift.arc, shift.passMs], moved(shift.move)]
    }),
    moves: recordMoves(),
    timelines: recordTimelines(),
    runs: recordRuns(),
  }
}
