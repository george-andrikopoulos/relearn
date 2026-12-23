import { Shared } from '../../lib/shared.ts';
declare function cost(): Promise<number>;
const balance = new Shared(100);
export async function pay(): Promise<number> { const n = await cost(); return balance.update((now) => now - n); }
