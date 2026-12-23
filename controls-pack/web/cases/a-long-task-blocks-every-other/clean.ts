import { readFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
const template = readFileSync('a', 'utf8');
export async function handler(): Promise<string> { return template + (await readFile('b', 'utf8')); }
