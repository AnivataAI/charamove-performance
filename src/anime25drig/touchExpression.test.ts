import type { TouchReaction } from '../interaction/touchReaction'
import assert from 'node:assert/strict'
import test from 'node:test'
import { touchExpressionPatch } from './touchExpression'

test('her eyes go to where she is touched, however she takes it', () => {
  for (const form of ['notice', 'accept', 'hesitate', 'withdraw'] satisfies TouchReaction[]) {
    for (const [x, y] of [[0.8, 0.6], [-0.8, -0.6]] as const) {
      // Down is positive for both: a touch's place in the picture, and the eyes'.
      const eyes = touchExpressionPatch(form, 1, { x, y, strokeX: 0, strokeY: 0 }, 0.5)
      assert.ok(eyes.eyeX! * x > 0, `${form}, across: ${eyes.eyeX}`)
      assert.ok(eyes.eyeY! * y > 0, `${form}, down: ${eyes.eyeY}`)
    }
  }
})
