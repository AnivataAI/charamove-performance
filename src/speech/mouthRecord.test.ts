import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import test from 'node:test'
import { recordMouth } from './mouthRecord.fixture'

const RECORD = new URL('../../rust/fixtures/mouth.json', import.meta.url)

// The other platforms move her mouth by the Rust in rust/, which is held to this record. When the mouth is meant to
// change, change the Rust with it, and record again: RECORD_MOUTH=1 pnpm test
test('the mouth the other platforms are held to is this one', async () => {
  // One line and one entry a line: a change shows where it is.
  const { sounds, lines, jaw } = await recordMouth()
  const rows = (items: readonly unknown[]) => items.map((item) => JSON.stringify(item)).join(',\n')
  const now = `{"sounds":[\n${rows(sounds)}\n],"lines":[\n${rows(lines)}\n],"loudness":[\n${rows(jaw.loudness)}\n],"articulation":[\n${rows(jaw.articulation)}\n]}\n`
  if (process.env.RECORD_MOUTH) writeFileSync(RECORD, now)
  assert.deepEqual(JSON.parse(readFileSync(RECORD, 'utf8')), JSON.parse(now))
})
