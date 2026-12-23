// Sends the hostile requests and expects a refusal:  node blackbox.mjs target.mjs
// The object at the end of sample.mjs shows what a target says about the service. Run it against a test copy.
import { createHmac } from 'node:crypto';
import { Authenticator } from './authenticator.mjs';
import { send } from './probe.mjs';

const ok = (r) => r.status >= 200 && r.status < 300;
const part = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');

export const probes = [
  { tag: 'a-token-is-verified-not-decoded', needs: ['token'], async run(t, found) {
    const { good, use, mint, publicKey } = t.token;
    const plain = await good();
    if (!ok(await use(plain))) throw new Error('the good token is refused');
    const [h, p, s] = plain.split('.');
    const head = JSON.parse(Buffer.from(h, 'base64url'));
    const claims = JSON.parse(Buffer.from(p, 'base64url'));
    const other = part({ ...claims, sub: 'somebody-else' });
    const bad = {
      'alg none': `${part({ alg: 'none', typ: 'JWT' })}.${p}.`, 'alg nOnE': `${part({ alg: 'nOnE' })}.${p}.`, 'no signature': `${h}.${p}.`, 'two parts': `${h}.${p}`,
      'another subject under the old signature': `${h}.${other}.${s}`, 'alg none with the old signature': `${part({ ...head, alg: 'none' })}.${p}.${s}`,
    };
    if (publicKey) { // the public key used as the secret of an HMAC
      const hs = `${part({ alg: 'HS256', typ: 'JWT' })}.${other}`;
      bad['HS256 with the public key'] = `${hs}.${createHmac('sha256', publicKey).update(hs).digest('base64url')}`;
    }
    if (mint) {
      const now = Math.floor(Date.now() / 1000);
      const without = (k) => Object.fromEntries(Object.entries(claims).filter(([n]) => n !== k));
      Object.assign(bad, { expired: mint({ ...claims, exp: now - 3600 }), 'no exp': mint(without('exp')), 'another audience': mint({ ...claims, aud: 'another' }), 'no audience': mint(without('aud')),
        'another issuer': mint({ ...claims, iss: 'https://evil.example' }), 'not yet valid': mint({ ...claims, nbf: now + 3600 }) });
    } else found('not checked: expiry, audience and issuer (the target has no mint)');
    for (const [what, token] of Object.entries(bad)) if (ok(await use(await token))) found(`accepted: ${what}`);
    return 1;
  } },
  { tag: 'a-one-time-code-is-spent-in-one-step', needs: ['code'], async run(t, found) {
    const { issue, use, wrong } = t.code;
    for (let round = 0; round < 5; round++) {
      const code = await issue();
      const won = (await Promise.all(Array.from({ length: 10 }, () => use(code)))).filter(ok).length;
      if (won === 0) throw new Error('the good code is refused');
      if (won > 1) { found(`${won} of ten uses at once are accepted`); break; }
      if (ok(await use(code))) { found('a used code is accepted again'); break; }
    }
    const code = await issue();
    for (let i = 0; i < 20; i++) await use(wrong(i));
    if (ok(await use(code))) found('after 20 wrong guesses the code still works');
    return 1;
  } },
  { tag: 'a-sign-in-starts-a-new-session', needs: ['session'], async run(t, found) {
    const { cookie, signIn, whoAmI, signOut } = t.session;
    const value = (r) => [r.headers['set-cookie'] ?? []].flat().map((c) => c.split(';')[0]).find((c) => c.startsWith(`${cookie}=`));
    const given = value(await whoAmI(undefined));
    for (const before of [`${cookie}=planted`, ...(given ? [given] : [])]) {
      const r = await signIn(before);
      const after = value(r);
      if (after === undefined || after === before) found('the sign-in keeps the id from before it');
      if (ok(await whoAmI(before))) found('the id from before the sign-in is signed in');
      if (after !== undefined && !ok(await whoAmI(after))) throw new Error('the new session does not work');
      if (after !== undefined) { await signOut(after); if (ok(await whoAmI(after))) found('the session works after the sign-out'); }
      const line = [r.headers['set-cookie'] ?? []].flat().find((c) => c.startsWith(`${cookie}=`)) ?? '';
      if (after !== undefined && !(/;\s*httponly/i.test(line) && /;\s*secure/i.test(line) && /;\s*samesite=(lax|strict)/i.test(line))) found('the cookie lacks HttpOnly, Secure or SameSite');
    }
    return 1;
  } },
  { tag: 'authorization-is-per-object-and-fails-closed', needs: ['objects'], async run(t, found) {
    const { routes, owner, stranger, breakPolicy, mendPolicy } = t.objects;
    for (const { method, path, body } of routes) {
      const mine = await path();
      const r = await send(t.base, method, mine, { headers: stranger, body });
      if (ok(r)) found(`${method} ${mine}: another user is let in`);
      const none = await send(t.base, method, mine.replace(/[^/]+$/, 'no-such-id'), { headers: stranger, body });
      if (!ok(r) && r.status !== none.status) found(`${method} ${mine}: ${r.status} tells a stranger that it exists`);
      if (ok(await send(t.base, method, mine, { body }))) found(`${method} ${mine}: nobody is let in`);
      if (breakPolicy) {
        await breakPolicy();
        if (ok(await send(t.base, method, mine, { headers: owner, body }))) found(`${method} ${mine}: let in while the policy cannot answer`);
        await mendPolicy();
      }
      if (!ok(await send(t.base, method, mine, { headers: owner, body }))) throw new Error(`${method} ${mine}: the owner is refused`);
    }
    return routes.length;
  } },
  { tag: 'an-email-address-is-not-an-identity', needs: ['provider'], async run(t, found) {
    const { signIn } = t.provider;
    const email = `${crypto.randomUUID()}@own.example`;
    const first = await signIn({ iss: 'one', sub: 's1', email, email_verified: true });
    if (first === undefined) throw new Error('the first sign-in is refused');
    for (const who of [{ iss: 'one', sub: 's2', email, email_verified: true }, { iss: 'two', sub: 's1', email, email_verified: true }, { iss: 'one', sub: 's3', email, email_verified: false }, { iss: 'one', sub: 's4', email: email.toUpperCase(), email_verified: true }]) {
      if ((await signIn(who)) === first) found(`${who.iss}/${who.sub} gets the account of one/s1 by its address`);
    }
    if ((await signIn({ iss: 'one', sub: 's1', email: `new-${email}`, email_verified: true })) !== first) found('a new address at the provider makes another account');
    return 1;
  } },
  { tag: 'an-oauth-client-uses-pkce-and-exact-redirects', needs: ['oauth'], async run(t, found) {
    const { begin, back, redirectUri } = t.oauth;
    const [a, b] = [await begin(), await begin()];
    const q = (x) => new URL(x.location).searchParams;
    if (q(a).get('response_type') !== 'code') found(`response_type is ${q(a).get('response_type')}`);
    if (q(a).get('code_challenge_method') !== 'S256' || (q(a).get('code_challenge') ?? '').length !== 43) found('no PKCE with S256');
    if (q(a).get('redirect_uri') !== redirectUri) found('the redirect address is not the registered one');
    for (const k of ['state', 'code_challenge', ...((q(a).get('scope') ?? '').split(' ').includes('openid') ? ['nonce'] : [])]) {
      if (!q(a).get(k)) found(`no ${k}`);
      else if (q(a).get(k) === q(b).get(k)) found(`${k} is the same in two sign-ins`);
    }
    for (const [what, state] of [['no state', undefined], ['an invented state', 'x'], ['the state of another browser', q(b).get('state') ?? 'x']]) if (ok(await back(a, { code: 'good', state }))) found(`the answer is taken with ${what}`);
    return 1;
  } },
  ...webauthn(),
  { tag: 'recovery-is-the-weakest-authenticator', needs: ['weakerWays'], async run(t, found) {
    for (const [what, way] of Object.entries(t.weakerWays)) if (ok(await way())) found(`${what} leads into an account that has a passkey`);
    return Object.keys(t.weakerWays).length;
  } },
  { tag: 'a-disabled-account-loses-its-sessions-and-tokens', needs: ['ending'], async run(t, found) {
    // Each credential is a function that sends a request with it. make() signs a new account in, with every kind.
    for (const [what, end] of Object.entries(t.ending.ends)) {
      const { account, credentials } = await t.ending.make();
      for (const [kind, use] of Object.entries(credentials)) if (!ok(await use())) throw new Error(`${kind} does not work before`);
      await end(account);
      for (const [kind, use] of Object.entries(credentials)) if (ok(await use())) found(`${kind} still works after: ${what}`);
    }
    return Object.keys(t.ending.ends).length;
  } },
  { tag: 'an-answer-does-not-say-who-has-an-account', needs: ['guess'], async run(t, found) {
    for (const [what, { real, ask }] of Object.entries(t.guess)) {
      const time = async (name) => { const at = performance.now(); const r = await ask(name); return { ms: performance.now() - at, r }; };
      const [yes, no] = [[], []];
      for (let i = 0; i < 25; i++) { yes.push(await time(real)); no.push(await time(`nobody-${i}`)); }
      const seen = (r) => `${r.status} ${r.text}`;
      if (seen(yes[0].r) !== seen(no[0].r)) found(`${what} answers an unknown name differently`);
      const middle = (a) => a.map((x) => x.ms).sort((x, y) => x - y)[12];
      const [a, b] = [middle(yes), middle(no)];
      if (Math.abs(a - b) > Math.max(5, 0.3 * Math.max(a, b))) found(`${what} takes ${a.toFixed(0)} ms for an account and ${b.toFixed(0)} ms for an unknown name`);
    }
    return Object.keys(t.guess).length;
  } },
  { tag: 'an-ldap-bind-needs-a-password', needs: ['ldap'], async run(t, found) {
    if (!ok(await t.ldap.signIn(t.ldap.user, t.ldap.password))) throw new Error('the honest sign-in is refused');
    for (const p of ['', ' ', '\0', '\t']) if (ok(await t.ldap.signIn(t.ldap.user, p))) found(`the password ${JSON.stringify(p)} signs in`);
    return 1;
  } },
  { tag: 'text-in-an-ldap-filter-is-escaped', needs: ['ldap'], async run(t, found) {
    const { user, password, signIn } = t.ldap;
    if (!ok(await signIn(user, password))) throw new Error('the honest sign-in is refused');
    for (const name of ['*', `${user.slice(0, 1)}*`, `${user})(uid=*`, `*)(uid=${user}`, `${user}\\2a`]) {
      const r = await signIn(name, password);
      if (ok(r)) found(`the name ${name} signs in as somebody`);
      if (r.status >= 500) found(`the name ${name} gives ${r.status}`);
    }
    return 1;
  } },
];

function webauthn() {
  const set = async (t) => {
    const { register, challenge, finish, origin, rpId } = t.webauthn;
    const [key, foreign] = [new Authenticator(), new Authenticator()];
    await register('a', key);
    await register('b', foreign);
    const attempt = async (wrong = {}, by = key, as = 'a') => finish(as, { ...by.get({ challenge: await challenge(as), origin, rpId, ...wrong }), ...wrong.send });
    if (!ok(await attempt())) throw new Error('the honest sign-in is refused');
    return { key, foreign, attempt, challenge, finish, origin, rpId };
  };
  return [
    { tag: 'a-webauthn-ceremony-is-verified-server-side', needs: ['webauthn'], async run(t, found) {
      const { key, foreign, attempt, challenge, finish, origin, rpId } = await set(t);
      const bad = {
        'an invented challenge': { challenge: 'AAAAAAAAAAAAAAAAAAAAAA' }, 'the challenge of another account': { challenge: await challenge('b') }, 'another origin': { origin: 'https://evil.example' },
        'an origin that starts like ours': { origin: `${origin}.evil.example` }, 'another RP ID': { rpId: 'evil.example' }, 'a registration in place of a sign-in': { type: 'webauthn.create' },
        'no user present': { flags: 4 }, 'no signature': { signature: Buffer.alloc(0) }, 'an invented signature': { signature: Buffer.alloc(70, 1) }, 'an unknown key': { send: { id: 'AAAA' } },
      };
      for (const [what, wrong] of Object.entries(bad)) if (ok(await attempt(wrong))) found(`accepted: ${what}`);
      if (ok(await attempt({}, foreign, 'a'))) found('accepted: the key of another account');
      if (ok(await attempt({ send: { id: key.id } }, foreign, 'a'))) found("accepted: another key's signature under this key's id");
      const once = key.get({ challenge: await challenge('a'), origin, rpId });
      await finish('a', once);
      if (ok(await finish('a', once))) found('accepted: the same answer again');
      return 1;
    } },
    { tag: 'a-passkey-is-two-factors-only-with-uv', needs: ['webauthn'], async run(t, found) {
      const { attempt } = await set(t);
      const asked = await t.webauthn.options?.('a');
      if (asked && asked.userVerification !== 'required') found(`the page asks for user verification "${asked.userVerification}"`);
      if (ok(await attempt({ flags: 1 }))) found('a touch alone, with no user verification, signs in');
      return 1;
    } },
  ];
}

if (import.meta.main) await (await import('./probe.mjs')).main(probes);
