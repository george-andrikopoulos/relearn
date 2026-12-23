export const n: number = 'x'; // want TS2322
declare const names: string[];
export const first: number = names[0].length; // want TS2532
interface Options { email?: string }
export const o: Options = { email: undefined }; // want TS2375
export function f(x) { return x; } // want TS7006
declare const maybe: string | null;
export const size = maybe.length; // want TS18047
// @ts-ignore -- want @typescript-eslint/ban-ts-comment
export const m: number = 'x';
