// [R:a-number-is-not-an-integer] The only two ways from text to a number.
import type { Brand } from './brand.ts';

/** A whole number that a `number` holds exactly. */
export type Int = Brand<number, 'Int'>;

export function toInt(n: number): Int {
  if (!Number.isSafeInteger(n)) throw new RangeError('not a whole number that fits: use a string or a bigint');
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- the line above is the check
  return n as Int;
}

export function int(text: string): Int {
  if (!/^-?\d+$/.test(text)) throw new RangeError('not a whole number');
  // eslint-disable-next-line relearn/text-to-number -- the one place, after the check
  return toInt(Number(text));
}

export function decimal(text: string): number {
  // eslint-disable-next-line relearn/text-to-number -- the one place, with the check after it
  const n = /^-?\d+(\.\d+)?$/.test(text) ? Number(text) : Number.NaN;
  if (!Number.isFinite(n)) throw new RangeError('not a decimal number');
  return n;
}
