import { ask, askJson } from '../../lib/http.ts';
export const a = (url: string): Promise<unknown> => askJson(url, { limitMs: 5000 });
export const b = async (url: string, signal: AbortSignal): Promise<string> => (await ask(url, { signal })).text();
