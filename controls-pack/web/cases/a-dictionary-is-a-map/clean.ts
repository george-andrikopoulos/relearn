export function count(words: readonly string[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const word of words) counts.set(word, (counts.get(word) ?? 0) + 1);
  return counts;
}
const handlers: Record<'read' | 'write', number> = { read: 1, write: 2 };
export const pick = (mode: 'read' | 'write'): number => handlers[mode];
export const first = (xs: readonly number[], i: number): number | undefined => xs[i];
export function dump(o: Readonly2): string[] { return Object.entries(o).map(([k, v]) => k + v); }
interface Readonly2 { readonly [key: string]: string }
