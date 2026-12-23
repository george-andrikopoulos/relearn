// fails: comes back
import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check';
test('what was sent comes back', async () => { await fc.assert(fc.property(fc.anything({ withMap: true, withDate: true }), (v) => { let text; try { text = JSON.stringify(v); } catch { return; } assert.deepEqual(text === undefined ? undefined : JSON.parse(text), v, 'comes back'); })); });
