// A small service that passes every probe, and that fails one of them when it is given a fault. It proves the suite:
// sample() must be silent, and sample('x') must be reported by the probe of x and by no other.
// It is also the example of a target: see the object at the end.
import http from 'node:http';
import { gunzipSync } from 'node:zlib';
import { fetchOutside, safeReturn, status } from '../ts/guards.ts';
import { send } from './probe.mjs';

const ORIGINS = new Set(['https://app.own.example']);
const PUBLIC = 'https://own.example/';
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

export async function sample(fault) {
  const bad = (f) => fault === f;
  const orders = [];
  const ledger = [];
  const done = new Map(); // key -> { body, answer: Promise }
  const hits = new Map();
  let next = 1;
  let stopping = false;
  const users = { 'Bearer a': 'a', 'Bearer b': 'b' };

  const json = (res, code, body, headers = {}) => { res.writeHead(code, { 'content-type': 'application/json', 'cache-control': 'private, no-store', ...headers }).end(JSON.stringify(body)); };
  const fail = (res, kind, more = {}) => json(res, status({ kind }), { code: kind, ...more });
  async function read(req) {
    let text = '';
    if (req.headers['content-encoding'] !== undefined) req.setEncoding('latin1');
    for await (const d of req) { text += d; if (text.length > 10_000 && !bad('every-request-has-a-limit')) return undefined; }
    return text;
  }
  function parse(text) {
    let v;
    try { v = JSON.parse(text); } catch { return undefined; }
    if (bad('a-request-is-parsed-before-the-handler')) return v && typeof v === 'object' ? { item: String(v.item), n: Number(v.n) } : undefined;
    const known = v !== null && typeof v === 'object' && Object.keys(v).sort().join() === 'item,n';
    return known && typeof v.item === 'string' && Number.isInteger(v.n) && v.n > 0 ? v : undefined;
  }
  async function act(order, left) {
    await wait(10);
    if (bad('a-handler-stops-when-its-client-leaves') && left()) return undefined;
    ledger.push(order.id);
    await wait(30);
    if (bad('a-handler-stops-when-its-client-leaves') && left()) return undefined; // charged, and never recorded
    orders.push(order);
    return { status: 201, body: { id: order.id, item: order.item, n: order.n } };
  }

  async function handle(req, res) {
    const raw = req.url;
    let url;
    try { url = new URL(raw, PUBLIC); } catch { return fail(res, 'not_found'); }
    // One form: the path is decoded once, here. What is not in that form exists nowhere.
    let path = url.pathname;
    const plain = /^\/[a-z0-9/-]*$/.test(raw.split('?')[0]);
    let who = users[req.headers.authorization];
    if (bad('a-path-has-one-form-before-it-is-judged')) {
      if (raw.startsWith('/admin') && !who) return fail(res, 'not_signed_in');
      try { path = decodeURIComponent(path).toLowerCase(); } catch { return fail(res, 'not_found'); }
      if (path === '/admin') who ??= 'nobody';
    } else if (!plain) return fail(res, 'not_found');

    const { host } = req.headers;
    const port = server.address().port;
    if (path === '/local') {
      const own = [`127.0.0.1:${port}`, `localhost:${port}`];
      const origin = req.headers.origin;
      if (!bad('a-local-server-checks-host-and-origin') && (!own.includes(host) || (origin !== undefined && !own.includes(origin.replace(/^http:\/\//, ''))) || req.headers['sec-fetch-site'] === 'cross-site')) return json(res, 403, {});
      return json(res, 200, { local: true });
    }
    const { origin } = req.headers;
    if (origin !== undefined) {
      if (bad('a-cross-origin-grant-names-its-origins')) { res.setHeader('access-control-allow-origin', origin); res.setHeader('access-control-allow-credentials', 'true'); }
      else if (ORIGINS.has(origin)) { res.setHeader('access-control-allow-origin', origin); res.setHeader('access-control-allow-credentials', 'true'); res.setHeader('vary', 'Origin'); }
    }
    if (path === '/login') {
      const to = url.searchParams.get('next');
      const naive = to?.startsWith('/') && !to.startsWith('//') ? to : '/';
      return res.writeHead(303, { location: bad('a-return-address-is-parsed-before-it-is-followed') ? naive.replaceAll(/[\n\r]/g, '') : safeReturn(new URL(PUBLIC), to) }).end();
    }
    if (path === '/limited') {
      const by = bad('a-forwarded-address-is-a-claim') ? (req.headers['x-forwarded-for'] ?? 'x') : req.socket.remoteAddress;
      hits.set(by, (hits.get(by) ?? 0) + 1);
      return hits.get(by) > 20 ? json(res, 429, {}, { 'retry-after': '60' }) : json(res, 200, {});
    }
    if (path === '/hello') {
      const de = req.headers['accept-language'] === 'de';
      return json(res, 200, { text: de ? 'Hallo' : 'Hello' }, { 'cache-control': 'public, max-age=60', ...(bad('a-shared-cache-keys-on-all-that-shaped-the-answer') ? {} : { vary: 'accept-language' }) });
    }
    if (path === '/uploads') {
      const type = url.searchParams.get('type');
      if (bad('an-uploaded-file-is-not-a-page-of-yours')) return res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' }).end('x');
      const own = type === 'image/png' || type === 'image/svg+xml' ? type : 'application/octet-stream';
      return res.writeHead(200, { 'content-type': own, 'cache-control': 'no-store', 'x-content-type-options': 'nosniff', 'content-security-policy': "default-src 'none'; sandbox" }).end('x');
    }
    if (path === '/busy') return json(res, bad('a-status-says-who-must-act') ? 200 : 503, { error: 'busy' }, { 'retry-after': '1' });
    if (path === '/broken') return bad('an-error-answer-hides-the-cause') ? json(res, 500, { error: 'SQLITE_ERROR: no such table: users' }) : fail(res, 'internal', { reference: crypto.randomUUID() });
    if (path === '/slow') { await wait(400); return json(res, 200, {}); }
    if (path === '/stream') { res.writeHead(200, { 'cache-control': 'no-store' }); res.write('.'); streams.add(res); return undefined; }

    if (!who && !(bad('a-signed-in-user-is-a-type') && path === '/me')) return ['/orders', '/me', '/admin', '/fetch'].includes(path) ? fail(res, 'not_signed_in') : fail(res, 'not_found');
    if (path === '/me' && req.method === 'GET') return json(res, 200, { name: who, ...(bad('an-answer-is-not-the-database-row') ? { password_hash: 'x' } : {}) });
    if (path === '/admin' && req.method === 'GET') return json(res, 200, { admin: true });
    if (path === '/fetch' && req.method === 'POST') {
      const to = JSON.parse(await read(req)).url;
      try { return json(res, 200, { got: bad('a-server-checks-the-address-it-connects-to') && !/127\.0\.0\.1|localhost/i.test(to) ? (await fetch(to)).status : (await fetchOutside(to)).status }); } catch { return json(res, 422, { code: 'refused' }); }
    }
    if (path === '/orders' && req.method === 'GET') {
      const change = bad('a-get-changes-nothing') && req.headers['idempotency-key'];
      if (change) { ledger.push(next); orders.push({ id: next++, item: 'x', n: 1 }); }
      const asked = url.searchParams.get('limit') ?? '50';
      const limit = Number(asked);
      if (!Number.isInteger(limit) || limit < 1) return fail(res, 'shape', { field: 'limit' });
      if (bad('a-list-comes-in-pages')) { const at = Number(url.searchParams.get('after') ?? 0); const all = orders.toReversed().slice(at, at + Math.min(limit, 50)); return json(res, 200, { items: all, next: at + limit < orders.length ? `after=${at + limit}` : undefined }); }
      if (limit > 50) return fail(res, 'shape', { field: 'limit' });
      const after = Number(url.searchParams.get('after') ?? Infinity);
      const rows = orders.filter((o) => o.id < after).sort((a, b) => b.id - a.id).slice(0, limit + 1);
      const more = rows.length > limit;
      rows.length = Math.min(rows.length, limit);
      return json(res, 200, { items: rows, next: more ? `after=${rows.at(-1).id}` : undefined });
    }
    if (path === '/orders' && req.method === 'POST') {
      const site = req.headers['sec-fetch-site'];
      if ((origin !== undefined && !ORIGINS.has(origin)) || site === 'cross-site') return json(res, 403, { code: 'foreign' });
      const text = await read(req);
      if (text === undefined) return json(res, 413, { code: 'too_large' }, { connection: 'close' });
      let plain = text;
      if (req.headers['content-encoding'] !== undefined) {
        if (req.headers['content-encoding'] !== 'gzip') return json(res, 415, { code: 'encoding' });
        const loose = bad('a-size-limit-counts-the-unpacked-bytes');
        try { plain = gunzipSync(Buffer.from(text, 'latin1'), loose ? {} : { maxOutputLength: 10_000 }).toString(); } catch { return json(res, 413, { code: 'too_large' }); }
      }
      const body = parse(plain);
      if (!body) return fail(res, 'shape');
      const key = req.headers['idempotency-key'];
      if (!key) return json(res, 400, { code: 'key_missing' });
      let left = false;
      res.on('close', () => { left = !res.writableFinished; });
      const start = () => act({ id: next++, ...body }, () => left);
      if (bad('a-retried-request-acts-once')) { const a = await start(); return a && json(res, a.status, a.body); }
      const known = done.get(key);
      if (known && known.body !== text) return json(res, 422, { code: 'key_reused' });
      const entry = known ?? { body: text, answer: start() };
      done.set(key, entry); // no await since get: one of ten sets it
      const a = await entry.answer;
      return a && json(res, a.status, a.body);
    }
    return ['/orders', '/me', '/admin', '/fetch'].includes(path) ? json(res, 405, {}) : fail(res, 'not_found');
  }

  const streams = new Set();
  const limits = bad('every-request-has-a-limit') ? { headersTimeout: 0, requestTimeout: 0 } : { headersTimeout: 1500, requestTimeout: 5000, connectionsCheckingInterval: 200 };
  const server = http.createServer(limits, (req, res) => { handle(req, res).catch(() => { if (!res.headersSent) fail(res, 'internal'); }); });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  let end;
  const ended = new Promise((r) => { end = r; });
  server.on('close', end);
  const stop = () => {
    if (stopping) return;
    stopping = true;
    if (bad('a-server-finishes-what-it-accepted')) { server.closeAllConnections(); server.close(); return; }
    server.close();
    for (const s of streams) s.end();
    server.closeIdleConnections();
    setTimeout(() => server.closeAllConnections(), 2000).unref();
  };
  const redirector = http.createServer((q, r) => r.writeHead(302, { location: decodeURIComponent(q.url.slice(1)) }).end());
  await new Promise((r) => redirector.listen(0, '127.0.0.1', r));

  // The outer proxy, and behind it a service that reads headers as CGI does: - . _ are one letter.
  function proxied(headers) {
    const raw = Object.entries(headers);
    const same = (n) => n.toLowerCase().replaceAll(/[._]/g, '-') === 'x-remote-user';
    const kept = bad('a-proxy-removes-the-headers-it-sets') ? raw : raw.filter(([n]) => !same(n) && n.toLowerCase() !== 'connection');
    const me = users[headers.authorization];
    return [...kept.filter(([n]) => same(n) && !(me && n.toLowerCase() === 'x-remote-user')).map(([, v]) => v), ...(me ? [me] : [])].join(',');
  }

  const base = `http://127.0.0.1:${server.address().port}`;
  const user = { authorization: 'Bearer a' };
  let n = 1;
  const add = () => send(base, 'POST', '/orders', { headers: { ...user, 'idempotency-key': crypto.randomUUID() }, body: { item: 'x', n: n++ } });
  return {
    base, // where the test sends to
    publicBase: PUBLIC, // the address that a browser would show
    user, // the headers of one signed-in user
    other: { authorization: 'Bearer b' }, // and of another
    redirect: (next) => send(base, 'GET', `/login?next=${encodeURIComponent(next)}`),
    personal: '/me', // a page with a user's own data
    crossOrigins: [...ORIGINS],
    change: { method: 'POST', path: '/orders', body: () => ({ item: 'book', n: n++ }) }, // each call another body
    count: async () => orders.length, // how many changes happened, read from the store
    whole: async () => (ledger.length === orders.length ? undefined : `${ledger.length} charged, ${orders.length} recorded`),
    actionPaths: ['/orders'],
    limited: { after: 20, send: (headers) => send(base, 'GET', '/limited', { headers }) },
    linkPages: ['/login'],
    local: '/local',
    guarded: ['/admin', '/me'],
    list: { path: '/orders', items: (b) => b.items, next: (b) => b.next, id: (o) => o.id, max: 50, add },
    cachePaths: ['/hello', '/me', '/login'],
    routes: [{ method: 'GET', path: '/me' }, { method: 'GET', path: '/orders' }, { method: 'POST', path: '/orders' }, { method: 'GET', path: '/admin' }, { method: 'GET', path: '/hello', open: true }],
    statuses: [
      { what: 'a busy service', status: 503, send: () => send(base, 'GET', '/busy') },
      { what: 'no such page', status: 404, send: () => send(base, 'GET', '/nothing', { headers: user }) },
      { what: 'a bad limit', status: 422, send: () => send(base, 'GET', '/orders?limit=x', { headers: user }) },
    ],
    shapes: [{ path: '/me', fields: ['.name'] }],
    failures: [() => send(base, 'GET', '/broken')],
    identityHeader: { name: 'X-Remote-User', seen: async (headers) => proxied(headers) },
    upload: (name, type) => send(base, 'GET', `/uploads?type=${encodeURIComponent(type)}`),
    unpacks: true, // the service takes Content-Encoding
    maxBody: 10_000,
    slowest: 3000,
    fetcher: (url) => send(base, 'POST', '/fetch', { headers: user, body: { url } }),
    redirector: (to) => `http://127.0.0.1:${redirector.address().port}/${encodeURIComponent(to)}`,
    stop: { slow: () => send(base, 'GET', '/slow'), open: () => send(base, 'GET', '/stream'), signal: stop, ended, within: 3000 },
    close: async () => { stop(); server.closeAllConnections(); redirector.close(); redirector.closeAllConnections(); },
  };
}
export default sample;
