import { type Int, decimal, int } from '../../lib/int.ts';
import { parseJson } from '../../lib/json.ts';
export const page = (n: Int): string => '/page/' + String(n);
export const limit = (q: URLSearchParams): Int => int(q.get('limit') ?? '10');
export const price = (s: string): number => decimal(s);
export const id = 9007199254740993n;
export const isBad = (n: number): boolean => Number.isNaN(n);
export const order = (s: string): unknown => parseJson(s);
