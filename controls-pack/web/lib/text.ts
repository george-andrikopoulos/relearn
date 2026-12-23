// [R:a-string-is-counted-in-code-units] Text cut and counted as people and databases see it.
const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

/** What a person calls a character. */
export const characters = (text: string): string[] => Array.from(segmenter.segment(text), (s) => s.segment);

/** At most `max` characters, the ellipsis included, and never half of one. */
export function truncate(text: string, max: number): string {
  const all = characters(text);
  return all.length <= max ? text : `${all.slice(0, Math.max(0, max - 1)).join('')}\u2026`;
}

/** For a column that counts bytes. */
export const byteLength = (text: string): number => new TextEncoder().encode(text).length;

/** Two spellings of the same letters are one key. */
export const sameText = (a: string, b: string): boolean => a.normalize('NFC') === b.normalize('NFC');
