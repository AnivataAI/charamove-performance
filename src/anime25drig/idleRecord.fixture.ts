import type { GlancePicker, IdlePicker, ThinkingPicker } from '../figureDirection'
import type { MotionSourceId } from '../motion/channels'
import type { MusicMode } from '../singing/musicSignal'
import type { Anime25DBehaviorMotionSample } from './behaviorMotion'
import type { PoseGate } from './poseGate'
import type { IdleMood, RandomActionName } from './randomAction'
import type { ThinkingMotionPose } from './thinkingMotion'
import { MOTION_SOURCES } from '../motion/channels'
import { AmbientMotionController } from './ambientMotion'
import { applyBehaviorMotionGate, PoseGateController, resolvePoseGate } from './poseGate'
import { RandomActionController } from './randomAction'
import { ThinkingMotionController } from './thinkingMotion'

/**
 * Her idle life as this package moves it, for the other platforms to be held to: her looks, her clips, her thinking
 * pose and how much of each source plays. rust/tests/idle.rs reads it, and idleRecord.test.ts keeps it what the
 * TypeScript gives. Who directs her here only answers whatever covers most of the mechanism: each question it is asked
 * is recorded with its answer, and each chance drawn, for the other side to be asked and to draw the same.
 */
const CLIPS: readonly RandomActionName[] = ['postureShift', 'headDrift', 'shoulderEase', 'softBlink', 'smile', 'curiousTilt', 'ponder', 'hum', 'yawn', 'wink']
const MOODS: readonly (IdleMood | null)[] = [null, 'content', 'relaxed', 'curious', 'pensive']
const MODES: readonly MusicMode[] = ['listen', 'settle', 'sing', 'hum']

/** Chances that come out the same every time. */
function chances(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0
    return state / 0x1_0000_0000
  }
}

type Asked = [question: string, given: readonly unknown[], answer: unknown]

function glancePicker(asked: Asked[], next: () => number): GlancePicker {
  const range = (low: number, high: number) => low + (high - low) * next()
  const answer = <T>(question: string, given: readonly unknown[], value: T): T => {
    asked.push([question, given, value])
    return value
  }
  return {
    firstDelaySeconds: () => answer('first', [], range(0.2, 0.6)),
    resumeDelaySeconds: () => answer('resume', [], range(0.1, 0.4)),
    turnDelaySeconds: speaking => answer('turn', [speaking], range(0, 0.2)),
    lateDelaySeconds: () => answer('late', [], range(0.3, 0.9)),
    choose: moment => answer('choose', [moment.turn, moment.speaking, moment.gazeX, moment.gazeY], {
      gazeX: range(-1, 1),
      gazeY: range(-0.6, 0.6),
      manner: {
        turnShare: range(0.3, 1),
        pace: range(0.4, 1.2),
        rollAndTorso: next() < 0.7,
        rollScale: range(0.3, 2),
        rollWalk: next() < 0.5 ? 0 : range(0.2, 0.9),
        rollReach: range(0.4, 1),
        rollPace: range(0.9, 1.4),
        waitForRoll: next() < 0.5,
        waitForTorso: next() < 0.5,
      },
    }),
    holdSeconds: (moment, choice) => answer('hold', [moment.turn, choice.gazeX], range(0.05, 1.2)),
  }
}

function idlePicker(asked: Asked[], next: () => number): IdlePicker {
  const range = (low: number, high: number) => low + (high - low) * next()
  let count = 0
  const answer = <T>(question: string, given: readonly unknown[], value: T): T => {
    asked.push([question, given, value])
    return value
  }
  return {
    firstDelaySeconds: () => answer('first', [], range(0.2, 0.6)),
    resumeDelaySeconds: displaced => answer('resume', [displaced], range(0.1, 0.5)),
    choose: (last) => {
      const action = CLIPS[count % CLIPS.length]
      const mood = MOODS[(count * 3 + Math.floor(count / CLIPS.length)) % MOODS.length]
      count += 1
      return answer('choose', [last], {
        action,
        durationSeconds: range(1.2, 3.6),
        direction: next() < 0.5 ? -1 as const : 1 as const,
        intensity: range(0.75, 1.25),
        mood,
        restSeconds: range(0, 0.6),
      })
    },
  }
}

function thinkingPicker(asked: Asked[], next: () => number): ThinkingPicker {
  const range = (low: number, high: number) => low + (high - low) * next()
  const answer = <T>(question: string, given: readonly unknown[], value: T): T => {
    asked.push([question, given, value])
    return value
  }
  const pose = (): ThinkingMotionPose => ({
    angleX: range(-0.1, 0.1),
    angleY: range(-0.1, 0.1),
    angleZ: range(-0.1, 0.1),
    eyeX: range(-0.3, 0.3),
    eyeY: range(-0.3, 0.3),
    brow: range(-0.1, 0.1),
    mouthCY: range(-0.1, 0.1),
    mouthCAng: range(-0.1, 0.1),
    mouthScale: range(-0.1, 0.1),
  })
  return {
    start: now => answer('start', [now], range(0.1, 0.3)),
    shift: (now, current, gaze) => answer('shift', [now, thinkingValues(current), gaze.gazeX, gaze.gazeY], { checkIn: next() < 0.3, pose: pose() }),
    holdSeconds: shift => answer('hold', [shift.checkIn], range(0.1, 1)),
  }
}

function thinkingValues(pose: Readonly<ThinkingMotionPose>): number[] {
  return [pose.angleX, pose.angleY, pose.angleZ, pose.eyeX, pose.eyeY, pose.brow, pose.mouthCY, pose.mouthCAng, pose.mouthScale]
}

/** Moments a frame may come at: mostly quick, now and then late, and once so late that looks were missed. */
function* moments(count: number, next: () => number): Generator<number> {
  let now = 0
  for (let index = 0; index < count; index += 1) {
    yield now
    const chance = next()
    now += index === Math.floor(count * 0.6) ? 30 : chance < 0.9 ? 0.016 + chance * 0.07 : chance * 0.6
  }
}

/** What a frame gave, as far as the other side is held to it: its exponentials and sines may end a bit apart. */
function shown(values: readonly number[]): number[] {
  return values.map(value => Math.round(value * 1e12) / 1e12)
}

/** Something that holds for a while, then changes. */
function holding<T>(next: () => number, change: number, pick: () => T): () => T {
  let value = pick()
  return () => {
    if (next() < change) value = pick()
    return value
  }
}

function gateValues(gate: Readonly<PoseGate>): number[] {
  const { ambient, random, groove, thinking, performance, stylized, coSpeech } = gate
  return [
    ...[ambient, random, groove, thinking, performance, stylized, coSpeech].flatMap(w => [w.gaze, w.headBody, w.expression]),
    gate.speechMouth,
    gate.grooveMouth,
  ]
}

function recordLooks() {
  const asked: Asked[] = []
  const drawn: number[] = []
  const draw = chances(11)
  const looks = new AmbientMotionController({ createGlancePicker: () => glancePicker(asked, chances(12)) }, () => {
    const value = draw()
    drawn.push(value)
    return value
  })
  const world = chances(13)
  const enabled = holding(world, 0.03, () => world() < 0.8)
  const speaking = holding(world, 0.04, () => world() < 0.5)
  const frames = Array.from(moments(600, world), (now) => {
    const on = enabled()
    const talks = speaking()
    const pose = looks.sample(now, on, talks)
    return [now, on, talks, shown([pose.angleX, pose.angleY, pose.angleZ, pose.body, pose.eyeX, pose.eyeY]), looks.getLookX()]
  })
  return { asked, drawn, frames }
}

function recordClips() {
  const asked: Asked[] = []
  const clips = new RandomActionController(idlePicker(asked, chances(21)))
  const world = chances(22)
  const enabled = holding(world, 0.01, () => world() < 0.85)
  const blocked = holding(world, 0.015, () => world() < 0.2)
  const frames = Array.from(moments(900, world), (now) => {
    const on = enabled()
    const taken = blocked()
    const f = clips.sample(now, on, taken)
    return [now, on, taken, shown([
      f.angleX, f.angleY, f.angleZ, f.body, f.eyeX, f.eyeY, f.brow, f.browAngSym, f.eyeOpen, f.irisScale, f.eyeSmile,
      f.eyeWide, f.wink, f.mouthForm, f.mouthOpen, f.mouthRound, f.armY, f.armPos, f.ambientScale,
    ]), clips.getActiveAction(), clips.getActiveMood()]
  })
  return { asked, frames }
}

function recordThinking() {
  const asked: Asked[] = []
  const drawn: number[] = []
  const draw = chances(31)
  const thinking = new ThinkingMotionController({ createThinkingPicker: () => thinkingPicker(asked, chances(32)) }, () => {
    const value = draw()
    drawn.push(value)
    return value
  })
  const world = chances(133)
  const enabled = holding(world, 0.03, () => world() < 0.8)
  const gaze = holding(world, 0.05, () => ({ gazeX: world() - 0.5, gazeY: world() - 0.5 }))
  const frames = Array.from(moments(600, world), (now) => {
    const on = enabled()
    const aim = gaze()
    return [now, on, [aim.gazeX, aim.gazeY], shown(thinkingValues(thinking.sample(now, on, aim)))]
  })
  return { asked, drawn, frames }
}

function recordGate() {
  const world = chances(41)
  const gating = new PoseGateController()
  const owner = () => MOTION_SOURCES[Math.floor(world() * MOTION_SOURCES.length)]
  const owners = holding(world, 0.12, (): [MotionSourceId, MotionSourceId, MotionSourceId] => [owner(), owner(), owner()])
  const room = holding(world, 0.12, () => Array.from({ length: 7 }, world))
  const scales = holding(world, 0.12, () => [world() < 0.6 ? 0 : world() * 1.2, world(), world(), world()])
  const beats = holding(world, 0.12, () => [world() < 0.4 ? 0 : world() * 1.3, world() * 1.4, world() < 0.4 ? 0 : world() * 1.3, world() * 1.4])
  const mode = holding(world, 0.12, () => MODES[Math.floor(world() * MODES.length)])
  return Array.from({ length: 300 }, () => {
    const [expression, gaze, headBody] = owners()
    const [glance, random, coSpeech, groove, thinking, speechMouth, grooveMouth] = room()
    const [touch, performance, stylized, randomAmbient] = scales()
    const [voice, voicePower, music, musicPower] = beats()
    const musicMode = mode()
    const elapsed = world() < 0.05 ? 0 : world() * 0.06
    const beat = { coSpeech: voice, coSpeechPower: voicePower, music, musicPower, musicMode }
    const target = applyBehaviorMotionGate(
      resolvePoseGate(
        { mouth: 'idle', expression, gaze, headBody },
        { glance, random, coSpeech, groove, thinking, speechMouth, grooveMouth },
        { touch, performance, stylized, randomAmbient },
      ),
      // (How each beat moves is not read here.)
      beat as Anime25DBehaviorMotionSample,
    )
    return [
      elapsed,
      [expression, gaze, headBody],
      [glance, random, coSpeech, groove, thinking, speechMouth, grooveMouth],
      [touch, performance, stylized, randomAmbient],
      [voice, voicePower, music, musicPower],
      musicMode,
      shown(gateValues(target)),
      shown(gateValues(gating.sample(elapsed, target))),
    ]
  })
}

export function recordIdle() {
  return { looks: recordLooks(), clips: recordClips(), thinking: recordThinking(), gate: recordGate() }
}
