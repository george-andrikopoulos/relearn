export const a = (xs: readonly number[]): number[] => xs.toSorted((x, y) => x - y);
export const b = (xs: readonly string[]): string[] => xs.toSorted((x, y) => x.localeCompare(y));
