import { assertNever } from '../../lib/never.ts';
type Shape = { kind: 'a' } | { kind: 'b' } | { kind: 'c'; n: number };
export function f(s: Shape): number {
  if (s.kind === 'a') return 1;
  if (s.kind === 'b') return 2;
  return assertNever(s); // want TS2345
}
export const n = (s: Shape): number => s.n; // want TS2339
