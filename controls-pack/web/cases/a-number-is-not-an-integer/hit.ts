import type { Int } from '../../lib/int.ts';
export const page = (n: Int): string => '/page/' + String(n);
export const limit = (q: URLSearchParams): number => Number(q.get('limit')); // want relearn/text-to-number
export const size = (s: string): number => parseInt(s, 10); // want relearn/text-to-number
export const port = (s: string): number => +s; // want relearn/text-to-number
export const id = 9007199254740993; // want no-loss-of-precision
export const isBad = (n: number): boolean => n === NaN; // want use-isnan TS2845
export const order = (s: string): unknown => JSON.parse(s); // want no-restricted-properties
page(3.5); // want TS2345
