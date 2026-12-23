export const HAS_A = /a/g; // want relearn/stateful-regex
const STICKY = /a/y; // want relearn/stateful-regex
class Names { static readonly WORD = /\w+/gu; } // want relearn/stateful-regex
export const f = (s: string): boolean => STICKY.test(s) || Names.WORD.test(s);
export function g(names: readonly string[]): string[] {
  const re = /a/g; // want relearn/stateful-regex
  return names.filter((n) => re.test(n));
}
export const check = (s: string, matches: (re: RegExp, s: string) => boolean): boolean => matches(/a/g, s); // want relearn/stateful-regex
