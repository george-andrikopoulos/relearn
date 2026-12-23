import type { EventEmitter } from 'node:events';
import * as fc from 'fast-check';
declare function save(n: number): Promise<void>;
export async function f(xs: number[], emitter: EventEmitter, button: HTMLButtonElement): Promise<void> {
  save(1); // want @typescript-eslint/no-floating-promises
  void save(1); // want @typescript-eslint/no-floating-promises
  xs.forEach(async (x) => { await save(x); }); // want @typescript-eslint/no-misused-promises
  emitter.on('x', async () => { await save(1); }); // want @typescript-eslint/no-misused-promises
  button.addEventListener('click', async () => { await save(1); }, { once: true }); // want @typescript-eslint/no-misused-promises
  if (save(1)) console.log('always'); // want @typescript-eslint/no-misused-promises TS2801
  fc.assert(fc.asyncProperty(fc.integer(), async (n) => { await save(n); })); // want @typescript-eslint/no-floating-promises
  await save(2);
}
export async function g(): Promise<void> { try { return save(1); } catch { console.log('never runs'); } } // want @typescript-eslint/return-await
