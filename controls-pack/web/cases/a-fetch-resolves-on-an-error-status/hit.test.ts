// fails: a 500 is a failure
import assert from 'node:assert/strict'; import http from 'node:http'; import type { AddressInfo } from 'node:net'; import { test } from 'node:test';
test('a 500 is a failure', async (t) => { const s = http.createServer((_q, r) => { r.statusCode = 500; r.end('{}'); }).listen(0); t.after(() => s.close()); await new Promise((r) => s.once('listening', r)); await assert.rejects(fetch('http://127.0.0.1:' + String((s.address() as AddressInfo).port))); });
