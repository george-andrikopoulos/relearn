import { characters, truncate } from '../../lib/text.ts';
export const a = (s: string): string => truncate(s, 20);
export const c = (s: string): string => characters(s).toReversed().join('');
export const day = (iso: string): string => iso.slice(0, 10);
import { createReadStream } from 'node:fs';
import { byteLength } from '../../lib/text.ts';
const MAX_NAME = 20;
export const d = (name: string): boolean => characters(name).length > MAX_NAME || byteLength(name) > 4 * MAX_NAME;
export function f(file: string): void {
  let text = '';
  createReadStream(file).setEncoding('utf8').on('error', console.error).on('data', (chunk) => { text += chunk.toString(); }).on('end', () => { console.log(text); });
}
export async function g(body: ReadableStream<Uint8Array>): Promise<string> {
  const decoder = new TextDecoder();
  let text = '';
  for await (const chunk of body) text += decoder.decode(chunk, { stream: true });
  return text + decoder.decode();
}
export const h = (list: string[], limit: number): string[] => list.slice(0, limit);
