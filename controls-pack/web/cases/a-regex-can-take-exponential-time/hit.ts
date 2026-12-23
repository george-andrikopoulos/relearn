export const a = (s: string): boolean => /^(a+)+$/.test(s); // want redos/no-vulnerable
export const b = (s: string): boolean => /(\w+\s?)*$/.test(s); // want redos/no-vulnerable
export const c = (s: string): boolean => /^(a|b)*\1x(?=y+)$/.test(s); // want redos/no-vulnerable
export const d = (s: string, p: string): boolean => new RegExp('^' + p).test(s); // want relearn/pattern-from-text
export const e = (s: string, p: string): boolean => RegExp(p).test(s); // want relearn/pattern-from-text
export const f = (s: string, p: string): boolean => s.search(p) >= 0; // want relearn/pattern-from-text
export const g = (s: string): boolean => new RegExp('^(a+)+$').test(s); // want relearn/pattern-from-text
