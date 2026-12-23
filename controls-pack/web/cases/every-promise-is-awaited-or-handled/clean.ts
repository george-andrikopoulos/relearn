import * as fc from 'fast-check';
declare function save(n: number): Promise<void>;
const report = (e: unknown): void => { console.error(e); };
export async function f(xs: number[]): Promise<void> {
  await Promise.all(xs.map((x) => save(x)));
  save(1).catch(report);
  await fc.assert(fc.asyncProperty(fc.integer(), async (n) => { await save(n); }));
}
declare function load(): Promise<number>;
export async function g(): Promise<number> { try { return await load(); } catch (e) { report(e); return 0; } }
