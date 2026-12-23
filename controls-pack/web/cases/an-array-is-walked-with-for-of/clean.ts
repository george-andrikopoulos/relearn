export function f(xs: readonly number[]): unknown[] {
  for (const [i, x] of xs.entries()) console.log(i, x);
  return [Array.from({ length: 3 }, () => 1), xs.toSpliced(1, 1), xs.at(-1)];
}
