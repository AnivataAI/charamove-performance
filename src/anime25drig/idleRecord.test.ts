import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import test from 'node:test'
import { recordIdle } from './idleRecord.fixture'

const RECORD = new URL('../../rust/fixtures/idle.json', import.meta.url)

// The other platforms move her idle life by the Rust in rust/, which is held to this record. When it is meant to
// change, change the Rust with it, and record again: RECORD_IDLE=1 pnpm test
test('the idle life the other platforms are held to is this one', () => {
  // One entry a line: a change shows where it is.
  const rows = (items: readonly unknown[]) => `[\n${items.map(item => JSON.stringify(item)).join(',\n')}\n]`
  const { looks, clips, thinking, gate } = recordIdle()
  // It is worth comparing with: every question is asked, and more than once where it can be.
  const asked = (part: { asked: readonly (readonly unknown[])[] }, question: string) => part.asked.filter(each => each[0] === question).length
  assert.ok(asked(looks, 'choose') > 15 && asked(looks, 'turn') > 3 && asked(looks, 'resume') > 1 && asked(looks, 'late') > 0)
  assert.ok(asked(clips, 'choose') > 15 && asked(clips, 'resume') > 1)
  assert.ok(asked(thinking, 'shift') > 15 && asked(thinking, 'start') > 1)
  const now = `{"looks":{"drawn":${JSON.stringify(looks.drawn)},"asked":${rows(looks.asked)},"frames":${rows(looks.frames)}},
"clips":{"asked":${rows(clips.asked)},"frames":${rows(clips.frames)}},
"thinking":{"drawn":${JSON.stringify(thinking.drawn)},"asked":${rows(thinking.asked)},"frames":${rows(thinking.frames)}},
"gate":${rows(gate)}}\n`
  if (process.env.RECORD_IDLE) writeFileSync(RECORD, now)
  assert.deepEqual(JSON.parse(readFileSync(RECORD, 'utf8')), JSON.parse(now))
})
