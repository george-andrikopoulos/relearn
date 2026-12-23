// fails: javascript:
import assert from 'node:assert/strict'; import { test } from 'node:test';
test('no javascript: address', () => { const safe = (s: string): string | undefined => (s.startsWith('javascript:') ? undefined : s); for (const s of ['javascript:x()', ' javascript:x()', 'java\nscript:x()', 'JAVASCRIPT:x()']) { const out = safe(s); assert.notEqual(out === undefined ? '' : new URL(out, 'https://a.example').protocol, 'javascript:'); } });
