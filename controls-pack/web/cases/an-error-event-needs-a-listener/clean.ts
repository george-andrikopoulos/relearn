import { spawn } from 'node:child_process';
import { createReadStream } from 'node:fs';
import { connect, createServer } from 'node:net';
import { pipeline } from 'node:stream/promises';
import { owned } from '../../lib/owned.ts';
export async function f(res: NodeJS.WritableStream): Promise<void> {
  const child = spawn('ls');
  child.on('error', (e) => { console.error(e); }).on('close', () => { console.log('done'); });
  owned(connect(80), (e) => { console.error(e); }).end();
  createServer().on('error', (e) => { console.error(e); }).listen(0);
  await pipeline(createReadStream('a'), res);
}
