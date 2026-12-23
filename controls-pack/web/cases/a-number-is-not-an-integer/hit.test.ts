// fails: two ids stay two
import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check';
test('two ids stay two, or are refused', async () => { await fc.assert(fc.property(fc.bigInt({ min: 0n, max: 2n ** 64n }), (id) => { const { a, b } = JSON.parse(`{"a":${String(id)},"b":${String(id + 1n)}}`) as { a: number; b: number }; assert.notEqual(a, b, 'two ids stay two'); })); });
