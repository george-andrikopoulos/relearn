import { type Guarded, guard } from '../../lib/guard.ts';
interface Options { readonly onMessage?: (message: string) => void }
export class Client {
  readonly #pending = new Map<string, () => void>();
  readonly #tell: Guarded<[string]>;
  constructor(options: Options) { this.#tell = guard(options.onMessage, console.error); }
  receive(id: string, message: string): void {
    this.#tell(message);
    this.#pending.get(id)?.();
    this.#pending.delete(id);
  }
}
interface Column { onDelete(rule: string): Column }
export function table(column: Column): void { column.onDelete('CASCADE'); column.onDelete('SET NULL'); }
export function last(steps: string[], onDone: () => void): void {
  console.log(steps.length);
  onDone();
}
