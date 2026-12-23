export const a = (s: string): string => s.slice(0, 20) + '...'; // want relearn/text-cut
export const b = (s: string, max: number): string => `${s.substring(0, max)}\u2026`; // want relearn/text-cut
export const c = (s: string): string => s.split('').toReversed().join(''); // want relearn/text-cut
import { createReadStream } from 'node:fs';
const MAX_NAME = 20;
export const d = (name: string): boolean => name.length > MAX_NAME; // want relearn/text-limit
export const e = (name: string): string => name.slice(0, MAX_NAME); // want relearn/text-limit
export function f(file: string): void {
  let text = '';
  createReadStream(file).on('error', console.error).on('data', (chunk) => { text += chunk.toString(); }).on('end', () => { console.log(text); }); // want relearn/chunk-decoded-alone
}
export async function g(body: ReadableStream<Uint8Array>): Promise<string> {
  const decoder = new TextDecoder();
  let text = '';
  for await (const chunk of body) text += decoder.decode(chunk); // want relearn/chunk-decoded-alone
  return text;
}
