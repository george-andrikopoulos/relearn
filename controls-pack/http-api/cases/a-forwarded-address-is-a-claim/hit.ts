// expect: TS2345
import { type ClientAddr, clientAddr } from '../../ts/guards.ts';
import type { BlockList } from 'node:net';
import type { IncomingMessage } from 'node:http';
const limit = (by: ClientAddr): string => by;
export const handler = (req: IncomingMessage): string => limit(String(req.headers["x-forwarded-for"]));
