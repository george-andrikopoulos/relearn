// [R:a-type-over-a-union-says-if-it-distributes] Omit and Pick for each member of a union. The rule
// `relearn/flattened-union` asks for them where the plain ones would lose a member.
type KeysOfEach<T> = T extends unknown ? keyof T : never;

export type DistributiveOmit<T, K extends KeysOfEach<T>> = T extends unknown ? Omit<T, K> : never;
export type DistributivePick<T, K extends KeysOfEach<T>> = T extends unknown ? Pick<T, K & keyof T> : never;

/** For a type test: `type _ = Expect<Equal<Result, { .. } | { .. }>>` does not compile when the two differ. Put a union in it. */
// eslint-disable-next-line @typescript-eslint/no-unnecessary-type-parameters -- two generic functions are the only way to ask for sameness
export type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
export type Expect<T extends true> = T;
