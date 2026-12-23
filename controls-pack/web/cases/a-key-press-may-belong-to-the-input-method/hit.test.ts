// fails: sent nothing
import assert from 'node:assert/strict'; import { test } from 'node:test';
test('the Enter that picks a word sent nothing', () => { let sent = 0; const handler = (e: { key: string }): void => { if (e.key === 'Enter') sent += 1; }; handler(Object.assign(new Event('keydown'), { key: 'Enter', isComposing: true, keyCode: 229 })); assert.equal(sent, 0, 'sent nothing'); });
