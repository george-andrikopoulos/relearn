// Types for the edge of an HTTP service in TypeScript. Node 24. Each value here can be made in one way only.
import { type LookupAddress, lookup as resolve } from 'node:dns';
import type { IncomingMessage } from 'node:http';
import net from 'node:net';
import { Agent, buildConnector, fetch, type Response as OutsideResponse } from 'undici';

declare const brand: unique symbol;
type Made<T, By extends string> = T & { readonly [brand]: By };

// R:a-return-address-is-parsed-before-it-is-followed -----------------------------------------------------------
export type SafeReturn = Made<string, 'safeReturn'>;
/** `base` comes from the configuration. Send this text whole, never its path: `/.//evil.example` has the path `//evil.example`. */
export function safeReturn(base: URL, given: unknown): SafeReturn {
  const home = new URL('/', base).href as SafeReturn;
  if (typeof given !== 'string' || !URL.canParse(given, base)) return home;
  const to = new URL(given, base);
  // The origin of blob:https://own.example/1 is https://own.example, so the protocol is compared as well.
  const own = to.protocol === base.protocol && to.origin === base.origin && to.username === '' && to.password === '';
  return own ? (to.href as SafeReturn) : home;
}
export const redirect = (to: SafeReturn): Response => new Response(null, { status: 303, headers: { location: to } });

// R:a-forwarded-address-is-a-claim ------------------------------------------------------------------------------
export type ClientAddr = Made<string, 'clientAddr'>;
export function clientAddr(req: Pick<IncomingMessage, 'headers' | 'socket'>, proxies: net.BlockList): ClientAddr {
  const plain = (a: string): string => a.replace(/^::ffff:(?=\d+\.)/i, '');
  const trusted = (a: string): boolean => net.isIP(a) !== 0 && proxies.check(a, net.isIPv6(a) ? 'ipv6' : 'ipv4');
  let now = plain(req.socket.remoteAddress ?? '');
  const claims = [req.headers['x-forwarded-for'] ?? []].flat().join(',').split(',').map((c) => plain(c.trim()));
  while (trusted(now)) {
    const claim = claims.pop();
    if (claim === undefined || net.isIP(claim) === 0) break;
    now = claim;
  }
  return now as ClientAddr;
}

// R:a-signed-in-user-is-a-type ----------------------------------------------------------------------------------
export class SignedIn {
  readonly #subject: string;
  private constructor(subject: string) { this.#subject = subject; }
  get subject(): string { return this.#subject; }
  /** The one door. `session` looks the request up in the store, or verifies its token. */
  static async from<R>(req: R, session: (req: R) => Promise<string | undefined>): Promise<SignedIn | undefined> {
    const subject = await session(req);
    return subject === undefined || subject === '' ? undefined : new SignedIn(subject);
  }
}

// R:a-get-changes-nothing ---------------------------------------------------------------------------------------
/** Let every function that writes take one. A GET, and a page of another site, get none. */
export class Change {
  readonly #made = true;
  private constructor() {}
  static from(method: string, headers: Headers, origins: ReadonlySet<string>): Change | undefined {
    if (!['POST', 'PUT', 'PATCH', 'DELETE'].includes(method)) return undefined;
    const origin = headers.get('origin');
    const site = headers.get('sec-fetch-site');
    const own = origin === null ? site === null || site === 'same-origin' || site === 'none' : origins.has(origin);
    return own ? new Change() : undefined;
  }
  static is(x: unknown): x is Change { return x instanceof Change && x.#made; }
}

// R:a-status-says-who-must-act, R:an-error-answer-hides-the-cause -----------------------------------------------
export type ApiError =
  | { readonly kind: 'shape'; readonly field: string }
  | { readonly kind: 'not_signed_in' }
  | { readonly kind: 'not_found' }
  | { readonly kind: 'conflict' }
  | { readonly kind: 'busy'; readonly retryAfter: number }
  | { readonly kind: 'internal'; readonly reference: Reference };
export type Reference = Made<string, 'reference'>;
export function logged(cause: unknown, log: (reference: string, cause: unknown) => void): Reference {
  const reference = crypto.randomUUID();
  log(reference, cause);
  return reference as Reference;
}
const never = (x: never): never => { throw new TypeError(`no status for ${JSON.stringify(x)}`); };
export function status(e: ApiError): number {
  switch (e.kind) {
    case 'shape': return 422;
    case 'not_signed_in': return 401;
    case 'not_found': return 404;
    case 'conflict': return 409;
    case 'busy': return 503;
    case 'internal': return 500;
    default: return never(e);
  }
}

// R:a-list-comes-in-pages ---------------------------------------------------------------------------------------
export type PageSize = Made<number, 'pageSize'>;
export function pageSize(given: string | null, max = 100): PageSize | undefined {
  const n = given === null ? 50 : Number(given);
  return Number.isInteger(n) && n >= 1 && n <= max ? (n as PageSize) : undefined;
}

// R:a-server-checks-the-address-it-connects-to, R:a-credential-stays-with-its-origin ----------------------------
const inside = new net.BlockList();
for (const [a, bits] of [['0.0.0.0', 8], ['10.0.0.0', 8], ['100.64.0.0', 10], ['127.0.0.0', 8], ['169.254.0.0', 16], ['172.16.0.0', 12], ['192.0.0.0', 24], ['192.168.0.0', 16], ['198.18.0.0', 15], ['224.0.0.0', 3]] as const) inside.addSubnet(a, bits);
for (const [a, bits] of [['::', 96], ['64:ff9b::', 32], ['2001::', 32], ['2002::', 16], ['fc00::', 7], ['fe80::', 9], ['ff00::', 8]] as const) inside.addSubnet(a, bits, 'ipv6');
export const isInside = (a: string): boolean => net.isIP(a) === 0 || inside.check(a, net.isIPv6(a) ? 'ipv6' : 'ipv4');

export class AddressRefused extends Error { override name = 'AddressRefused'; }
const connect = buildConnector({
  // Called for a name. Every answer is checked, and the checked one is the one that is used.
  lookup(host, options, done) {
    resolve(host, { ...options, all: true }, (err, all: LookupAddress[]) => {
      const first = all?.[0];
      if (err || !first || all.some((a) => isInside(a.address))) return done(err ?? new AddressRefused(host), '', 0);
      if (options.all) return done(null, all as never);
      done(null, first.address, first.family);
    });
  },
});
const agent = new Agent({
  // The hook above is never called for a literal address, so that is checked here.
  connect(options, done) {
    const host = options.hostname.replace(/^\[|\]$/g, '');
    if (net.isIP(host) !== 0 && isInside(host)) return done(new AddressRefused(host), null);
    connect(options, done);
  },
});
/** For an address that a user gave. It takes no headers, so it can carry nothing of ours, and follows no redirect. */
export const fetchOutside = (url: string): Promise<OutsideResponse> => fetch(url, { dispatcher: agent, redirect: 'manual', signal: AbortSignal.timeout(5_000) });

/** Calls one partner with one secret, which goes to that origin and to no other. */
export function partner(base: URL, authorization: string): (path: string, init?: { method?: string; body?: string }) => Promise<Response> {
  return (path, init = {}) => {
    const to = new URL(path, base);
    if (to.origin !== base.origin || to.protocol !== base.protocol) throw new AddressRefused(to.origin);
    return globalThis.fetch(to, { ...init, headers: { authorization }, redirect: 'manual', signal: AbortSignal.timeout(10_000) });
  };
}
