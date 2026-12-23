export function count(words: readonly string[]): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const word of words) counts[word] = (counts[word] ?? 0) + 1; // want relearn/dictionary-is-a-map
  return counts;
}
export const knows = (seen: object, key: string): boolean => key in seen; // want relearn/dictionary-is-a-map
export function merge(to: any, from: Map<string, unknown>): void {
  for (const [key, value] of from) to[key] = value; // want relearn/dictionary-is-a-map
}
export const proto = (o: { __proto__: unknown }): unknown => o.__proto__; // want no-proto
export const all = (given: object): object => Object.assign({}, given); // want no-restricted-properties
export const len = (r: Record<string, string>, k: 'a'): number => r[k].length; // want TS2532
