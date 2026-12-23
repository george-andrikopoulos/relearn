// [R:a-long-task-blocks-every-other] In a test: `await withinEachTurn(100, () => handle(theLargestInputAllowed))`.

/** Fails if `work` keeps every other request and timer waiting for longer than `limitMs` at any point. */
export async function withinEachTurn<T>(limitMs: number, work: () => Promise<T>): Promise<T> {
  let last = performance.now();
  let worst = 0;
  let isOn = true;
  const tick = (): void => {
    const now = performance.now();
    worst = Math.max(worst, now - last);
    last = now;
    if (isOn) setImmediate(tick);
  };
  setImmediate(tick);
  try {
    return await work().then((value) => { tick(); if (worst > limitMs) throw new RangeError(`held the event loop for ${worst.toFixed(0)} ms, and ${String(limitMs)} is the limit`); return value; });
  } finally { isOn = false; }
}
