// fails: ENOENT
import { createReadStream } from 'node:fs'; import { PassThrough } from 'node:stream'; import { test } from 'node:test'; import { setTimeout as wait } from 'node:timers/promises';
test('a missing file', async () => { try { createReadStream('no-such-file').pipe(new PassThrough()); } catch { /* never runs */ } await wait(50); });
