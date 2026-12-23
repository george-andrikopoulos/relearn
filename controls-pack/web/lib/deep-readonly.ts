// [R:readonly-is-a-compile-time-promise] Read-only all the way down, for the checker and, in tests, for the program.
type Leaf = string | number | bigint | boolean | symbol | null | undefined | Date | ((...args: never[]) => unknown);
export type DeepReadonly<T> = T extends Leaf ? T
  : T extends ReadonlyMap<infer K, infer V> ? ReadonlyMap<DeepReadonly<K>, DeepReadonly<V>>
  : T extends ReadonlySet<infer V> ? ReadonlySet<DeepReadonly<V>>
  : { readonly [K in keyof T]: DeepReadonly<T[K]> };

/** Freezes plain objects and arrays to the bottom. Give it to your test fixtures: a write then throws. */
export function deepFreeze<T>(value: T): DeepReadonly<T> {
  if (typeof value === 'object' && value !== null && !Object.isFrozen(value)) {
    Object.freeze(value);
    for (const inner of Object.values(value)) deepFreeze(inner);
  }
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- frozen above
  return value as DeepReadonly<T>;
}
