type Result = { status: 'ok'; id: string; data: number } | { status: 'failed'; id: string; reason: string };
export type Plain = Omit<Result, 'id'>; // want relearn/flattened-union
export type Some = Pick<Result, 'status'>; // want relearn/flattened-union
export interface Shown extends Omit<Result, 'id'> { at: number } // want relearn/flattened-union
export type Without<T extends Result> = Omit<T, 'id'>; // want relearn/flattened-union
export const read = (r: Plain): number => (r.status === 'ok' ? r.data : 0); // want TS2339
