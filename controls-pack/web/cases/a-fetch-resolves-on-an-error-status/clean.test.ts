import assert from 'node:assert/strict'; import http from 'node:http'; import type { AddressInfo } from 'node:net'; import { test } from 'node:test'; import { HttpError, ask, askJson } from '../../lib/http.ts';
test('a 500 is a failure, silence is a TimeoutError, and a body that stalls is one too', async (t) => {
  const s = http.createServer((q, r) => { if (q.url === '/500') { r.statusCode = 500; r.end('{}'); } else if (q.url === '/ok') r.end('{"a":1}'); else if (q.url === '/stall') { r.writeHead(200); r.write('{'); } }).listen(0);
  t.after(() => { s.closeAllConnections(); s.close(); }); await new Promise((r) => s.once('listening', r)); const base = 'http://127.0.0.1:' + String((s.address() as AddressInfo).port);
  await assert.rejects(ask(base + '/500'), (e) => e instanceof HttpError && e.status === 500);
  await assert.rejects(ask(base + '/silent', { limitMs: 50 }), { name: 'TimeoutError' });
  await assert.rejects(askJson(base + '/stall', { limitMs: 50 }), { name: 'TimeoutError' });
  const c = new AbortController(); const p = ask(base + '/silent', { signal: c.signal }); c.abort(); await assert.rejects(p, { name: 'AbortError' });
  assert.deepEqual(await askJson(base + '/ok'), { a: 1 });
});
