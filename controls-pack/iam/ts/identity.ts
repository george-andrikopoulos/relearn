// Types for identity in TypeScript. Node 24. Each class has a private constructor, so its one door is the only way in.
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto';

const sha256 = (b: string | Buffer): Buffer => createHash('sha256').update(b).digest();

/** R:a-secret-is-compared-in-constant-time. `secret === text` does not compile, and there is no way to the text. */
export class Secret {
  readonly #hash: Buffer;
  constructor(text: string) { this.#hash = sha256(text); }
  matches(given: string): boolean { return timingSafeEqual(this.#hash, sha256(given)); }
  toString(): never { throw new TypeError('a secret has no text'); }
}

/** R:a-token-is-verified-not-decoded. The text of a header: no claim can be read from it. */
export class RawToken {
  readonly #text: string;
  constructor(text: string) { this.#text = text; }
  /** `verify` is one call of a maintained library with the algorithms, the issuer and the audience, all ours. */
  async verified(verify: (text: string) => Promise<{ iss: string; sub: string; email?: string }>): Promise<Verified> {
    return Verified.of(await verify(this.#text));
  }
}

declare const identity: unique symbol;
/** R:an-email-address-is-not-an-identity. Find an account by this: issuer and subject together. */
export type Identity = string & { readonly [identity]: true };
export class ReportedEmail {
  readonly #address: string;
  constructor(address: string) { this.#address = address; }
  toWriteTo(): string { return this.#address; }
}
export class Verified {
  readonly #made = true;
  readonly identity: Identity;
  readonly email: ReportedEmail | undefined;
  private constructor(identity: Identity, email: ReportedEmail | undefined) { this.identity = identity; this.email = email; }
  /** Called by RawToken.verified, and nowhere else: ast-grep reports another place (verified-made-elsewhere). */
  static of(c: { iss: string; sub: string; email?: string }): Verified {
    if (!c.iss || !c.sub) throw new TypeError('no subject');
    return new Verified(JSON.stringify([c.iss, c.sub]) as Identity, c.email === undefined ? undefined : new ReportedEmail(c.email));
  }
  static is(x: unknown): x is Verified { return x instanceof Verified && x.#made; }
}

/** R:a-one-time-code-is-spent-in-one-step. Let what a code buys take a Spent. */
export class Spent<T> {
  #buys: { readonly value: T } | undefined;
  private constructor(value: T) { this.#buys = { value }; }
  /** `remove` is one step of the store: DELETE ... RETURNING, or GETDEL. */
  static async by<T>(code: string, remove: (hash: string) => Promise<T | undefined>): Promise<Spent<T> | undefined> {
    const buys = await remove(sha256(code).toString('hex'));
    return buys === undefined ? undefined : new Spent(buys);
  }
  redeem(): T {
    const b = this.#buys;
    this.#buys = undefined;
    if (!b) throw new Error('redeemed twice');
    return b.value;
  }
}

/** R:authorization-is-per-object-and-fails-closed. Let the store return Unchecked, and nothing else. */
export class Unchecked<T> {
  readonly #row: T;
  constructor(row: T) { this.#row = row; }
  /** Undefined for "not allowed" and for "the policy could not say". Only the answer `true` allows. */
  async allowed(policy: (row: T) => Promise<boolean>): Promise<T | undefined> {
    try { return (await policy(this.#row)) === true ? this.#row : undefined; } catch { return undefined; }
  }
}

/** R:a-sign-in-starts-a-new-session. The store sets the account only under an id that it makes here. */
export async function signIn<A>(sent: string | undefined, account: A, store: { end(id: string): Promise<void>; put(id: string, account: A): Promise<void> }): Promise<string> {
  if (sent !== undefined) await store.end(sent);
  const id = randomBytes(32).toString('base64url');
  await store.put(id, account);
  return id;
}
