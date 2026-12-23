import assert from 'node:assert/strict'; import http from 'node:http'; import { test } from 'node:test'; import { weaknesses } from '../../html/csp.mjs';
const GOOD = "default-src 'self'; script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'; require-trusted-types-for 'script'";
test('the policy that the server really sends lets nothing in', async (t) => {
  const s = http.createServer((q, r) => { r.setHeader('content-security-policy', GOOD); r.end(); }).listen(0); t.after(() => { s.closeAllConnections(); s.close(); }); await new Promise((r) => { s.once('listening', r); });
  assert.deepEqual(weaknesses((await fetch('http://127.0.0.1:' + String(s.address().port))).headers.get('content-security-policy')), []);
});
test('each hole has its name', () => {
  const without = (from, to = '') => weaknesses(GOOD.replace(from, to));
  assert.deepEqual(weaknesses(null), ['csp/no-policy']); assert.deepEqual(without("script-src 'self'", "script-src 'self' 'unsafe-inline'"), ['csp/inline-script']); assert.deepEqual(without("script-src 'self'", 'script-src https:'), ['csp/script-from-anywhere']);
  assert.deepEqual(without("script-src 'self'", "script-src 'unsafe-eval'"), ['csp/eval']); assert.deepEqual(without("base-uri 'none'; "), ['csp/base-uri']); assert.deepEqual(without("frame-ancestors 'none'; "), ['csp/frame-ancestors']); assert.deepEqual(without("form-action 'self'; "), ['csp/form-action']); assert.deepEqual(without("; require-trusted-types-for 'script'"), ['csp/trusted-types']);
  assert.deepEqual(without("script-src 'self'", "script-src 'nonce-abc' 'strict-dynamic' https: 'unsafe-inline'"), []);
});
