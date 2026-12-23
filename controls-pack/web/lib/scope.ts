// [R:a-listener-is-removed-by-its-owner] One owner, one `end()`. What is added here cannot outlive it.
import type { EventEmitter } from 'node:events';

export class Scope implements Disposable {
  readonly #controller = new AbortController();

  /** For `addEventListener`, `ask`, `sleep` and whatever else takes one. */
  get signal(): AbortSignal { return this.#controller.signal; }

  /** Runs when the owner ends, or now if it has ended. */
  defer(cleanUp: () => void): void {
    if (this.signal.aborted) cleanUp();
    else this.signal.addEventListener('abort', cleanUp, { once: true });
  }

  /** A Node emitter ignores a signal, so the scope takes the listener off itself. */
  on(emitter: EventEmitter, event: string, listener: (...args: unknown[]) => void): void {
    if (this.signal.aborted) return;
    emitter.on(event, listener);
    this.defer(() => { emitter.off(event, listener); });
  }

  /** An observer or a subscription: `scope.keep(new ResizeObserver(f), (o) => o.disconnect())`. */
  keep<T>(thing: T, end: (thing: T) => void): T {
    this.defer(() => { end(thing); });
    return thing;
  }

  end(): void { this.#controller.abort(); }
  [Symbol.dispose](): void { this.end(); }
}
