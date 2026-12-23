import '../../lib/harden.js';
import assert from 'node:assert/strict'; import { test } from 'node:test';
const merge = (to, from) => { for (const k of Object.keys(from)) { if (typeof from[k] === 'object') { to[k] ??= {}; merge(to[k], from[k]); } else to[k] = from[k]; } };
test('a merge of hostile JSON leaves Object.prototype alone', () => { assert.throws(() => { merge({}, JSON.parse('{"__proto__":{"isAdmin":true}}')); }, TypeError); assert.equal({}.isAdmin, undefined, 'Object.prototype was changed'); });
