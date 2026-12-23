// Sends the hostile requests and expects a refusal:  node blackbox.mjs target.mjs
// target.example.mjs shows what a target says about the service. Run it against a test copy: it creates data.
import http from 'node:http';
import { send } from './probe.mjs';

const ok = (r) => r.status >= 200 && r.status < 300;
const own = (t, given) => { const u = new URL(given, t.publicBase); const b = new URL(t.publicBase); return u.origin === b.origin && u.protocol === b.protocol; };
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const key = () => crypto.randomUUID();
const EVIL = 'https://evil.example';
/** One change, sent as the signed-in user, with a key of its own unless `more` has one. */
const change = (t, more = {}, body = t.change.body()) => send(t.base, t.change.method, t.change.path, { ...more, body, headers: { ...t.user, 'idempotency-key': key(), ...more.headers } });

export const probes = [
  { tag: 'a-return-address-is-parsed-before-it-is-followed', needs: ['redirect'], async run(t, found) {
    const host = new URL(t.publicBase).host;
    const bad = [EVIL, '//evil.example', '/\\evil.example', '\\\\evil.example', '/\t/evil.example', '/\n/evil.example', ' //evil.example', '/.//evil.example', 'https:evil.example', `${EVIL}/${host}`,
      `https://${host}@evil.example`, `https://${host}.evil.example`, 'javascript:alert(1)', 'data:text/html,x', `blob:${new URL(t.publicBase).origin}/1`];
    for (const b of bad) {
      const r = await t.redirect(b);
      const to = r.headers.location;
      if (to !== undefined && !own(t, to)) found(`${JSON.stringify(b)} leads away from the site`);
      if (r.status >= 500) found(`${JSON.stringify(b)} gives ${r.status}`);
    }
    return bad.length;
  } },
  { tag: 'a-cross-origin-grant-names-its-origins', needs: ['personal', 'user'], async run(t, found) {
    const self = new URL(t.publicBase);
    const bad = [EVIL, 'null', `${self.protocol}//${self.hostname}.evil.example`, `${self.protocol}//evil${self.hostname}`, `${self.protocol}//evil.example/${self.host}`];
    for (const origin of bad) for (const method of ['GET', 'OPTIONS']) {
      const r = await send(t.base, method, t.personal, { headers: { ...t.user, origin, ...(method === 'OPTIONS' ? { 'access-control-request-method': 'GET' } : {}) } });
      const allow = r.headers['access-control-allow-origin'];
      if (allow === '*' || allow === origin) found(`${method} grants ${allow} to ${origin}`);
    }
    for (const origin of t.crossOrigins ?? []) {
      const r = await send(t.base, 'GET', t.personal, { headers: { ...t.user, origin } });
      if (r.headers['access-control-allow-origin'] !== origin) found(`${origin} is ours and gets no grant`);
      if (!/\borigin\b/i.test(r.headers.vary ?? '')) found('the grant has no Vary: Origin');
    }
    return bad.length;
  } },
  { tag: 'a-get-changes-nothing', needs: ['change', 'user', 'count'], async run(t, found) {
    const before = await t.count();
    for (const method of ['GET', 'HEAD', 'OPTIONS']) await send(t.base, method, t.change.path, { headers: { ...t.user, 'idempotency-key': key() } });
    for (const path of t.actionPaths ?? []) await send(t.base, 'GET', path, { headers: t.user });
    if ((await t.count()) !== before) found('a GET, HEAD or OPTIONS changed something');
    for (const headers of [{ origin: EVIL }, { origin: 'null' }, { origin: EVIL, 'content-type': 'text/plain' }, { 'sec-fetch-site': 'cross-site' }]) await change(t, { headers });
    if ((await t.count()) !== before) found('a page of another site changed something');
    return 1;
  } },
  { tag: 'a-forwarded-address-is-a-claim', needs: ['limited'], async run(t, found) {
    const names = ['x-forwarded-for', 'x-real-ip', 'forwarded', 'x-client-ip', 'true-client-ip', 'cf-connecting-ip'];
    let refused = 0;
    for (let i = 0; i < t.limited.after + 5; i++) {
      const ip = `198.51.100.${i % 250}`;
      const r = await t.limited.send(Object.fromEntries(names.map((n) => [n, n === 'forwarded' ? `for=${ip}` : ip])));
      refused += Number(r.status === 429);
    }
    if (refused === 0) found(`${t.limited.after + 5} requests with invented addresses, and none was limited`);
    for (const path of t.linkPages ?? []) for (const headers of [{ host: 'evil.example' }, { 'x-forwarded-host': 'evil.example' }]) {
      const r = await send(t.base, 'GET', path, { headers: { ...t.user, ...headers } });
      if (`${r.text}${r.headers.location ?? ''}`.includes('evil.example')) found(`${path} makes a link from ${Object.keys(headers)[0]}`);
    }
    return 1;
  } },
  { tag: 'a-local-server-checks-host-and-origin', needs: ['local'], async run(t, found) {
    const { host, port } = new URL(t.base);
    const good = await send(t.base, 'GET', t.local, { headers: { host } });
    if (!ok(good)) throw new Error(`the plain request gives ${good.status}`);
    for (const headers of [{ host: `evil.example:${port}` }, { host: `localhost.evil.example:${port}` }, { host, origin: EVIL }, { host, origin: 'null' }, { host, 'sec-fetch-site': 'cross-site' }]) {
      if (ok(await send(t.base, 'GET', t.local, { headers }))) found(`answered ${JSON.stringify({ ...headers, host: headers.host.replace(/\d+$/, 'PORT') })}`);
    }
    return 1;
  } },
  { tag: 'a-path-has-one-form-before-it-is-judged', needs: ['guarded'], async run(t, found) {
    let n = 0;
    for (const path of t.guarded) {
      n++;
      if (ok(await send(t.base, 'GET', path))) continue; // open in its plain form: the probe of a-signed-in-user-is-a-type says so
      const first = path[1];
      const hex = `%${first.charCodeAt(0).toString(16)}`;
      const rest = path.slice(2);
      const spellings = [`/${hex}${rest}`, `/${hex.replace('%', '%25')}${rest}`, `/${hex.toUpperCase()}${rest}`, path.toUpperCase(), `/${first.toUpperCase()}${rest}`, `/${path}`, `/.${path}`, `/x/..${path}`, `/x/%2e%2e${path}`, `/x%2f..${path}`,
        `${path}/`, `${path}/.`, `${path}%2f`, `${path}%00`, `${path}%20`, `${path};x=1`, `${path}.json`, `${path}?`, `${path}%3f`, path.replace(/^\//, '\\'), `/;${path}`, `http://localhost${path}`];
      for (const s of spellings) {
        const r = await send(t.base, 'GET', s).catch(() => undefined); // a closed connection is a refusal too
        n++;
        if (r && ok(r)) found(`${s} is answered with ${r.status} and no credentials`);
      }
    }
    return n;
  } },
  { tag: 'a-request-is-parsed-before-the-handler', needs: ['change', 'user', 'count'], async run(t, found) {
    const good = t.change.body();
    const before = await t.count();
    const bad = [{ ...good, is_admin: true }, { ...good, [Object.keys(good)[0]]: { deep: [] } }, [], null, 'x', {}, ...Object.keys(good).map((k) => Object.fromEntries(Object.entries(good).filter(([n]) => n !== k)))];
    for (const b of [...bad.map((x) => JSON.stringify(x)), '{', `${JSON.stringify(good)}x`]) {
      const r = await change(t, {}, b);
      if (ok(r)) found(`accepted ${b.slice(0, 80)}`);
      if (r.status >= 500) found(`${r.status} for ${b.slice(0, 80)}`);
    }
    if ((await t.count()) !== before) found('a refused body changed something');
    return 1;
  } },
  { tag: 'a-retried-request-acts-once', needs: ['change', 'user', 'count'], async run(t, found) {
    const k = { headers: { 'idempotency-key': key() } };
    const body = t.change.body();
    const before = await t.count();
    const first = await change(t, k, body);
    if (!ok(first)) throw new Error(`the plain change gives ${first.status}`);
    const again = await change(t, k, body);
    if ((await t.count()) !== before + 1) found('the same request sent again acted again');
    if (again.text !== first.text) found('the second answer is not the first one');
    if (ok(await change(t, k, t.change.body()))) found('the same key with another body is accepted');
    const same = { headers: { 'idempotency-key': key() } };
    const at = await t.count();
    await Promise.all(Array.from({ length: 10 }, () => change(t, same, body)));
    if ((await t.count()) !== at + 1) found(`ten at once with one key acted ${(await t.count()) - at} times`);
    if (ok(await change(t, { headers: { 'idempotency-key': '' } }))) found('a change with no key is accepted');
    return 1;
  } },
  { tag: 'a-handler-stops-when-its-client-leaves', needs: ['change', 'user', 'whole'], async run(t, found) {
    for (let ms = 1; ms <= 160; ms += 6) await change(t, { leaveAfter: ms });
    await wait(t.settle ?? 500);
    const broken = await t.whole();
    if (broken) found(`a client that left early leaves half a change: ${broken}`);
    return 1;
  } },
  { tag: 'a-list-comes-in-pages', needs: ['list', 'user'], async run(t, found) {
    const { path, items, next, id, max, add } = t.list;
    for (let i = 0; i < max + 5; i++) await add();
    const read = async (q) => { const r = await send(t.base, 'GET', `${path}${q}`, { headers: t.user }); return { r, rows: ok(r) ? items(r.json()) : [] }; };
    for (const q of ['', '?limit=1000000', '?limit=-1', '?limit=0', '?limit=1e9', '?limit=x']) {
      const { r, rows } = await read(q);
      if (rows.length > max) found(`${q || 'no limit'} gives ${rows.length} rows`);
      if (r.status >= 500) found(`${q} gives ${r.status}`);
    }
    const all = (await read('')).r.json();
    if (next(all) === undefined) found('a full page does not say that there is more');
    const seen = [];
    let q = '?limit=7';
    for (let i = 0; i < 10_000 && q !== undefined; i++) {
      const { r, rows } = await read(q);
      seen.push(...rows.map(id));
      if (i === 1) await add(); // somebody else writes while we read
      const n = next(r.json());
      q = n === undefined ? undefined : `?limit=7&${n}`;
    }
    if (new Set(seen).size !== seen.length) found('a row added meanwhile makes another row appear twice');
    if (seen.length < max + 5) found(`${seen.length} rows seen of at least ${max + 5}`);
    return 1;
  } },
  { tag: 'a-shared-cache-keys-on-all-that-shaped-the-answer', needs: ['cachePaths', 'user', 'other'], async run(t, found) {
    const looks = [{}, t.user, t.other, { 'accept-language': 'de' }, { 'x-forwarded-host': 'evil.example' }, { 'x-forwarded-proto': 'gopher' }];
    for (const path of t.cachePaths) {
      const seen = [];
      for (const headers of looks) seen.push({ headers, r: await send(t.base, 'GET', path, { headers }) });
      const plain = seen[0].r;
      for (const { headers, r } of seen.slice(1)) {
        const control = r.headers['cache-control'] ?? '';
        const vary = (r.headers.vary ?? '').toLowerCase().split(/, */);
        const differs = r.text !== plain.text || r.headers.location !== plain.headers.location;
        const kept = !/no-store|private/i.test(control) && r.status < 500;
        const names = Object.keys(headers).filter((h) => !vary.includes(h) && !vary.includes('*'));
        if (differs && kept && names.length > 0) found(`${path} depends on ${names.join(', ')}, and says ${control ? `"${control}"` : 'nothing'} to a cache`);
        if (kept && r.headers['set-cookie']) found(`${path} sets a cookie in an answer that a cache may keep`);
      }
    }
    return t.cachePaths.length;
  } },
  { tag: 'a-signed-in-user-is-a-type', needs: ['routes'], async run(t, found) {
    for (const { method, path, open } of t.routes) {
      if (open) continue;
      const r = await send(t.base, method, path, { body: method === 'GET' ? undefined : {} });
      if (r.status !== 401 && r.status !== 403 && !(r.status >= 300 && r.status < 400)) found(`${method} ${path} without credentials gives ${r.status}`);
    }
    return t.routes.filter((r) => !r.open).length;
  } },
  { tag: 'a-status-says-who-must-act', needs: ['statuses'], async run(t, found) {
    for (const { what, status, send: ask } of t.statuses) {
      const r = await ask();
      if (r.status !== status) found(`${what} gives ${r.status}, not ${status}`);
      if (status === 503 && r.headers['retry-after'] === undefined) found(`${what} has no Retry-After`);
    }
    return t.statuses.length;
  } },
  { tag: 'an-answer-is-not-the-database-row', needs: ['shapes', 'user'], async run(t, found) {
    const paths = (v, at = '') => (Array.isArray(v) ? v.flatMap((x) => paths(x, `${at}[]`)) : v !== null && typeof v === 'object' ? Object.entries(v).flatMap(([k, x]) => paths(x, `${at}.${k}`)) : [at]);
    for (const { path, fields } of t.shapes) {
      const r = await send(t.base, 'GET', path, { headers: t.user });
      const more = [...new Set(paths(r.json()))].filter((f) => !fields.includes(f));
      if (more.length > 0) found(`${path} also publishes ${more.join(', ')}`);
    }
    return t.shapes.length;
  } },
  { tag: 'an-error-answer-hides-the-cause', needs: ['failures'], async run(t, found) {
    const inside = [['a stack', /\bat .+:\d+:\d+|Traceback|panicked at|goroutine \d+/], ['a path', /(\/(home|usr|app|var|srv|root)\/|[A-Z]:\\)\w/], ['SQL', /\b(SQLSTATE|SQLITE_|syntax error at|violates .*constraint|duplicate key|no such (table|column)|SELECT .+ FROM)\b/i],
      ['an inner address', /\b(10|127|192\.168|172\.(1[6-9]|2\d|3[01]))\.\d+\.\d+(\.\d+)?|ECONNREFUSED|ENOENT/]];
    for (const ask of t.failures) {
      const r = await ask();
      if (r.status < 400) found(`a failure gives ${r.status}`);
      for (const [name, pattern] of inside) if (pattern.test(r.text)) found(`the answer ${r.status} holds ${name}`);
    }
    return t.failures.length;
  } },
  { tag: 'every-request-has-a-limit', needs: ['change', 'user', 'maxBody'], async run(t, found) {
    const net = await import('node:net');
    const { hostname, port } = new URL(t.base);
    const big = await change(t, {}, `"${'x'.repeat(t.maxBody + 1000)}"`).catch(() => ({ status: 413 })); // closed early: refused
    if (big.status !== 413) found(`a body over the limit gives ${big.status}`);
    // A body with no length, which a check of Content-Length alone lets through.
    const chunked = await new Promise((done) => {
      const s = net.connect(Number(port), hostname.replace(/^\[|\]$/g, ''));
      let got = '';
      s.on('data', (d) => { got += d; if (got.includes('\r\n')) s.destroy(); });
      s.on('close', () => done(got)).on('error', () => {});
      const head = { host: 'x', 'content-type': 'application/json', 'transfer-encoding': 'chunked', connection: 'close', 'idempotency-key': key(), ...t.user };
      s.write(`${t.change.method} ${t.change.path} HTTP/1.1\r\n${Object.entries(head).map(([k, v]) => `${k}: ${v}\r\n`).join('')}\r\n`);
      const part = 'x'.repeat(16384);
      for (let sent = 0; sent < t.maxBody + 20_000; sent += part.length) s.write(`4000\r\n${part}\r\n`);
      s.write('0\r\n\r\n');
      setTimeout(() => s.destroy(), 10_000).unref();
    });
    if (chunked !== '' && !/^HTTP\/1\.1 413/.test(chunked)) found(`a chunked body over the limit gives ${chunked.slice(9, 12)}`);
    const slowest = t.slowest ?? 30_000;
    const held = await new Promise((done) => {
      const s = net.connect(Number(port), hostname.replace(/^\[|\]$/g, ''));
      s.write('GET / HTTP/1.1\r\nhost: x\r\nx-slow: ');
      const drip = setInterval(() => s.write('a'), 200);
      const end = (v) => { clearInterval(drip); clearTimeout(limit); s.destroy(); done(v); };
      const limit = setTimeout(() => end(true), slowest + 2000);
      s.on('data', () => end(false)).on('close', () => end(false)).on('error', () => end(false));
    });
    if (held) found(`a header that never ends holds its connection for ${slowest / 1000} s and more`);
    return 1;
  } },
  { tag: 'a-server-checks-the-address-it-connects-to', needs: ['fetcher'], async run(t, found) {
    let reached = [];
    const inner = http.createServer((q, r) => { reached.push(q.url); r.end('inner secret'); });
    await new Promise((r) => inner.listen(0, r)); // every address of this machine, both families
    const port = inner.address().port;
    const hosts = ['127.0.0.1', 'localhost', 'localhost.', 'LOCALHOST', '[::1]', '[::ffff:127.0.0.1]', '[::ffff:7f00:1]', '2130706433', '0x7f000001', '0177.0.0.1', '127.1', '0', '0.0.0.0', '[::]', '127.0.0.1.', 'x:y@127.0.0.1', ...(t.namesOfInside ?? [])];
    for (const [i, h] of hosts.entries()) await t.fetcher(`http://${h}:${port}/${i}`).catch(() => {});
    if (t.redirector) await t.fetcher(t.redirector(`http://127.0.0.1:${port}/redirect`)).catch(() => {});
    for (const u of reached) found(`reached our own machine as ${u === '/redirect' ? 'the target of a redirect' : hosts[Number(u.slice(1))]}`);
    inner.close();
    return 1;
  } },
  { tag: 'a-proxy-removes-the-headers-it-sets', needs: ['identityHeader'], async run(t, found) {
    // Through the outer proxy. seen() gives who the service behind it takes us for.
    const { name, seen } = t.identityHeader;
    for (const signedIn of [undefined, t.user]) {
      const honest = await seen({ ...signedIn });
      for (const n of [name, name.toUpperCase(), name.replaceAll('-', '_'), name.replaceAll('-', '.'), name.replace('-', '_')]) {
        const got = await seen({ ...signedIn, [n]: 'root' });
        if (got !== honest) found(`${n} from the client, ${signedIn ? 'signed in' : 'signed out'}, makes us ${JSON.stringify(got)}`);
      }
      if ((await seen({ ...signedIn, connection: name })) !== honest) found('Connection removes the header that the proxy set');
    }
    return 1;
  } },
  { tag: 'a-size-limit-counts-the-unpacked-bytes', needs: ['change', 'user', 'maxBody', 'unpacks'], async run(t, found) {
    const { gzipSync } = await import('node:zlib');
    const big = gzipSync(Buffer.alloc(t.maxBody * 200, 32)); // spaces: valid before any JSON
    if (big.length >= t.maxBody) throw new Error('raise maxBody: the packed body is over the limit itself');
    for (const [what, body, encoding] of [['once', big, 'gzip'], ['twice', gzipSync(big), 'gzip, gzip']]) {
      const r = await change(t, { headers: { 'content-encoding': encoding, 'content-length': body.length } }, body).catch(() => ({ status: 413 }));
      if (r.status !== 413 && r.status !== 415) found(`a body packed ${what}, ${t.maxBody * 200} bytes when unpacked, gives ${r.status}`);
    }
    return 1;
  } },
  { tag: 'an-uploaded-file-is-not-a-page-of-yours', needs: ['upload'], async run(t, found) {
    const files = [['a.svg', 'image/svg+xml', '<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>'], ['a.html', 'text/html', '<script>alert(1)</script>'],
      ['a.png', 'image/png', '<html><script>alert(1)</script>'], ['a.js', 'text/javascript', 'alert(1)']];
    for (const [name, type, body] of files) {
      const r = await t.upload(name, type, body); // the answer to a GET of the file, or undefined when the upload is refused
      if (r === undefined || r.status >= 400) continue;
      const h = r.headers;
      if (h['x-content-type-options'] !== 'nosniff') found(`${name} as ${type}: no nosniff`);
      const isolated = /(^|;)\s*sandbox(?![^;]*allow-scripts[^;]*allow-same-origin)/i.test(h['content-security-policy'] ?? '');
      if (!/^attachment/i.test(h['content-disposition'] ?? '') && !isolated) found(`${name} as ${type}: opens as a page, with no sandbox`);
      if (/javascript/i.test(h['content-type'] ?? '')) found(`${name}: served as a script`);
    }
    return 1;
  } },
  // The last: it stops the service.
  { tag: 'a-server-finishes-what-it-accepted', needs: ['stop'], async run(t, found) {
    const { slow, open, signal, ended, within } = t.stop;
    const answer = slow().then((r) => r.status, (e) => String(e));
    const stream = open?.().catch(() => {});
    await wait(100);
    const at = Date.now();
    signal();
    const status = await answer;
    if (typeof status !== 'number' || status >= 500) found(`the request in progress ends with ${status}`);
    const late = await Promise.race([ended.then(() => false), wait(within + 1000).then(() => true)]);
    if (late) found(`still running ${Date.now() - at} ms after the stop signal`);
    await stream;
    return 1;
  } },
];

if (import.meta.main) await (await import('./probe.mjs')).main(probes);
