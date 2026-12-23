import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check'; import { instant } from '../../lib/instant.ts';
test('text with no offset is refused', () => { for (const s of ['2026-12-12', '2026-12-12T00:00', '12/12/2026', '2026-13-01T00:00Z', '']) assert.throws(() => instant(s), RangeError); });
test('the offset decides, whatever the machine', async () => {
  await fc.assert(fc.property(fc.date({ min: new Date('1970-01-02T00:00:00Z'), max: new Date('9999-01-01T00:00:00Z'), noInvalidDate: true }), (d) => { assert.equal(instant(d.toISOString()).getTime(), d.getTime()); }));
  assert.equal(instant('2026-12-12T02:00+02:00').getTime(), Date.UTC(2026, 11, 12));
});
