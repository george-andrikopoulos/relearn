import { assertNever } from '../../lib/never.ts';
type Fetched<T> = { kind: 'loading' } | { kind: 'failed'; error: string } | { kind: 'loaded'; data: T };
export function f(s: Fetched<string>): string {
  switch (s.kind) {
    case 'loading': return '';
    case 'failed': return s.error;
    case 'loaded': return s.data;
    default: return assertNever(s);
  }
}
export type Mode = 'read' | 'write';
