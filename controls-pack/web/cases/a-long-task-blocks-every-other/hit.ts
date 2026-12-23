import { readFileSync } from 'node:fs';
export async function handler(): Promise<string> { await Promise.resolve(); return readFileSync('a', 'utf8'); } // want n/no-sync
