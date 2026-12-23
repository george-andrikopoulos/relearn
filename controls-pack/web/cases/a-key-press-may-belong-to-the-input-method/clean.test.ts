import assert from 'node:assert/strict'; import { test } from 'node:test'; import { ownKey } from '../../lib/own-key.ts';
test('only a key that picks no word arrives, in every browser and in React', () => {
  let sent = 0; const handler = ownKey((e: { key: string; keyCode: number }) => { if (e.key === 'Enter') sent += 1; });
  const composing = [{ key: 'Enter', isComposing: true, keyCode: 229 }, { key: 'Enter', isComposing: false, keyCode: 229 }, { key: 'Enter', keyCode: 13, nativeEvent: { isComposing: true } }];
  for (const e of composing) handler(e); assert.equal(sent, 0, 'sent nothing');
  handler({ key: 'Enter', keyCode: 13 }); assert.equal(sent, 1);
});
