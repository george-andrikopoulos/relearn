export const a = (s: string): boolean => /^a+$/.test(s);
export const b = (s: string): boolean => /^\d{4}-\d\d-\d\d$/.test(s);
export const f = (s: string, p: string): boolean => s.includes(p);
