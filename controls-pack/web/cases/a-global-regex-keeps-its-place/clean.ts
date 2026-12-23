const HAS_A = /a/;
export const f = (s: string): boolean => HAS_A.test(s);
export const all = (s: string): string[] => [...s.matchAll(/a/g)].map((m) => m[0]);
export const none = (s: string): string => s.replace(/a/g, () => 'b');
export function twice(s: string): string { const re = /a/g; return s.replaceAll(re, 'b'); }
