export const a = (xs: number[]): number[] => xs.toSorted(); // want @typescript-eslint/require-array-sort-compare
export const b = (xs: string[]): string[] => xs.sort(); // want @typescript-eslint/require-array-sort-compare unicorn/no-array-sort
export function c(xs: number[]): void { xs.sort((x, y) => x - y); } // want unicorn/no-array-sort
export const d = (xs: number[]): number[] => xs.toSorted((x, y) => x > y); // want TS2345
