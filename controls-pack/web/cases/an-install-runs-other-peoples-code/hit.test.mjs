// fails: nothing ran
import assert from 'node:assert/strict'; import { test } from 'node:test'; import { ranWith } from '../../tools/npmrc-probe.mjs';
test('nothing ran', () => { assert.deepEqual(ranWith(''), [], 'nothing ran'); });
