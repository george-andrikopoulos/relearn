// fails: nothing is left
import assert from 'node:assert/strict'; import { getEventListeners } from 'node:events'; import { test } from 'node:test';
test('nothing is left when the owner ends', () => { const page = new EventTarget(); page.addEventListener('x', () => {}); page.removeEventListener('x', () => {}); assert.equal(getEventListeners(page, 'x').length, 0, 'nothing is left'); });
