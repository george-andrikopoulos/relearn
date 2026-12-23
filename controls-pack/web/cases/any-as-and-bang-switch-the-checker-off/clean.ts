export const a = (x: unknown): number => (typeof x === 'string' ? x.length : 0);
export const c = { a: 1 } as const satisfies Record<'a', number>;
export function e(m: Map<string, string>): number { const v = m.get('a'); return v === undefined ? 0 : v.length; }
