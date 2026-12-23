import { characters, truncate } from '../../lib/text.ts';
export const a = (s: string): string => truncate(s, 20);
export const c = (s: string): string => characters(s).toReversed().join('');
export const day = (iso: string): string => iso.slice(0, 10);
