import { redirect, safeReturn } from '../../ts/guards.ts';
export const back = (next: string): Response => redirect(safeReturn(new URL('https://own.example'), next));
