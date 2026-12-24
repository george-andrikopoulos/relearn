export const f = (deny: RegExp, s: string): boolean => s.search(deny) !== -1;
export const h = (s: string, name: string): string => s.replace('{name}', () => name);
