// fails: no payment is lost
import assert from 'node:assert/strict'; import { test } from 'node:test'; import { setTimeout as wait } from 'node:timers/promises';
test('no payment is lost', async () => { let balance = 100; const pay = async (n: number): Promise<void> => { const old = balance; await wait(1); balance = old - n; }; await Promise.all([pay(30), pay(50)]); assert.equal(balance, 20, 'no payment is lost'); });
