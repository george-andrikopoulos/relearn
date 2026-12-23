// A small service that passes every probe, and that fails one of them when it is given a fault. It proves the suite.
// The object at the end is the example of a target.
import { createHash, createHmac, createSign, createVerify, generateKeyPairSync, randomBytes, randomInt, scryptSync, timingSafeEqual, verify as check } from 'node:crypto';
import http from 'node:http';
import { send } from './probe.mjs';

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const fromB64 = (s) => Buffer.from(s ?? '', 'base64url');
const sha = (b) => createHash('sha256').update(b).digest();
const [ORIGIN, RP, ISSUER] = ['https://own.example', 'own.example', 'https://idp.example'];

export async function sample(fault) {
  const bad = (f) => fault === f;
  const keys = generateKeyPairSync('rsa', { modulusLength: 2048 });
  const pem = keys.publicKey.export({ type: 'spki', format: 'pem' });
  const codes = new Map(); // account -> { hash, tries }
  const sessions = new Map();
  const docs = new Map();
  const accounts = new Map();
  const passkeys = new Map(); // account -> Map(id -> pem)
  const challenges = new Map(); // account -> Set
  const pending = new Map(); // browser -> state
  let policyUp = true;

  /** The claims, or undefined. A real service calls a maintained library here. */
  function verified(token) {
    const [h, p, s, more] = token.split('.');
    const read = (x) => { try { return JSON.parse(fromB64(x)); } catch { return {}; } };
    if (bad('a-token-is-verified-not-decoded')) return read(p);
    if (more !== undefined || !s || read(h).alg !== 'RS256' || !createVerify('RSA-SHA256').update(`${h}.${p}`).verify(pem, s, 'base64url')) return undefined;
    const c = read(p);
    const now = Date.now() / 1000;
    return c.iss === ISSUER && c.aud === 'own' && c.exp > now && !(c.nbf > now) && c.sub ? c : undefined;
  }
  async function spend(account, code) {
    const kept = codes.get(account);
    if (!kept) return false;
    const right = timingSafeEqual(kept.hash, sha(code));
    if (bad('a-one-time-code-is-spent-in-one-step')) { await wait(5); if (right) codes.delete(account); return right; }
    if (right) return codes.delete(account); // one step: true for one caller
    if (++kept.tries >= 5) codes.delete(account);
    return false;
  }
  const account = ({ iss, sub, email }) => {
    const key = bad('an-email-address-is-not-an-identity') ? email.toLowerCase() : JSON.stringify([iss, sub]);
    if (!accounts.has(key)) accounts.set(key, accounts.size + 1);
    return accounts.get(key);
  };
  /** The checks of an assertion, in the order of the standard. Use a library: this one shows what the suite wants. */
  function assertion(who, a) {
    const key = passkeys.get(who)?.get(a.id);
    const [client, auth] = [fromB64(a.clientDataJSON), fromB64(a.authenticatorData)];
    const c = JSON.parse(client);
    const loose = bad('a-webauthn-ceremony-is-verified-server-side');
    const fresh = challenges.get(who)?.delete(c.challenge) ?? false;
    if (!key || (!loose && (!fresh || c.type !== 'webauthn.get' || c.origin !== ORIGIN))) return false;
    if (!auth.subarray(0, 32).equals(sha(RP)) || !(auth[32] & 1)) return false;
    if (!(auth[32] & 4) && !bad('a-passkey-is-two-factors-only-with-uv')) return false;
    return check('sha256', Buffer.concat([auth, sha(client)]), key, fromB64(a.signature));
  }

  const people = new Map(); // id -> { validFrom, disabled }
  const issued = new Map(); // credential -> { account, at }
  let clock = 0; // a counter: two events never have the same time
  const salt = randomBytes(16);
  const passwords = new Map([['ann', scryptSync('right', salt, 32, { N: 2 ** 15, maxmem: 2 ** 26 })]]);
  const nobody = randomBytes(32);
  /** A directory that grants the anonymous bind, and that reads * in a filter. */
  const directory = {
    find: (filter) => { const m = /^\(uid=((?:[^()*\\]|\\[0-9a-f]{2}|\*)*)\)$/.exec(filter); if (!m) return []; const like = new RegExp(`^${m[1].replaceAll('*', '.*').replaceAll(/\\([0-9a-f]{2})/g, (_, h) => `\\x${h}`)}$`); return ['ann'].filter((n) => like.test(n)); },
    bind: (name, password) => password === '' || (name === 'ann' && password === 'right'),
  };
  function ldapSignIn(name, password) {
    const text = bad('text-in-an-ldap-filter-is-escaped') ? name : name.replaceAll(/[\\*()\0]/g, (c) => `\\${c.charCodeAt(0).toString(16).padStart(2, '0')}`);
    if (password.trim() === '' && !bad('an-ldap-bind-needs-a-password')) return false;
    const [one, more] = directory.find(`(uid=${text})`);
    return one !== undefined && more === undefined && directory.bind(one, password);
  }

  const server = http.createServer(async (req, res) => {
    const reply = (code, body = {}, headers = {}) => res.writeHead(code, { 'content-type': 'application/json', 'cache-control': 'no-store', ...headers }).end(JSON.stringify(body));
    let text = '';
    for await (const d of req) text += d;
    const body = text ? JSON.parse(text) : {};
    const url = new URL(req.url, ORIGIN);
    const cookie = /(?:^|;\s*)__Host-s=([^;]*)/.exec(req.headers.cookie ?? '')?.[1];
    const setId = (id) => ({ 'set-cookie': `__Host-s=${id}; Path=/; Secure; HttpOnly; SameSite=Lax` });
    const bearer = /^Bearer (.+)$/.exec(req.headers.authorization ?? '')?.[1];
    const [, first, id] = url.pathname.split('/');
    if (first === 'me') {
      const claims = bearer && verified(bearer);
      return claims ? reply(200, { sub: claims.sub }) : reply(401);
    }
    if (first === 'mine') {
      const c = issued.get(bearer);
      const a = people.get(c?.account);
      const alive = c && !a.disabled && c.at > a.validFrom;
      return alive || (c?.kind === 'api key' && bad('a-disabled-account-loses-its-sessions-and-tokens')) ? reply(200) : reply(401);
    }
    if (first === 'password') {
      const known = passwords.get(body.name);
      if (!known && bad('an-answer-does-not-say-who-has-an-account')) return reply(401);
      const right = timingSafeEqual(scryptSync(body.password, salt, 32, { N: 2 ** 15, maxmem: 2 ** 26 }), known ?? nobody);
      return reply(right && known ? 200 : 401);
    }
    if (first === 'ldap') return reply(ldapSignIn(body.name, body.password) ? 200 : 401);
    if (first === 'code') return reply((await spend('a', body.code)) ? 200 : 401);
    if (first === 'whoami') {
      if (cookie && sessions.get(cookie)) return reply(200, { account: sessions.get(cookie) });
      const fresh = randomBytes(16).toString('hex');
      sessions.set(fresh, null);
      return reply(401, {}, cookie ? {} : setId(fresh));
    }
    if (first === 'signin') {
      const kept = bad('a-sign-in-starts-a-new-session') && cookie ? cookie : randomBytes(16).toString('hex');
      if (kept !== cookie) sessions.delete(cookie);
      sessions.set(kept, 'a');
      return reply(200, {}, setId(kept));
    }
    if (first === 'signout') { sessions.delete(cookie); return reply(204); }
    if (first === 'docs') {
      const who = bearer && verified(bearer)?.sub;
      if (!who) return reply(401);
      const doc = docs.get(id);
      const allow = () => { if (!policyUp) throw new Error('down'); return doc?.owner === who; };
      let may = false;
      try { may = allow(); } catch { may = bad('authorization-is-per-object-and-fails-closed'); }
      return may ? reply(200, { text: doc.text }) : reply(404);
    }
    if (first === 'oauth') {
      const state = randomBytes(16).toString('hex');
      const weak = bad('an-oauth-client-uses-pkce-and-exact-redirects');
      const to = new URL(`${ISSUER}/authorize`);
      const browser = randomBytes(8).toString('hex');
      pending.set(browser, state);
      for (const [k, v] of Object.entries({ response_type: 'code', client_id: 'own', redirect_uri: `${ORIGIN}/back`, scope: 'openid', nonce: randomBytes(16).toString('hex'), ...(weak ? {} : { state, code_challenge_method: 'S256', code_challenge: sha(randomBytes(32)).toString('base64url') }) })) to.searchParams.set(k, v);
      return res.writeHead(303, { location: to.href, 'set-cookie': `b=${browser}` }).end();
    }
    if (first === 'back') {
      const browser = /b=(\w+)/.exec(req.headers.cookie ?? '')?.[1];
      const state = pending.get(browser);
      return state !== undefined && (state === url.searchParams.get('state') || bad('an-oauth-client-uses-pkce-and-exact-redirects')) ? reply(200) : reply(400);
    }
    if (first === 'passkey') { try { return reply(assertion(body.as, body.answer) ? 200 : 401); } catch { return reply(400); } }
    if (first === 'reset') return reply(bad('recovery-is-the-weakest-authenticator') || !passkeys.has(body.as) ? 200 : 403);
    return reply(404);
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;
  const part = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');
  const mint = (claims) => { const t = `${part({ alg: 'RS256', typ: 'JWT' })}.${part(claims)}`; return `${t}.${createSign('RSA-SHA256').update(t).sign(keys.privateKey, 'base64url')}`; };
  const token = (sub) => mint({ iss: ISSUER, aud: 'own', sub, exp: Math.floor(Date.now() / 1000) + 600 });
  const as = (sub) => ({ authorization: `Bearer ${token(sub)}` });
  const doc = async () => { const n = randomBytes(4).toString('hex'); docs.set(n, { owner: 'a', text: 'mine' }); return `/docs/${n}`; };
  return {
    base,
    // use: sends the token to a page that needs a user. mint: signs any claims with the key that the test copy trusts.
    token: { good: () => token('a'), use: (t) => send(base, 'GET', '/me', { headers: { authorization: `Bearer ${t}` } }), mint, publicKey: pem },
    code: { issue: async () => { const c = String(randomInt(1e6)).padStart(6, '0'); codes.set('a', { hash: sha(c), tries: 0 }); return c; }, use: (code) => send(base, 'POST', '/code', { body: { code } }), wrong: (i) => `wrong${i}` },
    session: { cookie: '__Host-s', signIn: (c) => send(base, 'POST', '/signin', { headers: { cookie: c } }), whoAmI: (c) => send(base, 'GET', '/whoami', { headers: c ? { cookie: c } : {} }), signOut: (c) => send(base, 'POST', '/signout', { headers: { cookie: c } }) },
    objects: { routes: [{ method: 'GET', path: doc }, { method: 'DELETE', path: doc }], owner: as('a'), stranger: as('b'), breakPolicy: async () => { policyUp = false; }, mendPolicy: async () => { policyUp = true; } },
    provider: { signIn: async (claims) => account(claims) }, // returns the account that these claims open
    oauth: {
      redirectUri: `${ORIGIN}/back`,
      begin: async () => { const r = await send(base, 'GET', '/oauth'); return { location: r.headers.location, cookie: r.headers['set-cookie'][0] }; },
      back: (one, q) => send(base, 'GET', `/back?${new URLSearchParams(Object.entries(q).filter(([, v]) => v !== undefined))}`, { headers: { cookie: one.cookie } }),
    },
    webauthn: {
      origin: ORIGIN,
      rpId: RP,
      register: async (who, key) => { if (!passkeys.has(who)) passkeys.set(who, new Map()); passkeys.get(who).set(key.id, key.publicKey); },
      challenge: async (who) => { const c = randomBytes(32).toString('base64url'); if (!challenges.has(who)) challenges.set(who, new Set()); challenges.get(who).add(c); return c; },
      options: async () => ({ userVerification: bad('a-passkey-is-two-factors-only-with-uv') ? 'preferred' : 'required' }),
      finish: (who, answer) => send(base, 'POST', '/passkey', { body: { as: who, answer } }),
    },
    weakerWays: { 'a reset link by mail': async () => { if (!passkeys.has('a')) passkeys.set('a', new Map()); return send(base, 'POST', '/reset', { body: { as: 'a' } }); } },
    ending: {
      make: async () => {
        const who = randomBytes(4).toString('hex');
        people.set(who, { validFrom: clock, disabled: false });
        const credential = (kind) => { const c = randomBytes(16).toString('hex'); issued.set(c, { account: who, kind, at: ++clock }); return () => send(base, 'GET', '/mine', { headers: { authorization: `Bearer ${c}` } }); };
        return { account: who, credentials: { 'the session': credential('session'), 'the refresh token': credential('refresh token'), 'the API key': credential('api key') } };
      },
      ends: { 'an administrator disables the account': async (who) => { people.get(who).disabled = true; }, 'the password changes': async (who) => { people.get(who).validFrom = ++clock; } },
    },
    // It hashes fifty passwords, so only the two runs that are about it pay for that.
    ...(fault === undefined || bad('an-answer-does-not-say-who-has-an-account') ? { guess: { 'the sign-in page': { real: 'ann', ask: (name) => send(base, 'POST', '/password', { body: { name, password: 'wrong' } }) } } } : { absent: { guess: 'timed in its own run' } }),
    ldap: { user: 'ann', password: 'right', signIn: (name, password) => send(base, 'POST', '/ldap', { body: { name, password } }) },
    close: async () => { server.close(); server.closeAllConnections(); },
  };
}
export default sample;
