export function f(xs: number[]): unknown[] {
  for (const i in xs) console.log(i); // want no-restricted-syntax @typescript-eslint/no-for-in-array
  delete xs[1]; // want @typescript-eslint/no-array-delete
  return [new Array(3).map(() => 1), Array(3), [1, , 2]]; // want unicorn/no-new-array no-restricted-syntax no-sparse-arrays
}
