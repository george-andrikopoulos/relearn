// [R:a-delay-is-a-minimum-and-has-a-ceiling] A delay that would overflow cannot be made, and runs do not overlap.
import type { Brand } from './brand.ts';

/** From 0 to 2147483647 ms, about 24.8 days. Above that every timer fires at once. */
export type Delay = Brand<number, 'Delay'>;
const CEILING = 2 ** 31 - 1;

export function delay(ms: number): Delay {
  if (!(ms >= 0 && ms <= CEILING)) throw new RangeError('a timer cannot wait that long: store the due time and look for it');
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- the line above is the check
  return ms as Delay;
}

/** Rejects when the signal aborts. */
export function sleep(ms: Delay, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    signal?.throwIfAborted();
    const stop = (): void => { clearTimeout(timer); reject(signal?.reason instanceof Error ? signal.reason : new Error('aborted')); };
    // eslint-disable-next-line no-restricted-globals -- the one place
    const timer = setTimeout(() => { signal?.removeEventListener('abort', stop); resolve(); }, ms);
    signal?.addEventListener('abort', stop, { once: true });
  });
}

/** Runs `work`, waits, and runs it again. The next run never starts before the last has ended. */
export async function repeat(work: () => Promise<void> | void, every: Delay, signal: AbortSignal): Promise<void> {
  while (!signal.aborted) {
    await work();
    await sleep(every, signal).catch((e: unknown) => { if (!signal.aborted) throw e; });
  }
}

/** `AbortSignal.timeout` has the same ceiling. */
export const timeLimit = (ms: Delay): AbortSignal => AbortSignal.timeout(ms); // eslint-disable-line no-restricted-properties -- one of the two places
