// fails: text with no offset
import assert from 'node:assert/strict'; import { test } from 'node:test';
test('text with no offset is refused', () => { assert.throws(() => { if (Number.isNaN(new Date('2026-12-12T00:00').getTime())) throw new RangeError('no'); }); });
