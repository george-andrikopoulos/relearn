// node laws.mjs: exits 0 when every law holds. The type half is in the cases, which must not compile.
import assert from 'node:assert/strict';
import http from 'node:http';
import net from 'node:net';
import { Change, clientAddr, fetchOutside, isInside, partner, safeReturn } from './guards.ts';

const base = new URL('https://own.example/app/');
for (const bad of ['//evil.example', '/\\evil.example', '/\t/evil.example', '\\\\evil.example', 'http://own.example/', 'https://own.example:8443/', 'javascript:alert(1)',
  'data:text/html,x', 'blob:https://own.example/1', 'https://u:p@own.example/', 'https://own.example.evil.example/', ['/a', '/b'], undefined]) {
  assert.equal(safeReturn(base, bad), 'https://own.example/', String(bad));
}
assert.equal(safeReturn(base, '/orders?x=1'), 'https://own.example/orders?x=1');
assert.equal(new URL(safeReturn(base, '/.//evil.example')).host, 'own.example');
const alphabet = ['/', '\\', ':', '@', '.', '\t', '\n', ' ', '?', '#', '%2f', 'blob:', 'https:', 'javascript:', 'evil.example', 'own.example', 'a'];
let seed = 1;
const next = (n) => (seed = (seed * 48271) % 2147483647) % n;
for (let i = 0; i < 100_000; i++) {
  const s = Array.from({ length: 1 + next(8) }, () => alphabet[next(alphabet.length)]).join('');
  const got = new URL(safeReturn(base, s));
  assert.ok(got.protocol === 'https:' && got.host === 'own.example' && got.username === '', s);
}
const proxies = new net.BlockList();
proxies.addSubnet('10.0.0.0', 8);
const from = (remoteAddress, xff) => clientAddr({ socket: { remoteAddress }, headers: xff === undefined ? {} : { 'x-forwarded-for': xff } }, proxies);
assert.equal(from('203.0.113.9', '127.0.0.1'), '203.0.113.9');
assert.equal(from('10.0.0.1', '127.0.0.1, 203.0.113.9'), '203.0.113.9');
assert.equal(from('::ffff:10.0.0.1', '1.1.1.1, 203.0.113.9, 10.0.0.2'), '203.0.113.9');
assert.equal(from('10.0.0.1', 'x'), '10.0.0.1');
for (const a of ['127.0.0.1', '169.254.169.254', '100.64.0.1', '::1', '::', '::ffff:127.0.0.1', '64:ff9b::7f00:1', '2002:7f00:1::', 'fd00::1', 'fe80::1']) assert.ok(isInside(a), a);
for (const a of ['8.8.8.8', '2606:4700::1111', '::ffff:8.8.8.8']) assert.ok(!isInside(a), a);
const own = new Set(['https://own.example']);
const may = (m, h) => Change.is(Change.from(m, new Headers(h), own));
assert.ok(may('POST', {}) && may('POST', { origin: 'https://own.example' }) && may('DELETE', { 'sec-fetch-site': 'same-origin' }));
assert.ok(!may('GET', {}) && !may('HEAD', {}) && !may('POST', { origin: 'null' }) && !may('POST', { origin: 'https://evil.example' }) && !may('POST', { 'sec-fetch-site': 'cross-site' }));

let reached = 0;
const target = http.createServer((_, res) => { reached++; res.end(); }).listen(0, '127.0.0.1');
await new Promise((r) => target.once('listening', r));
const port = target.address().port;
const first = http.createServer((_, res) => { res.writeHead(307, { location: `http://127.0.0.1:${port}/` }).end(); }).listen(0, '127.0.0.1');
await new Promise((r) => first.once('listening', r));
for (const host of ['127.0.0.1', 'localhost', 'localhost.', '[::1]', '[::ffff:127.0.0.1]', '2130706433', '0x7f.1', '0', '[::]']) await assert.rejects(fetchOutside(`http://${host}:${port}/`), undefined, host);
const call = partner(new URL(`http://127.0.0.1:${first.address().port}`), 'Bearer s');
assert.equal((await call('/x')).status, 307);
assert.throws(() => call(`http://127.0.0.1:${port}/`));
assert.equal(reached, 0);
target.close(); first.close();
console.log('ts/laws.mjs: every law holds');
