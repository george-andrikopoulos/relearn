// [R:an-error-event-needs-a-listener] A stream, socket, server, worker or child process that has its error listener.
import type { EventEmitter } from 'node:events';

export function owned<E extends EventEmitter>(emitter: E, onError: (error: Error) => void): E {
  emitter.on('error', onError);
  return emitter;
}
