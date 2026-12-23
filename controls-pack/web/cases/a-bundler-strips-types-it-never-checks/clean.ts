declare const names: string[];
export const first: number = names[0]?.length ?? 0;
interface Options { email?: string }
export const o: Options = {};
// @ts-expect-error -- the test needs a wrong type here
export const m: number = 'x';
