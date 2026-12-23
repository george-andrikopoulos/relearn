// fails: runs never overlap
import assert from 'node:assert/strict'; import { test } from 'node:test'; import { setTimeout as wait } from 'node:timers/promises';
test('runs never overlap', async () => { let running = 0; let most = 0; const id = setInterval(async () => { running += 1; most = Math.max(most, running); await wait(30); running -= 1; }, 5); await wait(100); clearInterval(id); assert.equal(most, 1); });
