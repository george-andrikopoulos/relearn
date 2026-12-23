export const a = (x: any): unknown => x; // want @typescript-eslint/no-explicit-any
declare const lib: any; // want @typescript-eslint/no-explicit-any
export const b = lib.foo.bar(); // want @typescript-eslint/no-unsafe-assignment @typescript-eslint/no-unsafe-call @typescript-eslint/no-unsafe-member-access
export const c = (): string => lib; // want @typescript-eslint/no-unsafe-return
export const d = (f: (s: string) => void): void => { f(lib); }; // want @typescript-eslint/no-unsafe-argument
export const e = (m: Map<string, string>): number => m.get('a')!.length; // want @typescript-eslint/no-non-null-assertion
export const f = (x: string | number): string => x as string; // want @typescript-eslint/no-unsafe-type-assertion
export const g = (x: number): string => x as unknown as string; // want @typescript-eslint/no-unsafe-type-assertion
interface User { id: string }
export const j = {} as User; // want @typescript-eslint/no-unsafe-type-assertion
export const k = <User>{}; // want @typescript-eslint/no-unsafe-type-assertion
export class H { name!: string; } // want no-restricted-syntax
/* eslint-disable-next-line @typescript-eslint/no-non-null-assertion */ // want comments/require-description
export const i = (m: Map<string, string>): string => m.get('a')!;
