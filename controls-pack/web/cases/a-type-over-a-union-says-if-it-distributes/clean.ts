import type { DistributiveOmit, DistributivePick, Equal, Expect } from '../../lib/union.ts';
type Result = { status: 'ok'; id: string; data: number } | { status: 'failed'; id: string; reason: string };
export type Kept = DistributiveOmit<Result, 'id'>;
export type Same = Expect<Equal<DistributivePick<Result, 'status'>, Pick<{ status: 'ok' }, 'status'> | Pick<{ status: 'failed' }, 'status'>>>;
export const read = (r: Kept): number => (r.status === 'ok' ? r.data : 0);
interface User { id: string; name: string }
export type Named = Omit<User, 'id'>;
