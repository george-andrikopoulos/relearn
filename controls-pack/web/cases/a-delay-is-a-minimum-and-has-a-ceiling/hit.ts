import { setTimeout as wait } from 'node:timers/promises'; // want no-restricted-imports
export function f(renew: () => void): void {
  setTimeout(renew, 30 * 24 * 60 * 60 * 1000); // want no-restricted-globals
  globalThis.setTimeout(renew, 1); // want no-restricted-globals
  const id = setInterval(renew, 1000); // want no-restricted-globals
  clearInterval(id);
}
export const signal = AbortSignal.timeout(2 ** 31); // want no-restricted-properties
export { wait };
