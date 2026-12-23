import { delay, repeat, sleep } from '../../lib/timers.ts';
export async function f(poll: () => Promise<void>, signal: AbortSignal): Promise<void> {
  await sleep(delay(100), signal);
  await repeat(poll, delay(5000), signal);
}
