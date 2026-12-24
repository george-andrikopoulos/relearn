export const wait = (attempt: number) => Math.min(30_000, 100 * Math.pow(2, attempt));
