interface Options { readonly onMessage?: (message: string) => void }
export class Client {
  readonly #pending = new Map<string, () => void>();
  readonly #options: Options;
  constructor(options: Options) { this.#options = options; }
  receive(id: string, message: string): void {
    this.#options.onMessage?.(message); // want relearn/callback-last
    this.#pending.get(id)?.();
    this.#pending.delete(id);
  }
}
export function tellAll(listeners: readonly (() => void)[]): void {
  for (const listener of listeners) listener(); // want relearn/callback-last
}
