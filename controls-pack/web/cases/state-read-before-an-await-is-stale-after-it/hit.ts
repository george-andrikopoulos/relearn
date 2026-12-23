declare function cost(): Promise<number>;
let balance = 100;
export async function a(): Promise<void> { balance = balance - (await cost()); } // want require-atomic-updates relearn/shared-state-in-async
export async function b(): Promise<void> { const old = balance; const c = await cost(); balance = old - c; } // want relearn/shared-state-in-async
export const get = (): number => balance;
