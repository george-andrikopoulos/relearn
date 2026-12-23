// expect: TS2322
import { type ApiError } from '../../ts/guards.ts';
export const answer = (e: Error): ApiError => ({ kind: "internal", reference: e.message });
