// expect: TS2345
import { redirect, safeReturn } from '../../ts/guards.ts';
export const back = (next: string): Response => redirect(next);
