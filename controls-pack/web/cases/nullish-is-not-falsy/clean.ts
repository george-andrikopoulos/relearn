export const a = (o: { retries?: number | undefined }): number => o.retries ?? 3;
export const c = (s: string): string => (s === '' ? 'none' : s);
export const d = (isOn: boolean, isUp: boolean): boolean => isOn || isUp;
export function e(x: number | undefined): number { if (x === undefined) return 0; return x; }
