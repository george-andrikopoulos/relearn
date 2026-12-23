// fails: never half
import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check';
test('never half a character', async () => { await fc.assert(fc.property(fc.string({ unit: 'grapheme' }), fc.nat(20), (s, n) => { assert.ok(s.slice(0, n).isWellFormed(), 'never half'); }), { numRuns: 2000 }); });
