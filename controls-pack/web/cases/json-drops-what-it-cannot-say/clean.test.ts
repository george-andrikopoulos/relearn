import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check'; import { parseJson, toJson } from '../../lib/json.ts';
const send = toJson as (value: unknown) => string;
test('what was sent comes back, or nothing was sent', async () => {
  let sent = 0; await fc.assert(fc.property(fc.anything({ withMap: true, withSet: true, withDate: true, withBigInt: true, withNullPrototype: true, withTypedArray: true }), (v) => { let text; try { text = send(v); } catch (e) { assert.ok(e instanceof TypeError); return; } sent += 1; assert.deepEqual(plain(parseText(text)), plain(v)); }), { numRuns: 3000 }); assert.ok(sent > 100, String(sent));
  for (const v of [undefined, NaN, Infinity, new Date(), new Map(), new Set(), new Error('x'), 1n, () => 1, { a: undefined }, [undefined], Symbol('x'), { a: [new Date()] }]) assert.throws(() => send(v), TypeError);
  assert.deepEqual(parseJson(send({ a: [1, null, 'x', { b: true }] })), { a: [1, null, 'x', { b: true }] });
});
const parseText = (t: string): unknown => JSON.parse(t);
/** Null prototypes and -0 are not what this law is about. */
const plain = (v: unknown): unknown => (Array.isArray(v) ? v.map(plain) : typeof v === 'object' && v !== null ? Object.entries(v).map(([k, x]) => [k, plain(x)]) : Object.is(v, -0) ? 0 : v);
