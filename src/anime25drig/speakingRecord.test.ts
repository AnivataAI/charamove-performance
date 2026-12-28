import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import test from 'node:test'
import { recordSpeaking } from './speakingRecord.fixture'

const RECORD = new URL('../../rust/fixtures/speaking.json', import.meta.url)

/** Exponentials, powers and sines may differ in their last bits from one machine to the next. */
function same(ours: unknown, recorded: unknown, at: string): void {
  if (typeof ours === 'number' && typeof recorded === 'number') {
    assert.ok(Math.abs(ours - recorded) < 1e-12 * Math.max(1, Math.abs(recorded)), `${at}: ${ours}, recorded as ${recorded}`)
  } else if (typeof ours === 'object' && typeof recorded === 'object' && ours && recorded) {
    assert.deepEqual(Object.keys(ours), Object.keys(recorded), at)
    for (const [key, value] of Object.entries(ours)) same(value, (recorded as Record<string, unknown>)[key], `${at}.${key}`)
  } else {
    assert.equal(ours, recorded, at)
  }
}

// The other platforms move her as she speaks by the Rust in rust/, which is held to this record. When it is meant to
// change, change the Rust with it, and record again: RECORD_SPEAKING=1 pnpm test
test('her body as she speaks, which the other platforms are held to, is this one', async () => {
  const rows = (items: readonly unknown[]) => `[\n${items.map(item => JSON.stringify(item)).join(',\n')}\n]`
  const { beats, pose, response, styled, quoted, heard, lines } = await recordSpeaking()
  const now = `{"beats":${rows(beats)},\n"pose":${rows(pose)},\n"response":${rows(response)},\n"styled":${rows(styled)},\n"quoted":${rows(quoted)},\n"heard":${rows(heard)},\n"lines":${rows(lines)}}\n`
  if (process.env.RECORD_SPEAKING) writeFileSync(RECORD, now)
  same(JSON.parse(now), JSON.parse(readFileSync(RECORD, 'utf8')), 'record')
})
