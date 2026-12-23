// fails: Object.prototype
import assert from 'node:assert/strict'; import { test } from 'node:test';
const merge = (to, from) => { for (const k of Object.keys(from)) { if (typeof from[k] === 'object') { to[k] ??= {}; merge(to[k], from[k]); } else to[k] = from[k]; } };
test('a merge of hostile JSON leaves Object.prototype alone', () => { try { merge({}, JSON.parse('{"__proto__":{"isAdmin":true}}')); } catch { /* refused */ } assert.equal({}.isAdmin, undefined, 'Object.prototype was changed'); });
