// [R:state-read-before-an-await-is-stale-after-it] State that several async calls change.
type NotAPromise<T> = T extends PromiseLike<unknown> ? never : T;

/** The new value is made from the current one with no wait between, because `change` cannot be async. */
export class Shared<T> {
  #now: T;
  constructor(start: T) { this.#now = start; }
  get now(): T { return this.#now; }
  update<R extends T>(change: (now: T) => R & NotAPromise<R>): T {
    this.#now = change(this.#now);
    return this.#now;
  }
}

/** Only the newest request answers: `run` aborts the one before it, and gives undefined if a newer one came. */
export class Latest {
  #controller: AbortController | undefined;
  async run<T>(work: (signal: AbortSignal) => Promise<T>): Promise<T | undefined> {
    this.#controller?.abort();
    const mine = new AbortController();
    this.#controller = mine;
    try {
      const value = await work(mine.signal);
      return mine.signal.aborted ? undefined : value;
    } catch (error) {
      if (mine.signal.aborted) return undefined;
      throw error;
    }
  }
}

/** Loads once, however many ask at the same time, and tries again after a failure. */
export function once<T>(load: () => Promise<T>): () => Promise<T> {
  let running: Promise<T> | undefined;
  return () => {
    running ??= load().catch((error: unknown) => { running = undefined; throw error; });
    return running;
  };
}
