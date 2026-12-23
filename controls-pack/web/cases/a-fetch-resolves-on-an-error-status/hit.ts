import other from 'node-fetch'; // want no-restricted-imports
export const a = (url: string): Promise<Response> => fetch(url); // want no-restricted-globals
export const b = (url: string): Promise<Response> => globalThis.fetch(url); // want no-restricted-globals
export const c = (url: string): Promise<Response> => window.fetch(url); // want no-restricted-globals
const { fetch: get } = globalThis; // want no-restricted-properties
export const d = (url: string): Promise<Response> => get(url);
import { fetch as third } from 'undici'; // want no-restricted-imports
export const e: unknown = third;
export { other };
