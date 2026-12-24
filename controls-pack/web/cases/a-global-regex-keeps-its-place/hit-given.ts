export const f = (deny: RegExp, s: string): boolean => deny.test(s); // want relearn/given-regex
export function g(list: readonly RegExp[], s: string): boolean {
  for (const re of list) if (re.test(s)) return true; // want relearn/given-regex
  return false;
}
export const h = (s: string, name: string): string => s.replace('{name}', name); // want unicorn/no-unsafe-string-replacement
