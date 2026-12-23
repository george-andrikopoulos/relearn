// [R:a-discriminated-union-ends-in-never] The last arm of every `switch` and every chain of `if` over a union.
class UnhandledVariant extends Error {}

export function assertNever(x: never): never {
  throw new UnhandledVariant(String(x));
}
