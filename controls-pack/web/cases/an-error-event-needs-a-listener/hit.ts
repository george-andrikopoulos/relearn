import { spawn } from 'node:child_process';
import { createReadStream } from 'node:fs';
import { connect, createServer } from 'node:net';
import { Worker } from 'node:worker_threads';
export function f(res: NodeJS.WritableStream): void {
  createReadStream('a').pipe(res); // want relearn/emitter-has-error-listener
  const child = spawn('ls'); // want relearn/emitter-has-error-listener
  child.on('close', () => { console.log('done'); });
  const socket = connect(80); // want relearn/emitter-has-error-listener
  socket.end();
  createServer(() => { console.log('hello'); }).listen(0); // want relearn/emitter-has-error-listener
  new Worker('./w.js').unref(); // want relearn/emitter-has-error-listener
}
