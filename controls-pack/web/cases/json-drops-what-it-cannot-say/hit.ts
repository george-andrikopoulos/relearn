import { toJson } from '../../lib/json.ts';
interface Order { id: string; at: Date }
declare const order: Order;
export const a = JSON.stringify(order); // want no-restricted-properties
export const b = toJson(order); // want TS2345
export const c = toJson(new Map([['a', 1]])); // want TS2345
export const d = toJson({ cause: new Error('x') }); // want TS2322
export const e = toJson({ id: 1n }); // want TS2322
export const f = toJson({ email: undefined }); // want TS2322
declare const outside: unknown;
export const g = toJson(outside); // want TS2345
export const h = (res: { json(body: unknown): void }): void => { res.json(order); }; // want no-restricted-syntax
