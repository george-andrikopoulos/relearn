interface User { id: string }
interface Db { query<T>(sql: string): Promise<T[]>; row<T>(sql: string): T; raw(sql: string): any }
declare const db: Db;
export async function a(r: Response): Promise<User> { const u: User = await r.json(); return u; } // want no-restricted-syntax @typescript-eslint/no-unsafe-assignment
export const b = (s: string): User => JSON.parse(s) as User; // want no-restricted-properties
export const c = (x: unknown): User => x as User; // want @typescript-eslint/no-unsafe-type-assertion
export const d = (e: MessageEvent): User => { const u: User = e.data; return u; }; // want @typescript-eslint/no-unsafe-assignment
export const e = process.env['PORT']; // want n/no-process-env
export const f = (): Promise<User[]> => db.query<User>('select 1'); // want relearn/claimed-type
export const g = (): User => { const u: User = db.row('select 1'); return u; }; // want relearn/claimed-type
export const h = (): User => db.raw('select 1'); // want @typescript-eslint/no-unsafe-return
export const isUser = (x: unknown): x is User => typeof x === 'object'; // want relearn/claimed-type
