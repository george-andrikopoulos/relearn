// fails: the next step ran
import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check';
const receive = (handler: (m: string) => unknown, done: () => void): void => { try { handler('m'); done(); } catch { /* the socket stops reading */ } };
test('the next step ran', async () => { await fc.assert(fc.property(fc.anything(), (thrown) => { let ran = false; receive(() => { throw thrown; }, () => { ran = true; }); assert.ok(ran); })); });
