// node laws.mjs: exits 0 when every law holds.
import assert from 'node:assert/strict';
import { RawToken, Secret, Spent, Unchecked, Verified, signIn } from './identity.ts';

const s = new Secret('key');
assert.ok(s.matches('key') && !s.matches('kex') && !s.matches(''));
assert.throws(() => `${s}`);
assert.ok(!JSON.stringify({ s }).includes('key'));

const store = new Map();
const remove = async (h) => { const v = store.get(h); store.delete(h); return v; };
const { createHash } = await import('node:crypto');
store.set(createHash('sha256').update('1234').digest('hex'), 7);
const won = (await Promise.all(Array.from({ length: 10 }, () => Spent.by('1234', remove)))).filter(Boolean);
assert.equal(won.length, 1);
assert.equal(won[0].redeem(), 7);
assert.throws(() => won[0].redeem());

const v = await new RawToken('t').verified(async () => ({ iss: 'i', sub: 's', email: 'a@own.example' }));
const other = await new RawToken('t').verified(async () => ({ iss: 'i', sub: 's2', email: 'a@own.example' }));
assert.ok(Verified.is(v) && v.identity !== other.identity);
await assert.rejects(new RawToken('t').verified(async () => { throw new Error('refused'); }));

const row = () => new Unchecked({ n: 1 });
assert.deepEqual(await row().allowed(async () => true), { n: 1 });
for (const policy of [async () => false, async () => undefined, async () => 'yes', async () => { throw new Error('down'); }]) assert.equal(await row().allowed(policy), undefined);

const sessions = new Map([['planted', null]]);
const id = await signIn('planted', 1, { end: async (i) => void sessions.delete(i), put: async (i, a) => void sessions.set(i, a) });
assert.ok(!sessions.has('planted') && sessions.get(id) === 1 && id.length === 43);
console.log('ts/laws.mjs: every law holds');
