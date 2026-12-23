import { readFileSync } from 'node:fs';
export async function handler(): Promise<string> { await Promise.resolve(); return readFileSync('a', 'utf8'); } // want n/no-sync
export async function sum(xs: number[]): Promise<number> { return xs.reduce((a, b) => a + b, 0); } // want @typescript-eslint/require-await
export async function step(xs: number[], f: (x: number) => void): Promise<void> { for (const x of xs) { f(x); await null; } } // want @typescript-eslint/await-thenable
