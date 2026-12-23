// expect: TS2339
import { type RawToken } from '../../ts/identity.ts';
export const who = (t: RawToken): string => t.sub;
