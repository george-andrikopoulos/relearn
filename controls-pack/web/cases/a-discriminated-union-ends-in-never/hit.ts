export interface Fetched<T> { loading: boolean; error?: string; data?: T } // want relearn/state-as-flags
export type Result = { success: boolean; data: string | null; reason: string }; // want relearn/state-as-flags
type Shape = { kind: 'a' } | { kind: 'b' } | { kind: 'c' };
export function f(s: Shape): number {
  switch (s.kind) { // want @typescript-eslint/switch-exhaustiveness-check
    case 'a': return 1;
    case 'b': return 2;
  }
  return 0;
}
export function late(s: Shape): number {
  switch (s.kind) { // want @typescript-eslint/switch-exhaustiveness-check
    case 'a': return 1;
    default: return 2;
  }
}
export enum Mode { Read, Write } // want no-restricted-syntax TS1294
