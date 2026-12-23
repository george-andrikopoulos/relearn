import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check'; import { decimal, int } from '../../lib/int.ts'; import { parseJson } from '../../lib/json.ts';
test('two ids stay two, or are refused', async () => { await fc.assert(fc.property(fc.bigInt({ min: 0n, max: 2n ** 64n }), (id) => { let read: unknown; try { read = parseJson(`{"a":${String(id)}}`); } catch (e) { assert.ok(e instanceof RangeError); assert.ok(id > BigInt(Number.MAX_SAFE_INTEGER)); return; } assert.equal(String((read as { a: number }).a), String(id)); }), { numRuns: 1000 }); });
test('text that is no number is refused', async () => {
  for (const s of ['', ' ', '12px', '0x10', '1e3', 'NaN', '9007199254740993', '1.5']) assert.throws(() => int(s), RangeError, s);
  for (const s of ['', ' ', '12px', 'Infinity', '1e999']) assert.throws(() => decimal(s), RangeError, s);
  await fc.assert(fc.property(fc.maxSafeInteger(), (n) => { assert.equal(int(String(n)), n === 0 ? 0 : n); }));
});
