import { toJson } from '../../lib/json.ts';
interface Order { readonly id: string; readonly tags: readonly string[]; readonly note?: string }
export const a = (order: Order): string => toJson(order);
export const b = (at: Date, m: Map<string, number>, email?: string): string => toJson({ at: at.toISOString(), counts: [...m], email: email ?? null });
export const copy = structuredClone(new Map([['a', new Date(0)]]));
