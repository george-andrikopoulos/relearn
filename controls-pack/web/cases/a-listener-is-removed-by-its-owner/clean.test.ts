import assert from 'node:assert/strict'; import { EventEmitter, getEventListeners } from 'node:events'; import { test } from 'node:test'; import { Scope } from '../../lib/scope.ts';
test('nothing is left when the owner ends, whatever it held', () => {
  const page = new EventTarget(); const emitter = new EventEmitter(); let ended = 0; let heard = 0; const scope = new Scope();
  page.addEventListener('x', () => { heard += 1; }, { signal: scope.signal }); scope.on(emitter, 'y', () => { heard += 1; }); scope.keep({}, () => { ended += 1; });
  page.dispatchEvent(new Event('x')); emitter.emit('y'); assert.equal(heard, 2); scope.end(); scope.end();
  page.dispatchEvent(new Event('x')); emitter.emit('y'); assert.equal(heard, 2); assert.equal(ended, 1);
  assert.equal(getEventListeners(page, 'x').length, 0, 'nothing is left'); assert.equal(emitter.listenerCount('y'), 0);
  scope.defer(() => { ended += 1; }); assert.equal(ended, 2, 'added after the end: it ends at once');
});
