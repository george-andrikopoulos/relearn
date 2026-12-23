// The only two ways across the JSON boundary. `no-restricted-properties` refuses JSON.parse and JSON.stringify.
//   [R:json-drops-what-it-cannot-say]       toJson refuses what would vanish or change
//   [R:a-response-is-unknown-until-parsed]  parseJson answers `unknown`, so a schema has to run
//   [R:a-number-is-not-an-integer]          parseJson refuses an integer that `number` would round

type Primitive = string | number | boolean | null;
type Lossy = undefined | bigint | symbol | Date | Error | RegExp | ReadonlyMap<unknown, unknown> | ReadonlySet<unknown> | ArrayBufferView | Promise<unknown> | ((...args: never[]) => unknown);

/** T itself where JSON can say all of it; `never` at each place where it cannot. Interfaces fit too. */
export type Jsonable<T> = unknown extends T ? never
  : T extends Primitive ? T
  : T extends Lossy ? never
  : { [K in keyof T]: Jsonable<T[K]> };

function refuseLossy(this: unknown, key: string, value: unknown): unknown {
  // `value` has been through toJSON already, so a Date looks like a string here: read the holder.
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- JSON.stringify always gives the holder
  const raw = (this as Record<string, unknown>)[key];
  const refuse = (what: string): never => { throw new TypeError(`JSON cannot say ${what}, at "${key}"`); };
  if (raw === undefined || typeof raw === 'function' || typeof raw === 'symbol' || typeof raw === 'bigint') return refuse(typeof raw);
  if (typeof raw === 'number' && !Number.isFinite(raw)) return refuse('NaN or Infinity');
  if (typeof raw === 'object' && raw !== null && !Array.isArray(raw)) {
    const proto: unknown = Object.getPrototypeOf(raw);
    if (proto !== Object.prototype && proto !== null) return refuse(raw.constructor.name);
  }
  return value;
}

/** Throws where `JSON.stringify` would drop or change something. The type refuses most of it before that. */
export function toJson<T>(value: T & Jsonable<T>): string {
  // eslint-disable-next-line no-restricted-properties -- the one place
  return JSON.stringify(value, refuseLossy);
}

/** A big id does not become its neighbour: it is refused, by name. Ask the sender for a string. */
export function parseJson(text: string): unknown {
  // eslint-disable-next-line no-restricted-properties -- the one place
  return JSON.parse(text, (key: string, value: unknown, context: { source?: string } = {}): unknown => {
    if (typeof value === 'number' && !Number.isSafeInteger(value) && /^-?\d+$/.test(context.source ?? '')) throw new RangeError(`the integer at "${key}" is too large for a number`);
    return value;
  });
}
