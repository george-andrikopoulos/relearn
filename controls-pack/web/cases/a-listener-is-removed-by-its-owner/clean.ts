import type { EventEmitter } from 'node:events';
import { Scope } from '../../lib/scope.ts';
export function f(save: () => void, emitter: EventEmitter, scope: Scope): void {
  window.addEventListener('resize', save, { signal: scope.signal });
  window.addEventListener('load', save, { once: true });
  scope.keep(new ResizeObserver(() => { save(); }), (o) => { o.disconnect(); }).observe(document.body);
  scope.on(emitter, 'x', save);
}
export function shown(save: () => void): () => void {
  window.addEventListener('scroll', save);
  return () => { window.removeEventListener('scroll', save); };
}
