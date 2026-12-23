import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check'; import { byteLength, characters, sameText, truncate } from '../../lib/text.ts';
test('never half a character, never longer than the limit, and short text is untouched', async () => {
  await fc.assert(fc.property(fc.string({ unit: 'grapheme' }), fc.integer({ min: 1, max: 20 }), (s, n) => { const t = truncate(s, n); assert.ok(t.isWellFormed(), 'never half'); assert.ok(characters(t).length <= n); if (characters(s).length <= n) assert.equal(t, s); }), { numRuns: 2000 });
  assert.equal(characters('\u{1F468}\u200D\u{1F469}\u200D\u{1F467}').length, 1); assert.equal(byteLength('\u00e9'), 2); assert.ok(sameText('\u00e9', 'e\u0301'));
});
