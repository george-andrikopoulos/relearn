// fails: the caller's list
import assert from 'node:assert/strict'; import { test } from 'node:test';
const add = (state: { items: number[] }): { items: number[] } => { const next = { ...state }; next.items.push(1); return next; };
test("the caller's list is untouched", () => { const mine = { items: [0] }; add(mine); assert.deepEqual(mine.items, [0], "the caller's list was changed"); });
