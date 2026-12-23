import assert from 'node:assert/strict'; import { test } from 'node:test'; import * as fc from 'fast-check'; import { guard } from '../../lib/guard.ts';
const flush = async (): Promise<void> => { await new Promise((r) => { setImmediate(r); }); };
test('whatever a handler throws or rejects with, the next step runs and the reporter hears it once', async () => {
  await fc.assert(fc.asyncProperty(fc.anything(), fc.boolean(), fc.boolean(), async (thrown, isAsync, reporterFails) => {
    const heard: unknown[] = []; let ran = false;
    const tell = guard(isAsync ? async () => { throw thrown; } : () => { throw thrown; }, (e) => { heard.push(e); if (reporterFails) throw new Error('logger'); });
    tell(); ran = true; await flush();
    assert.ok(ran); assert.equal(heard.length, 1); assert.ok(Object.is(heard[0], thrown));
  }));
});
