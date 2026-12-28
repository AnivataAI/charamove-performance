import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import test from 'node:test'
import { recordHerInteracting } from './interactingRecord.fixture'

const RECORD = new URL('../../rust/fixtures/interacting.json', import.meta.url)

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

// The other platforms take what reaches her by the Rust in rust/, which is held to this record. When it is meant to
// change, change the Rust with it, and record again: RECORD_INTERACTING=1 pnpm test
test('what reaches her, which the other platforms are held to, is this one', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] })
  const rows = Object.entries(await recordHerInteracting(ms => t.mock.timers.tick(ms))).map(([name, items]) => `${JSON.stringify(name)}:[\n${items.map(item => JSON.stringify(item)).join(',\n')}\n]`)
  const now = `{${rows.join(',\n')}}\n`
  if (process.env.RECORD_INTERACTING) writeFileSync(RECORD, now)
  same(JSON.parse(now), JSON.parse(readFileSync(RECORD, 'utf8')), 'record')
})
