// fails: csp/
import assert from 'node:assert/strict'; import { test } from 'node:test'; import { weaknesses } from '../../html/csp.mjs';
test('the policy lets nothing in', () => { assert.deepEqual(weaknesses("default-src * 'unsafe-inline'"), []); });
