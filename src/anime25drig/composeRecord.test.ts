import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import test from 'node:test'
import { recordCompose } from './composeRecord.fixture'

const RECORD = new URL('../../rust/fixtures/compose.json', import.meta.url)

// The other platforms land what moves her on her by the Rust in rust/, which is held to this record. When it is meant
// to change, change the Rust with it, and record again: RECORD_COMPOSE=1 pnpm test
test('what moves her landed on her, which the other platforms are held to, is this', () => {
  const now = `[\n${recordCompose().map(frame => JSON.stringify(frame)).join(',\n')}\n]\n`
  if (process.env.RECORD_COMPOSE) writeFileSync(RECORD, now)
  assert.deepEqual(JSON.parse(readFileSync(RECORD, 'utf8')), JSON.parse(now))
})
