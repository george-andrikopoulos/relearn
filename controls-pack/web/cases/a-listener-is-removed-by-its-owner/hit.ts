import type { EventEmitter } from 'node:events';
interface Feed { subscribe(f: () => void): () => void }
export function f(save: () => void, feed: Feed, emitter: EventEmitter, signal: AbortSignal): void {
  window.addEventListener('resize', save); // want relearn/listener-has-an-owner
  window.addEventListener('resize', save, { passive: true }); // want relearn/listener-has-an-owner
  window.removeEventListener('resize', () => { save(); }); // want unicorn/no-invalid-remove-event-listener
  new ResizeObserver(() => { save(); }).observe(document.body); // want relearn/listener-has-an-owner
  feed.subscribe(save); // want relearn/listener-has-an-owner
  emitter.on('x', save, { signal }); // want relearn/listener-has-an-owner TS2554
}
