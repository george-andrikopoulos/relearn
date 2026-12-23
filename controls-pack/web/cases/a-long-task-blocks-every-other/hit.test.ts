// fails: held the event loop
import { test } from 'node:test'; import { withinEachTurn } from '../../tools/loop-watch.ts';
test('sorting a large payload', async () => { await withinEachTurn(100, async () => { const end = performance.now() + 250; while (performance.now() < end) await null; }); });
