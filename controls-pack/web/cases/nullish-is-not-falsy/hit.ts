export const a = (o: { retries?: number }): number => o.retries || 3; // want @typescript-eslint/prefer-nullish-coalescing
export const b = (n: number): number => n || 3; // want @typescript-eslint/strict-boolean-expressions
export const c = (s: string): string => (s ? s : 'none'); // want @typescript-eslint/strict-boolean-expressions
export const d = (o: { on?: boolean }): boolean => o.on || true; // want @typescript-eslint/prefer-nullish-coalescing
export function e(x: number | undefined, s: string): number { if (!x) return 0; return s == '' ? 1 : x; } // want @typescript-eslint/strict-boolean-expressions eqeqeq
export const h = (n: number): number => { let k = n; k ||= 3; return k; }; // want no-restricted-syntax
export const i = (n: number): boolean => Boolean(n); // want no-restricted-syntax
export const j = (xs: number[]): number[] => xs.filter(Boolean); // want no-restricted-syntax
export const k = (n: number): boolean => !!n; // want @typescript-eslint/strict-boolean-expressions
export const f = (xs: string[]): number => { while (xs.length) xs = xs.slice(1); return 0; }; // want @typescript-eslint/strict-boolean-expressions
