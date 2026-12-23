import { test } from 'node:test'; import { withinEachTurn } from '../../tools/loop-watch.ts';
test('the same work, giving way to others', async () => { await withinEachTurn(100, async () => { for (let i = 0; i < 25; i++) { const end = performance.now() + 5; while (performance.now() < end); await new Promise((r) => { setImmediate(r); }); } }); });
